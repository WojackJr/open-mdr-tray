use crate::i18n::L10n;
use crate::icon::render_tray_icon;
use crate::ipc::{IpcRequest, IpcResponse, start_ipc_server, window_pid_path};
use ksni::TrayMethods;
use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu};
use mdr_bt::{
    AccentColor, AppConfig, DeviceState, LanguagePref, MdrSession, ThemeMode,
    discover_compatible_devices,
};
use std::process::Child;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tandem_wire::{
    AutoPowerOffDelay, BatterySnapshot, ConnectionPriority, EqPresetId, FeatureId, PeripheralAction,
    UpscalingMode,
};
use tokio::sync::{Mutex, RwLock, mpsc};
use tracing::{info, warn};

#[derive(Debug)]
enum DaemonCmd {
    SetEq { preset_id: u8, bands: Vec<u8> },
    SetDsee(bool),
    SetConnectionMode(ConnectionPriority),
    SetAutoPowerOff(AutoPowerOffDelay),
    SetGeneralBool { inquired_type: u8, enabled: bool },
    SetNcAsmOnOff(bool),
    SwitchSource(String),
    ControlPeer { action: PeripheralAction, mac: String },
    SetLanguage(LanguagePref),
    SetAppearance(ThemeMode, AccentColor),
    PowerOff,
    Refresh,
    Reconnect,
    Quit,
}

struct MdrTray {
    state: Option<DeviceState>,
    language: LanguagePref,
    window_child: Arc<StdMutex<Option<Child>>>,
    cmd_tx: mpsc::UnboundedSender<DaemonCmd>,
}

fn is_pid_open_mdr_window(pid: u32) -> bool {
    let cmdline_path = format!("/proc/{pid}/cmdline");
    if let Ok(bytes) = std::fs::read(cmdline_path) {
        let text = String::from_utf8_lossy(&bytes);
        return text.contains("open-mdr-tray") && text.contains("--window");
    }
    false
}

fn toggle_window_process(slot: &Arc<StdMutex<Option<Child>>>) {
    let mut guard = match slot.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    if let Some(child) = guard.as_mut() {
        match child.try_wait() {
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(window_pid_path());
                *guard = None;
                return;
            }
            _ => {
                *guard = None;
            }
        }
    }

    let pid_file = window_pid_path();
    if let Ok(raw) = std::fs::read_to_string(&pid_file)
        && let Ok(pid) = raw.trim().parse::<u32>()
        && is_pid_open_mdr_window(pid)
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
        let _ = std::fs::remove_file(&pid_file);
        return;
    }

    if let Ok(exe) = std::env::current_exe()
        && let Ok(child) = std::process::Command::new(exe).arg("--window").spawn()
    {
        *guard = Some(child);
    }
}

impl ksni::Tray for MdrTray {
    fn id(&self) -> String {
        "open-mdr-tray".to_string()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::Hardware
    }

    fn title(&self) -> String {
        let l = L10n::from_pref(self.language);
        match &self.state {
            Some(s) if s.connected => {
                if let Some(pct) = s.primary_battery_pct() {
                    format!("{} ({pct}%)", s.display_name())
                } else {
                    s.display_name().to_string()
                }
            }
            _ => l.tray_disconnected_title().to_string(),
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let connected = self.state.as_ref().is_some_and(|s| s.connected);
        let pct = self.state.as_ref().and_then(|s| s.primary_battery_pct());
        let charging = self
            .state
            .as_ref()
            .and_then(|s| s.battery.as_ref())
            .is_some_and(|b| match b {
                BatterySnapshot::Single(r) => r.charging.is_charging(),
                BatterySnapshot::LeftRight { left, right } => {
                    left.charging.is_charging() || right.charging.is_charging()
                }
                BatterySnapshot::Cradle(r) => r.charging.is_charging(),
            });
        vec![render_tray_icon(connected, pct, charging)]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let l = L10n::from_pref(self.language);
        match &self.state {
            Some(s) if s.connected => {
                let codec = s.codec.map(|c| c.label()).unwrap_or("—");
                ksni::ToolTip {
                    title: s.display_name().to_string(),
                    description: format!(
                        "{}: {}  |  {}: {codec}",
                        l.battery(),
                        l.format_battery_text(&s.battery_summary()),
                        l.codec()
                    ),
                    ..Default::default()
                }
            }
            _ => ksni::ToolTip {
                title: "Open MDR Tray".to_string(),
                description: l.waiting_for_headphones().to_string(),
                ..Default::default()
            },
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        toggle_window_process(&self.window_child);
    }

    fn menu_about_to_show(&mut self) {
        let _ = self.cmd_tx.send(DaemonCmd::Refresh);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let l = L10n::from_pref(self.language);
        let mut items: Vec<MenuItem<Self>> = Vec::new();

        match &self.state {
            Some(s) if s.connected => {
                let codec = s.codec.map(|c| c.label()).unwrap_or("—");
                items.push(
                    StandardItem {
                        label: format!(
                            "{}  •  {}  •  {}",
                            s.display_name(),
                            l.format_battery_text(&s.battery_summary()),
                            codec
                        ),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                );
                items.push(
                    StandardItem {
                        label: l.open_eq_settings().to_string(),
                        activate: Box::new(|tray: &mut Self| {
                            toggle_window_process(&tray.window_child);
                        }),
                        ..Default::default()
                    }
                    .into(),
                );
                items.push(MenuItem::Separator);

                // Equalizer presets submenu
                if let Some(cap) = &s.eq_capability
                    && !cap.presets.is_empty()
                {
                    let active_id = s.eq_params.as_ref().map(|p| p.preset);
                    let selected_idx = cap
                        .presets
                        .iter()
                        .position(|p| Some(p.id) == active_id)
                        .unwrap_or(0);
                    let presets_clone = cap.presets.clone();
                    let current_bands = s
                        .eq_params
                        .as_ref()
                        .map(|p| p.bands.clone())
                        .unwrap_or_default();

                    let options = presets_clone
                        .iter()
                        .map(|p| RadioItem {
                            label: l.preset_name(p.id, &p.name),
                            ..Default::default()
                        })
                        .collect();

                    let active_label = active_id
                        .map(|p| l.preset_name(p, p.default_name()))
                        .unwrap_or_else(|| l.preset_name(EqPresetId::Off, "Off"));

                    items.push(
                        SubMenu {
                            label: format!("{} ({})", l.equalizer(), active_label),
                            submenu: vec![
                                RadioGroup {
                                    selected: selected_idx,
                                    select: Box::new(move |tray: &mut Self, idx| {
                                        if let Some(chosen) = presets_clone.get(idx) {
                                            let bands = if matches!(
                                                chosen.id,
                                                EqPresetId::Custom
                                                    | EqPresetId::User1
                                                    | EqPresetId::User2
                                            ) {
                                                current_bands.clone()
                                            } else {
                                                Vec::new()
                                            };
                                            let _ = tray.cmd_tx.send(DaemonCmd::SetEq {
                                                preset_id: chosen.id.as_byte(),
                                                bands,
                                            });
                                        }
                                    }),
                                    options,
                                }
                                .into(),
                            ],
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                // DSEE toggle
                if s.upscaling_inquired_type().is_some() {
                    let enabled = s
                        .upscaling_mode
                        .is_some_and(|(_, m)| matches!(m, UpscalingMode::Auto));
                    let label = s
                        .upscaling_effect
                        .map(|(t, _)| t.label().to_string())
                        .unwrap_or_else(|| "DSEE".to_string());
                    items.push(
                        CheckmarkItem {
                            label,
                            checked: enabled,
                            activate: Box::new(move |tray: &mut Self| {
                                let _ = tray.cmd_tx.send(DaemonCmd::SetDsee(!enabled));
                            }),
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                // Noise Cancelling / Ambient (for ANC-capable models)
                if let Some(nc) = &s.ncasm {
                    let is_on = !matches!(nc.mode, tandem_wire::NcAsmMode::Off);
                    items.push(
                        CheckmarkItem {
                            label: format!("{} ({:?})", l.noise_control(), nc.mode),
                            checked: is_on,
                            activate: Box::new(move |tray: &mut Self| {
                                let _ = tray.cmd_tx.send(DaemonCmd::SetNcAsmOnOff(!is_on));
                            }),
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                // Connection priority submenu
                if s.connection_mode_inquired_type().is_some() {
                    let current = s
                        .connection_mode
                        .map(|(_, m)| m)
                        .unwrap_or(ConnectionPriority::SoundQuality);
                    let selected = match current {
                        ConnectionPriority::SoundQuality => 0,
                        ConnectionPriority::StableConnection => 1,
                        _ => 0,
                    };
                    items.push(
                        SubMenu {
                            label: l.bt_connection_mode().to_string(),
                            submenu: vec![
                                RadioGroup {
                                    selected,
                                    select: Box::new(|tray: &mut Self, idx| {
                                        let mode = if idx == 0 {
                                            ConnectionPriority::SoundQuality
                                        } else {
                                            ConnectionPriority::StableConnection
                                        };
                                        let _ = tray
                                            .cmd_tx
                                            .send(DaemonCmd::SetConnectionMode(mode));
                                    }),
                                    options: vec![
                                        RadioItem {
                                            label: l
                                                .connection_priority(
                                                    ConnectionPriority::SoundQuality,
                                                )
                                                .to_string(),
                                            ..Default::default()
                                        },
                                        RadioItem {
                                            label: l
                                                .connection_priority(
                                                    ConnectionPriority::StableConnection,
                                                )
                                                .to_string(),
                                            ..Default::default()
                                        },
                                    ],
                                }
                                .into(),
                            ],
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                // General Settings (e.g. MULTIPOINT_SETTING on WH-CH520)
                for gs in &s.general_settings {
                    if let Some(enabled) = gs.enabled {
                        let inq = gs.inquired_type;
                        items.push(
                            CheckmarkItem {
                                label: l.general_setting_label(&gs.title),
                                checked: enabled,
                                activate: Box::new(move |tray: &mut Self| {
                                    let _ = tray.cmd_tx.send(DaemonCmd::SetGeneralBool {
                                        inquired_type: inq,
                                        enabled: !enabled,
                                    });
                                }),
                                ..Default::default()
                            }
                            .into(),
                        );
                    }
                }

                // Multipoint paired/connected peers submenu
                if let Some(peri) = &s.peripheral
                    && !peri.peers.is_empty()
                {
                    let mut peer_items: Vec<MenuItem<Self>> = Vec::new();
                    for peer in &peri.peers {
                        let is_conn = peer.connected_slot != 0;
                        let is_focus = is_conn && peer.connected_slot == peri.playback_focus_slot;
                        let tag = if is_focus {
                            format!(" [{}]", l.status_playing())
                        } else if is_conn {
                            format!(" [{}]", l.status_connected())
                        } else {
                            String::new()
                        };
                        let mac = peer.mac.clone();
                        let display = format!("{}{}", peer.name, tag);
                        if is_conn {
                            peer_items.push(
                                StandardItem {
                                    label: l.switch_audio_to(&display),
                                    enabled: !is_focus,
                                    activate: Box::new(move |tray: &mut Self| {
                                        let _ = tray
                                            .cmd_tx
                                            .send(DaemonCmd::SwitchSource(mac.clone()));
                                    }),
                                    ..Default::default()
                                }
                                .into(),
                            );
                        } else {
                            peer_items.push(
                                StandardItem {
                                    label: l.connect_peer(&display),
                                    activate: Box::new(move |tray: &mut Self| {
                                        let _ = tray.cmd_tx.send(DaemonCmd::ControlPeer {
                                            action: PeripheralAction::Connect,
                                            mac: mac.clone(),
                                        });
                                    }),
                                    ..Default::default()
                                }
                                .into(),
                            );
                        }
                    }

                    items.push(
                        SubMenu {
                            label: l.multipoint_devices_menu().to_string(),
                            submenu: peer_items,
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                // Auto Power Off (for models that advertise FeatureId::AutoPowerOff)
                if s.has_t1(FeatureId::AutoPowerOff) {
                    let delays = [
                        AutoPowerOffDelay::Minutes5,
                        AutoPowerOffDelay::Minutes15,
                        AutoPowerOffDelay::Minutes30,
                        AutoPowerOffDelay::Minutes60,
                        AutoPowerOffDelay::Minutes180,
                        AutoPowerOffDelay::Disabled,
                    ];
                    let selected = s
                        .auto_power_off
                        .and_then(|d| delays.iter().position(|x| *x == d))
                        .unwrap_or(0);
                    items.push(
                        SubMenu {
                            label: l.auto_power_off().to_string(),
                            submenu: vec![
                                RadioGroup {
                                    selected,
                                    select: Box::new(move |tray: &mut Self, idx| {
                                        if let Some(&d) = delays.get(idx) {
                                            let _ = tray
                                                .cmd_tx
                                                .send(DaemonCmd::SetAutoPowerOff(d));
                                        }
                                    }),
                                    options: delays
                                        .iter()
                                        .map(|d| RadioItem {
                                            label: l.auto_power_off_delay(*d).to_string(),
                                            ..Default::default()
                                        })
                                        .collect(),
                                }
                                .into(),
                            ],
                            ..Default::default()
                        }
                        .into(),
                    );
                }

                items.push(MenuItem::Separator);

                if s.has_t1(FeatureId::PowerOff) {
                    items.push(
                        StandardItem {
                            label: l.power_off_headset().to_string(),
                            activate: Box::new(|tray: &mut Self| {
                                let _ = tray.cmd_tx.send(DaemonCmd::PowerOff);
                            }),
                            ..Default::default()
                        }
                        .into(),
                    );
                }
            }
            _ => {
                items.push(
                    StandardItem {
                        label: l.no_headset_connected().to_string(),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                );
                items.push(
                    StandardItem {
                        label: l.open_status_window().to_string(),
                        activate: Box::new(|tray: &mut Self| {
                            toggle_window_process(&tray.window_child);
                        }),
                        ..Default::default()
                    }
                    .into(),
                );
            }
        }

        // Language selector submenu
        let lang_selected = match self.language {
            LanguagePref::Auto => 0,
            LanguagePref::En => 1,
            LanguagePref::Es419 => 2,
        };
        items.push(
            SubMenu {
                label: l.language_menu().to_string(),
                submenu: vec![
                    RadioGroup {
                        selected: lang_selected,
                        select: Box::new(|tray: &mut Self, idx| {
                            let next = match idx {
                                1 => LanguagePref::En,
                                2 => LanguagePref::Es419,
                                _ => LanguagePref::Auto,
                            };
                            tray.language = next;
                            let _ = tray.cmd_tx.send(DaemonCmd::SetLanguage(next));
                        }),
                        options: vec![
                            RadioItem {
                                label: l.lang_auto().to_string(),
                                ..Default::default()
                            },
                            RadioItem {
                                label: l.lang_en().to_string(),
                                ..Default::default()
                            },
                            RadioItem {
                                label: l.lang_es().to_string(),
                                ..Default::default()
                            },
                        ],
                    }
                    .into(),
                ],
                ..Default::default()
            }
            .into(),
        );

        items.push(
            StandardItem {
                label: l.reconnect().to_string(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.cmd_tx.send(DaemonCmd::Reconnect);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: l.quit().to_string(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.cmd_tx.send(DaemonCmd::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

pub async fn run_tray_daemon(mac_override: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = Arc::new(Mutex::new(AppConfig::load()));
    let (preferred_mac, poll_secs, initial_lang) = {
        let g = cfg.lock().await;
        (
            mac_override.or(g.preferred_mac.clone()),
            g.reconnect_interval_secs.max(2),
            g.language,
        )
    };

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<DaemonCmd>();
    let window_child: Arc<StdMutex<Option<Child>>> = Arc::new(StdMutex::new(None));
    let tray = MdrTray {
        state: None,
        language: initial_lang,
        window_child: Arc::clone(&window_child),
        cmd_tx: cmd_tx.clone(),
    };

    let tray_handle = tray.assume_sni_available(true).spawn().await?;
    let active_session: Arc<Mutex<Option<MdrSession>>> = Arc::new(Mutex::new(None));
    let latest_state: Arc<RwLock<Option<DeviceState>>> = Arc::new(RwLock::new(None));

    // Start local Unix IPC server for the on-demand EQ/Settings GUI window.
    let ipc_session = Arc::clone(&active_session);
    let ipc_state = Arc::clone(&latest_state);
    let ipc_cfg = Arc::clone(&cfg);
    let ipc_cmd_tx = cmd_tx.clone();
    start_ipc_server(move |req| {
        let sess = Arc::clone(&ipc_session);
        let st = Arc::clone(&ipc_state);
        let cfg_ref = Arc::clone(&ipc_cfg);
        let tx = ipc_cmd_tx.clone();
        async move {
            match req {
                IpcRequest::GetState => {
                    let (lang_code, theme_code, accent_code) = {
                        let g = cfg_ref.lock().await;
                        (
                            g.language.as_code().to_string(),
                            g.theme_mode.as_code().to_string(),
                            g.accent_color.as_code().to_string(),
                        )
                    };
                    let guard = st.read().await;
                    let mut view = match &*guard {
                        Some(s) => s.to_view(),
                        None => {
                            let mut empty = DeviceState::default();
                            empty.bt_alias = "Disconnected".to_string();
                            empty.to_view()
                        }
                    };
                    view.language = lang_code;
                    view.theme_mode = theme_code;
                    view.accent_color = accent_code;
                    IpcResponse::State(view)
                }
                IpcRequest::SetEq { preset_id, bands } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        let id = EqPresetId::from_byte(preset_id);
                        match s.set_eq_preset(id, &bands).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetDsee { enabled } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s.set_upscaling(enabled).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetConnectionMode { priority } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s
                            .set_connection_mode(ConnectionPriority::from_byte(priority))
                            .await
                        {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetAutoPowerOff { delay } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s
                            .set_auto_power_off(AutoPowerOffDelay::from_byte(delay))
                            .await
                        {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetGeneralBool {
                    inquired_type,
                    enabled,
                } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s.set_general_setting_bool(inquired_type, enabled).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetNcAsmOnOff { enabled } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s.set_ncasm_on_off(enabled).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SwitchSource { mac } => {
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s.switch_multipoint_source(&mac).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::ControlPeer { action, mac } => {
                    let act = match action {
                        0 => PeripheralAction::Disconnect,
                        1 => PeripheralAction::Connect,
                        _ => PeripheralAction::Unpair,
                    };
                    let guard = sess.lock().await;
                    if let Some(s) = &*guard {
                        match s.control_peer(act, &mac).await {
                            Ok(()) => IpcResponse::Ok,
                            Err(e) => IpcResponse::Err(e.to_string()),
                        }
                    } else {
                        IpcResponse::Err("Not connected".into())
                    }
                }
                IpcRequest::SetLanguage { code } => {
                    let pref = LanguagePref::from_code(&code);
                    {
                        let mut g = cfg_ref.lock().await;
                        g.language = pref;
                        let _ = g.save();
                    }
                    let _ = tx.send(DaemonCmd::SetLanguage(pref));
                    IpcResponse::Ok
                }
                IpcRequest::SetAppearance {
                    theme_mode,
                    accent_color,
                } => {
                    let mode = ThemeMode::from_code(&theme_mode);
                    let accent = AccentColor::from_code(&accent_color);
                    {
                        let mut g = cfg_ref.lock().await;
                        g.theme_mode = mode;
                        g.accent_color = accent;
                        let _ = g.save();
                    }
                    let _ = tx.send(DaemonCmd::SetAppearance(mode, accent));
                    IpcResponse::Ok
                }
                IpcRequest::Refresh => {
                    let _ = tx.send(DaemonCmd::Refresh);
                    IpcResponse::Ok
                }
                IpcRequest::Reconnect => {
                    let _ = tx.send(DaemonCmd::Reconnect);
                    IpcResponse::Ok
                }
            }
        }
    })
    .await?;

    let mut reconnect_tick = tokio::time::interval(Duration::from_secs(poll_secs));
    let mut keepalive_tick = tokio::time::interval(Duration::from_secs(45));

    loop {
        tokio::select! {
            _ = reconnect_tick.tick() => {
                let needs_connect = {
                    let guard = active_session.lock().await;
                    match &*guard {
                        Some(s) => !s.is_alive(),
                        None => true,
                    }
                };
                if needs_connect {
                    if let Ok(devs) = discover_compatible_devices().await {
                        let ready = devs.into_iter().find(|d| {
                            d.connected && preferred_mac.as_deref().is_none_or(|m| m.eq_ignore_ascii_case(&d.address.to_string()))
                        });
                        if let Some(target) = ready {
                            info!(mac = %target.address, name = %target.name, "Connecting to headset");
                            match MdrSession::connect_device(target).await {
                                Ok(sess) => {
                                    attach_session_watcher(
                                        &sess,
                                        Arc::clone(&latest_state),
                                        tray_handle.clone(),
                                    );
                                    *active_session.lock().await = Some(sess);
                                }
                                Err(err) => {
                                    warn!(%err, "RFCOMM connection attempt failed");
                                }
                            }
                        } else {
                            *active_session.lock().await = None;
                            *latest_state.write().await = None;
                            tray_handle.update(|t| t.state = None).await;
                        }
                    }
                }
            }
            _ = keepalive_tick.tick() => {
                let sess = active_session.lock().await.clone();
                if let Some(s) = sess && s.is_alive() {
                    let _ = s.refresh_all().await;
                }
            }
            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    DaemonCmd::Quit => break,
                    DaemonCmd::SetLanguage(pref) => {
                        {
                            let mut g = cfg.lock().await;
                            g.language = pref;
                            let _ = g.save();
                        }
                        tray_handle.update(move |t| t.language = pref).await;
                    }
                    DaemonCmd::SetAppearance(mode, accent) => {
                        let mut g = cfg.lock().await;
                        g.theme_mode = mode;
                        g.accent_color = accent;
                        let _ = g.save();
                    }
                    DaemonCmd::Reconnect => {
                        *active_session.lock().await = None;
                        if let Ok(sess) = MdrSession::connect(preferred_mac.as_deref()).await {
                            attach_session_watcher(
                                &sess,
                                Arc::clone(&latest_state),
                                tray_handle.clone(),
                            );
                            *active_session.lock().await = Some(sess);
                        }
                    }
                    DaemonCmd::Refresh => {
                        if let Some(s) = active_session.lock().await.clone() && s.is_alive() {
                            let _ = s.refresh_all().await;
                        }
                    }
                    DaemonCmd::SetEq { preset_id, bands } => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_eq_preset(EqPresetId::from_byte(preset_id), &bands).await;
                        }
                    }
                    DaemonCmd::SetDsee(en) => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_upscaling(en).await;
                        }
                    }
                    DaemonCmd::SetConnectionMode(p) => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_connection_mode(p).await;
                        }
                    }
                    DaemonCmd::SetAutoPowerOff(d) => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_auto_power_off(d).await;
                        }
                    }
                    DaemonCmd::SetGeneralBool { inquired_type, enabled } => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_general_setting_bool(inquired_type, enabled).await;
                        }
                    }
                    DaemonCmd::SetNcAsmOnOff(en) => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.set_ncasm_on_off(en).await;
                        }
                    }
                    DaemonCmd::SwitchSource(mac) => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.switch_multipoint_source(&mac).await;
                        }
                    }
                    DaemonCmd::ControlPeer { action, mac } => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.control_peer(action, &mac).await;
                        }
                    }
                    DaemonCmd::PowerOff => {
                        if let Some(s) = active_session.lock().await.clone() {
                            let _ = s.power_off().await;
                        }
                    }
                }
            }
        }
    }

    tray_handle.shutdown().await;
    Ok(())
}

fn attach_session_watcher(
    sess: &MdrSession,
    latest_state: Arc<RwLock<Option<DeviceState>>>,
    tray_handle: ksni::Handle<MdrTray>,
) {
    let mut rx = sess.subscribe();
    tokio::spawn(async move {
        loop {
            let snap = rx.borrow().clone();
            *latest_state.write().await = Some(snap.clone());
            tray_handle
                .update(move |tray| {
                    tray.state = Some(snap);
                })
                .await;
            if rx.changed().await.is_err() {
                break;
            }
        }
    });
}
