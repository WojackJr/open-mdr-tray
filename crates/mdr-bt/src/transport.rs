use crate::state::DeviceState;
use bluer::rfcomm::{Profile, ProfileHandle, Role, Stream};
use bluer::{Address, Device, Session};
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tandem_wire::table1::{self, DeviceInfoKind, OutboundCommand};
use tandem_wire::table2;
use tandem_wire::{
    AutoPowerOffDelay, ConnectionPriority, EqPresetId, FeatureId, FrameDecoder, MdrMessage,
    PacketKind, PeripheralAction, SERVICE_UUID_V1, SERVICE_UUID_V2, UpscalingMode, encode_ack,
    encode_frame,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Mutex, Notify, watch};
use tokio_stream::StreamExt;
use tracing::{debug, info, warn};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum BtError {
    #[error("BlueZ error: {0}")]
    Bluez(#[from] bluer::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("no compatible paired accessory found")]
    NoDeviceFound,

    #[error("remote device failed to acknowledge frame")]
    AckTimeout,

    #[error("connection closed")]
    Disconnected,

    #[error("wire error: {0}")]
    Wire(#[from] tandem_wire::WireError),
}

#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub address: Address,
    pub name: String,
    pub connected: bool,
    pub service_uuid: Uuid,
}

fn supported_uuids() -> [Uuid; 2] {
    [
        Uuid::from_str(SERVICE_UUID_V2).expect("valid v2 uuid"),
        Uuid::from_str(SERVICE_UUID_V1).expect("valid v1 uuid"),
    ]
}

/// Lists all paired BlueZ devices that advertise one of the MDR/Tandem RFCOMM service UUIDs.
pub async fn discover_compatible_devices() -> Result<Vec<DiscoveredDevice>, BtError> {
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;
    let addrs = adapter.device_addresses().await?;
    let targets = supported_uuids();
    let mut found = Vec::new();

    for addr in addrs {
        let Ok(dev) = adapter.device(addr) else {
            continue;
        };
        if !dev.is_paired().await.unwrap_or(false) {
            continue;
        }
        let uuids: HashSet<Uuid> = dev.uuids().await.ok().flatten().unwrap_or_default();
        let matched = targets.iter().copied().find(|u| uuids.contains(u));
        if let Some(service_uuid) = matched {
            let name = dev
                .alias()
                .await
                .unwrap_or_else(|_| addr.to_string());
            let connected = dev.is_connected().await.unwrap_or(false);
            found.push(DiscoveredDevice {
                address: addr,
                name,
                connected,
                service_uuid,
            });
        }
    }

    // Prefer already-connected devices first.
    found.sort_by_key(|d| !d.connected);
    Ok(found)
}

struct AckCoordinator {
    tx_seq: u8,
    pending_ack: bool,
    last_rx_seq: Option<u8>,
}

impl Default for AckCoordinator {
    fn default() -> Self {
        Self {
            tx_seq: 0,
            pending_ack: false,
            last_rx_seq: None,
        }
    }
}

/// Active RFCOMM session to a Tandem/MDR accessory.
#[derive(Clone)]
pub struct MdrSession {
    inner: Arc<SessionInner>,
}

struct SessionInner {
    writer: Mutex<tokio::io::WriteHalf<Stream>>,
    send_lock: Mutex<()>,
    ack: Mutex<AckCoordinator>,
    ack_notify: Notify,
    state_tx: watch::Sender<DeviceState>,
    alive: watch::Sender<bool>,
    _session: Session,
    _profile_handle: ProfileHandle,
}

impl MdrSession {
    /// Connects to a paired BlueZ device (or auto-selects the first connected/preferred compatible one).
    pub async fn connect(preferred_mac: Option<&str>) -> Result<Self, BtError> {
        let devices = discover_compatible_devices().await?;
        let chosen = if let Some(mac) = preferred_mac {
            let parsed = Address::from_str(mac).ok();
            devices
                .iter()
                .find(|d| parsed == Some(d.address))
                .or_else(|| devices.iter().find(|d| d.connected))
                .or_else(|| devices.first())
                .cloned()
        } else {
            devices
                .iter()
                .find(|d| d.connected)
                .or_else(|| devices.first())
                .cloned()
        }
        .ok_or(BtError::NoDeviceFound)?;

        Self::connect_device(chosen).await
    }

    /// Connects to a specific discovered device, registering a temporary BlueZ RFCOMM client profile.
    pub async fn connect_device(target: DiscoveredDevice) -> Result<Self, BtError> {
        let session = Session::new().await?;
        let adapter = session.default_adapter().await?;
        let dev: Device = adapter.device(target.address)?;

        if !dev.is_connected().await.unwrap_or(false) {
            info!(mac = %target.address, name = %target.name, "Connecting Bluetooth device");
            dev.connect().await?;
        }

        let profile = Profile {
            uuid: target.service_uuid,
            name: Some("Open MDR Control".to_string()),
            role: Some(Role::Client),
            require_authentication: Some(false),
            require_authorization: Some(false),
            auto_connect: Some(false),
            ..Default::default()
        };
        let mut handle = session.register_profile(profile).await?;

        let connect_fut = dev.connect_profile(&target.service_uuid);
        let accept_fut = async {
            let req = handle
                .next()
                .await
                .ok_or(BtError::Disconnected)?;
            let stream = req.accept()?;
            Ok::<Stream, BtError>(stream)
        };

        let (connect_res, stream_res) = tokio::join!(connect_fut, accept_fut);
        let stream = match (connect_res, stream_res) {
            (_, Ok(s)) => s,
            (Err(e), Err(_)) => return Err(BtError::Bluez(e)),
            (Ok(()), Err(e)) => return Err(e),
        };

        let (reader, writer) = tokio::io::split(stream);
        let mut initial_state = DeviceState::default();
        initial_state.connected = true;
        initial_state.mac = target.address.to_string();
        initial_state.bt_alias = target.name.clone();

        let (state_tx, _) = watch::channel(initial_state);
        let (alive_tx, _) = watch::channel(true);

        let inner = Arc::new(SessionInner {
            writer: Mutex::new(writer),
            send_lock: Mutex::new(()),
            ack: Mutex::new(AckCoordinator::default()),
            ack_notify: Notify::new(),
            state_tx,
            alive: alive_tx,
            _session: session,
            _profile_handle: handle,
        });

        let reader_inner = Arc::clone(&inner);
        tokio::spawn(async move {
            Self::reader_loop(reader_inner, reader).await;
        });

        let session_obj = Self { inner };
        session_obj.run_handshake().await?;
        Ok(session_obj)
    }

    pub fn subscribe(&self) -> watch::Receiver<DeviceState> {
        self.inner.state_tx.subscribe()
    }

    pub fn state(&self) -> DeviceState {
        self.inner.state_tx.borrow().clone()
    }

    pub fn is_alive(&self) -> bool {
        *self.inner.alive.borrow()
    }

    async fn reader_loop(
        inner: Arc<SessionInner>,
        mut reader: tokio::io::ReadHalf<Stream>,
    ) {
        let mut dec = FrameDecoder::new();
        let mut buf = [0u8; 2048];
        loop {
            match reader.read(&mut buf).await {
                Ok(0) => {
                    info!("RFCOMM stream closed by remote accessory");
                    break;
                }
                Ok(n) => {
                    for item in dec.feed(&buf[..n]) {
                        match item {
                            Ok(frame) => {
                                Self::handle_frame(&inner, frame).await;
                            }
                            Err(err) => {
                                warn!(%err, "Malformed wire frame ignored");
                            }
                        }
                    }
                }
                Err(err) => {
                    warn!(%err, "RFCOMM read error");
                    break;
                }
            }
        }

        let _ = inner.alive.send(false);
        inner.state_tx.send_modify(|s| s.connected = false);
        inner.ack_notify.notify_waiters();
    }

    async fn handle_frame(inner: &Arc<SessionInner>, frame: tandem_wire::WireFrame) {
        if frame.kind == PacketKind::Ack {
            let mut ack = inner.ack.lock().await;
            if ack.tx_seq != frame.seq {
                ack.tx_seq = frame.seq;
                ack.pending_ack = false;
                inner.ack_notify.notify_waiters();
            } else {
                debug!(rx_ack_seq = frame.seq, "Duplicate or stale ACK ignored");
            }
            return;
        }

        // Send ACK immediately if required by packet kind.
        if frame.kind.requires_ack() {
            let ack_bytes = encode_ack(frame.seq);
            let mut w = inner.writer.lock().await;
            if let Err(err) = w.write_all(&ack_bytes).await {
                warn!(%err, "Failed to write ACK");
                return;
            }
            let _ = w.flush().await;
        }

        // Deduplicate alternating-bit retransmissions.
        {
            let mut ack = inner.ack.lock().await;
            if ack.last_rx_seq == Some(frame.seq) {
                debug!(seq = frame.seq, "Ignoring retransmitted frame");
                return;
            }
            ack.last_rx_seq = Some(frame.seq);
        }

        let parsed = match frame.kind {
            PacketKind::DataMdr | PacketKind::ShotMdr | PacketKind::LargeDataMdr => {
                table1::parse_message(&frame.payload)
            }
            PacketKind::DataMdrTable2 | PacketKind::ShotMdrTable2 => {
                table2::parse_message(&frame.payload)
            }
            _ => Ok(MdrMessage::Unhandled {
                table: tandem_wire::TableKind::Table1,
                payload: frame.payload.clone(),
            }),
        };

        debug!(
            kind = ?frame.kind,
            seq = frame.seq,
            hex = %frame.payload.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "),
            "RX frame"
        );

        match parsed {
            Ok(msg) => {
                debug!(?msg, "Decoded message");
                inner.state_tx.send_modify(|state| state.apply(msg));
            }
            Err(err) => {
                warn!(%err, payload = ?frame.payload, "Failed to parse command payload");
            }
        }
    }

    pub async fn send_command(&self, cmd: OutboundCommand) -> Result<(), BtError> {
        let _guard = self.inner.send_lock.lock().await;
        if !self.is_alive() {
            return Err(BtError::Disconnected);
        }

        let seq = {
            let mut ack = self.inner.ack.lock().await;
            ack.pending_ack = cmd.kind.requires_ack();
            ack.tx_seq
        };

        let wire = encode_frame(cmd.kind, seq, &cmd.payload);
        {
            let mut w = self.inner.writer.lock().await;
            w.write_all(&wire).await?;
            w.flush().await?;
        }

        if !cmd.kind.requires_ack() {
            return Ok(());
        }

        for attempt in 0..8 {
            let notified = self.inner.ack_notify.notified();
            tokio::pin!(notified);

            let acked = {
                let ack = self.inner.ack.lock().await;
                !ack.pending_ack
            };
            if acked {
                return Ok(());
            }

            if tokio::time::timeout(Duration::from_millis(750), notified)
                .await
                .is_ok()
            {
                if !self.is_alive() {
                    return Err(BtError::Disconnected);
                }
                let ack = self.inner.ack.lock().await;
                if !ack.pending_ack {
                    return Ok(());
                }
            } else {
                debug!(attempt = attempt + 1, "Resending unacknowledged frame");
                let mut w = self.inner.writer.lock().await;
                w.write_all(&wire).await?;
                w.flush().await?;
            }
        }

        Err(BtError::AckTimeout)
    }

    async fn run_handshake(&self) -> Result<(), BtError> {
        self.send_command(table1::get_protocol_info()).await?;
        self.send_command(table1::get_capability_info()).await?;
        self.send_command(table1::get_device_info(DeviceInfoKind::ModelName))
            .await?;
        self.send_command(table1::get_device_info(DeviceInfoKind::FirmwareVersion))
            .await?;
        self.send_command(table1::get_support_function()).await?;

        if self.state().table2_enabled {
            let _ = self.send_command(table2::get_support_function()).await;
        }

        // Wait briefly for SupportFunctions responses before querying features.
        tokio::time::sleep(Duration::from_millis(150)).await;
        self.refresh_all().await?;
        Ok(())
    }

    /// Queries current status/parameters for every feature supported by the connected accessory.
    pub async fn refresh_all(&self) -> Result<(), BtError> {
        let s = self.state();

        // Battery
        if s.has_t1(FeatureId::BatteryWithThreshold) {
            let _ = self.send_command(table1::get_power_status(8)).await;
        } else if s.has_t1(FeatureId::BatteryLevel) {
            let _ = self.send_command(table1::get_power_status(0)).await;
        } else if s.has_t1(FeatureId::LeftRightBatteryWithThreshold) {
            let _ = self.send_command(table1::get_power_status(9)).await;
        } else if s.has_t1(FeatureId::LeftRightBatteryLevel) {
            let _ = self.send_command(table1::get_power_status(1)).await;
        }

        // Codec & Upscaling effect
        if s.has_t1(FeatureId::CodecIndicator) {
            let _ = self.send_command(table1::get_common_status(2)).await;
        }
        if s.has_t1(FeatureId::UpscalingIndicator) {
            let _ = self.send_command(table1::get_common_status(3)).await;
        }

        // Auto Power Off
        if s.has_t1(FeatureId::AutoPowerOff) {
            let _ = self.send_command(table1::get_power_status(4)).await;
            let _ = self.send_command(table1::get_power_param(4)).await;
        }

        // EQ / Presets / Bands
        if let Some(eq_type) = s.preset_eq_inquired_type() {
            let _ = self.send_command(table1::get_eq_capability(eq_type)).await;
            let _ = self.send_command(table1::get_eq_extended_info(eq_type)).await;
            let _ = self.send_command(table1::get_eq_status(eq_type)).await;
            let _ = self.send_command(table1::get_eq_param(eq_type)).await;
        } else if s.has_t1(FeatureId::CustomEq) {
            let _ = self.send_command(table1::get_eq_capability(49)).await;
            let _ = self.send_command(table1::get_eq_extended_info(49)).await;
            let _ = self.send_command(table1::get_eq_param(49)).await;
        }

        // Connection Mode & DSEE
        if let Some(mode_type) = s.connection_mode_inquired_type() {
            let _ = self.send_command(table1::get_audio_param(mode_type)).await;
        }
        if let Some(dsee_type) = s.upscaling_inquired_type() {
            let _ = self.send_command(table1::get_audio_param(dsee_type)).await;
        }

        // NC / ASM (multi-model)
        if let Some(nc_type) = s.ncasm_inquired_type() {
            let _ = self.send_command(table1::get_ncasm_param(nc_type)).await;
        }

        // Multipoint / Paired Peers (Table 2)
        if let Some(peri_type) = s.peripheral_inquired_type() {
            let _ = self.send_command(OutboundCommand {
                kind: PacketKind::DataMdrTable2,
                payload: vec![0x30, peri_type], // PERI_GET_CAPABILITY
            }).await;
            let _ = self.send_command(OutboundCommand {
                kind: PacketKind::DataMdrTable2,
                payload: vec![0x32, peri_type], // PERI_GET_STATUS
            }).await;
            let _ = self.send_command(table2::get_peripheral_param(peri_type)).await;
        }
        if s.has_t2(FeatureId::SourceSwitchControl) {
            let _ = self.send_command(table2::get_peripheral_param(1)).await;
        }

        // General Settings 1..4 (Table 1, GsInquiredType: 0xD1..=0xD4)
        for (feat, gs_type) in [
            (FeatureId::GeneralSetting1, 0xD1u8),
            (FeatureId::GeneralSetting2, 0xD2u8),
            (FeatureId::GeneralSetting3, 0xD3u8),
            (FeatureId::GeneralSetting4, 0xD4u8),
        ] {
            if s.has_t1(feat) {
                let _ = self.send_command(table1::get_general_setting_capability(gs_type)).await;
                let _ = self.send_command(table1::get_general_setting_status(gs_type)).await;
                let _ = self.send_command(table1::get_general_setting_param(gs_type)).await;
            }
        }

        // Voice Guidance (Table 2, VoiceGuidanceMtkLang -> type 1)
        if s.has_t2(FeatureId::VoiceGuidanceMtkLang) {
            let _ = self.send_command(table2::get_voice_guidance_status(1)).await;
            let _ = self.send_command(table2::get_voice_guidance_param(1)).await;
        }

        Ok(())
    }

    pub async fn set_eq_preset(&self, preset: EqPresetId, bands: &[u8]) -> Result<(), BtError> {
        let eq_type = self.state().preset_eq_inquired_type().unwrap_or(0);
        self.send_command(table1::set_preset_eq(eq_type, preset, bands))
            .await?;
        self.send_command(table1::get_eq_param(eq_type)).await
    }

    pub async fn set_upscaling(&self, enabled: bool) -> Result<(), BtError> {
        let t = self.state().upscaling_inquired_type().unwrap_or(1);
        let mode = if enabled {
            UpscalingMode::Auto
        } else {
            UpscalingMode::Off
        };
        self.send_command(table1::set_upscaling(t, mode)).await?;
        self.send_command(table1::get_audio_param(t)).await
    }

    pub async fn set_connection_mode(&self, priority: ConnectionPriority) -> Result<(), BtError> {
        let t = self.state().connection_mode_inquired_type().unwrap_or(0);
        self.send_command(table1::set_connection_mode(t, priority))
            .await?;
        self.send_command(table1::get_audio_param(t)).await
    }

    pub async fn set_auto_power_off(&self, delay: AutoPowerOffDelay) -> Result<(), BtError> {
        self.send_command(table1::set_auto_power_off(delay, AutoPowerOffDelay::Disabled))
            .await?;
        self.send_command(table1::get_power_param(4)).await
    }

    pub async fn switch_multipoint_source(&self, mac: &str) -> Result<(), BtError> {
        let cmd = table2::switch_playback_source(mac)?;
        self.send_command(cmd).await?;
        if let Some(peri_type) = self.state().peripheral_inquired_type() {
            let _ = self.send_command(table2::get_peripheral_param(peri_type)).await;
        }
        Ok(())
    }

    pub async fn control_peer(&self, action: PeripheralAction, mac: &str) -> Result<(), BtError> {
        let peri_type = self.state().peripheral_inquired_type().unwrap_or(2);
        let cmd = table2::control_paired_peer(peri_type, action, mac)?;
        self.send_command(cmd).await?;
        let _ = self.send_command(table2::get_peripheral_param(peri_type)).await;
        Ok(())
    }

    pub async fn power_off(&self) -> Result<(), BtError> {
        self.send_command(table1::power_off()).await
    }

    pub async fn set_general_setting_bool(
        &self,
        inquired_type: u8,
        enabled: bool,
    ) -> Result<(), BtError> {
        self.send_command(table1::set_general_setting_bool(inquired_type, enabled))
            .await?;
        self.send_command(table1::get_general_setting_param(inquired_type))
            .await
    }

    pub async fn set_ncasm_on_off(&self, enabled: bool) -> Result<(), BtError> {
        let Some(nc_type) = self.state().ncasm_inquired_type() else {
            return Ok(());
        };
        self.send_command(table1::set_ncasm_on_off(nc_type, enabled))
            .await?;
        self.send_command(table1::get_ncasm_param(nc_type)).await
    }
}
