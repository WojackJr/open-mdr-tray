use serde::{Deserialize, Serialize};
use tandem_wire::{
    AudioCodec, AutoPowerOffDelay, BatterySnapshot, ConnectionPriority, DeviceInfoValue,
    EqBandDesc, EqCapability, EqParams, FeatureDescriptor, FeatureId, MdrMessage, NcAsmParams,
    PeripheralSnapshot, TableKind, UpscalingEffectStatus, UpscalingEffectType, UpscalingMode,
};

/// Live snapshot of a connected accessory, built dynamically from its reported capabilities.
#[derive(Debug, Clone, Default)]
pub struct DeviceState {
    pub connected: bool,
    pub mac: String,
    pub bt_alias: String,
    pub protocol_version: Option<u32>,
    pub table1_enabled: bool,
    pub table2_enabled: bool,
    pub model_name: Option<String>,
    pub firmware_version: Option<String>,
    pub unique_id: Option<String>,
    pub features_t1: Vec<FeatureDescriptor>,
    pub features_t2: Vec<FeatureDescriptor>,

    pub battery: Option<BatterySnapshot>,
    pub codec: Option<AudioCodec>,
    pub upscaling_effect: Option<(UpscalingEffectType, UpscalingEffectStatus)>,
    pub upscaling_mode: Option<(u8, UpscalingMode)>,
    pub connection_mode: Option<(u8, ConnectionPriority)>,
    pub auto_power_off_enabled: Option<bool>,
    pub auto_power_off: Option<AutoPowerOffDelay>,

    pub eq_capability: Option<EqCapability>,
    pub eq_bands_desc: Vec<EqBandDesc>,
    pub eq_enabled: Option<bool>,
    pub eq_params: Option<EqParams>,

    pub ncasm: Option<NcAsmParams>,
    pub peripheral: Option<PeripheralSnapshot>,
    pub source_switch_control: Option<bool>,
    pub voice_guidance: Option<(u8, bool)>,
    pub general_settings: Vec<GeneralSettingState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettingState {
    pub inquired_type: u8,
    pub title: String,
    pub summary: Option<String>,
    pub enabled: Option<bool>,
}

impl DeviceState {
    pub fn display_name(&self) -> &str {
        self.model_name
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.bt_alias)
    }

    pub fn has_t1(&self, feature: FeatureId) -> bool {
        self.features_t1.iter().any(|f| f.feature == feature)
    }

    pub fn has_t2(&self, feature: FeatureId) -> bool {
        self.features_t2.iter().any(|f| f.feature == feature)
    }

    /// Returns the Table 1 `EqEbbInquiredType` byte if preset EQ is supported.
    pub fn preset_eq_inquired_type(&self) -> Option<u8> {
        if self.has_t1(FeatureId::PresetEq) {
            Some(0)
        } else if self.has_t1(FeatureId::PresetEqNonCustomizable) {
            Some(2)
        } else if self.has_t1(FeatureId::PresetEqAndErrorCode) {
            Some(4)
        } else {
            None
        }
    }

    /// Returns the Table 1 `AudioInquiredType` byte for DSEE / Upscaling if supported.
    pub fn upscaling_inquired_type(&self) -> Option<u8> {
        if self.has_t1(FeatureId::UpscalingAutoOffWithReason) {
            Some(11)
        } else if self.has_t1(FeatureId::UpscalingAutoOff) {
            Some(1)
        } else {
            None
        }
    }

    /// Returns the Table 1 `AudioInquiredType` byte for Connection Priority if supported.
    pub fn connection_mode_inquired_type(&self) -> Option<u8> {
        if self.has_t1(FeatureId::ConnectionModeClassicVsLe) {
            Some(5)
        } else if self.has_t1(FeatureId::ConnectionModeQualityVsStability)
            || self.has_t1(FeatureId::ConnectionModeWithLdac)
        {
            Some(0)
        } else {
            None
        }
    }

    /// Returns the Table 2 `PeripheralInquiredType` byte for paired/multipoint management.
    pub fn peripheral_inquired_type(&self) -> Option<u8> {
        if self.has_t2(FeatureId::PairingDeviceMgmtWithCod) {
            Some(2)
        } else if self.has_t2(FeatureId::PairingDeviceMgmtClassicBt) {
            Some(0)
        } else {
            None
        }
    }

    /// Returns the Table 1 `NcAsmInquiredType` byte if NC/Ambient sound is supported.
    pub fn ncasm_inquired_type(&self) -> Option<u8> {
        if self.has_t1(FeatureId::ModeNcAsmDualSeamless) {
            Some(23)
        } else if self.has_t1(FeatureId::ModeNcAsmDualSingleSeamless) {
            Some(22)
        } else if self.has_t1(FeatureId::NcOnOffAndAsmSeamless) {
            Some(19)
        } else if self.has_t1(FeatureId::NcOnOffAndAsmOnOff) {
            Some(17)
        } else if self.has_t1(FeatureId::NcOnOff) {
            Some(1)
        } else if self.has_t1(FeatureId::NcAmbToggle) {
            Some(48)
        } else {
            None
        }
    }

    /// Primary battery percentage summary if available.
    pub fn primary_battery_pct(&self) -> Option<u8> {
        match &self.battery {
            Some(BatterySnapshot::Single(r)) => Some(r.level),
            Some(BatterySnapshot::LeftRight { left, right }) => {
                Some(left.level.min(right.level))
            }
            Some(BatterySnapshot::Cradle(r)) => Some(r.level),
            None => None,
        }
    }

    pub fn battery_summary(&self) -> String {
        match &self.battery {
            Some(BatterySnapshot::Single(r)) => {
                if r.charging.is_charging() {
                    format!("{}% (Charging)", r.level)
                } else {
                    format!("{}%", r.level)
                }
            }
            Some(BatterySnapshot::LeftRight { left, right }) => {
                format!("L {}% / R {}%", left.level, right.level)
            }
            Some(BatterySnapshot::Cradle(r)) => format!("Case {}%", r.level),
            None => "Unknown".to_string(),
        }
    }

    /// Applies an inbound parsed message to update live state.
    pub fn apply(&mut self, msg: MdrMessage) {
        match msg {
            MdrMessage::ProtocolInfo {
                protocol_version,
                table1_enabled,
                table2_enabled,
            } => {
                self.protocol_version = Some(protocol_version);
                self.table1_enabled = table1_enabled;
                self.table2_enabled = table2_enabled;
            }
            MdrMessage::CapabilityInfo { unique_id, .. } => {
                self.unique_id = Some(unique_id);
            }
            MdrMessage::DeviceInfo(info) => match info {
                DeviceInfoValue::ModelName(n) => self.model_name = Some(n),
                DeviceInfoValue::FirmwareVersion(fw) => self.firmware_version = Some(fw),
                _ => {}
            },
            MdrMessage::SupportFunctions { table, features } => match table {
                TableKind::Table1 => self.features_t1 = features,
                TableKind::Table2 => self.features_t2 = features,
            },
            MdrMessage::AudioCodec(c) => self.codec = Some(c),
            MdrMessage::UpscalingEffect {
                effect_type,
                status,
            } => {
                self.upscaling_effect = Some((effect_type, status));
            }
            MdrMessage::Battery(b) => self.battery = Some(b),
            MdrMessage::AutoPowerOffEnabled(v) => self.auto_power_off_enabled = Some(v),
            MdrMessage::AutoPowerOffParam { active, .. } => {
                self.auto_power_off = Some(active);
            }
            MdrMessage::EqCapability(cap) => self.eq_capability = Some(cap),
            MdrMessage::EqExtendedInfo { bands, .. } => self.eq_bands_desc = bands,
            MdrMessage::EqStatus { enabled, .. } => self.eq_enabled = Some(enabled),
            MdrMessage::EqParams(p) => self.eq_params = Some(p),
            MdrMessage::ConnectionMode(mode) => {
                let kind = self.connection_mode_inquired_type().unwrap_or(0);
                self.connection_mode = Some((kind, mode));
            }
            MdrMessage::UpscalingMode {
                inquired_type,
                mode,
            } => {
                self.upscaling_mode = Some((inquired_type, mode));
            }
            MdrMessage::NcAsmParams(p) => self.ncasm = Some(p),
            MdrMessage::PeripheralDevices(snap) => self.peripheral = Some(snap),
            MdrMessage::SourceSwitchControl(v) => self.source_switch_control = Some(v),
            MdrMessage::VoiceGuidanceEnabled {
                inquired_type,
                enabled,
            } => {
                self.voice_guidance = Some((inquired_type, enabled));
            }
            MdrMessage::GeneralSettingBoolean {
                inquired_type,
                title,
                summary,
                enabled,
            } => {
                if let Some(existing) = self
                    .general_settings
                    .iter_mut()
                    .find(|g| g.inquired_type == inquired_type)
                {
                    if !title.is_empty() {
                        existing.title = title;
                    }
                    if summary.is_some() {
                        existing.summary = summary;
                    }
                    if enabled.is_some() {
                        existing.enabled = enabled;
                    }
                } else {
                    self.general_settings.push(GeneralSettingState {
                        inquired_type,
                        title,
                        summary,
                        enabled,
                    });
                }
            }
            MdrMessage::Unhandled { .. } => {}
        }
    }

    pub fn to_view(&self) -> DeviceView {
        let eq = self.eq_params.as_ref().map(|p| {
            let cap = self.eq_capability.as_ref();
            let level_steps = cap.map(|c| c.level_steps).unwrap_or(21);
            let presets = cap
                .map(|c| {
                    c.presets
                        .iter()
                        .map(|e| (e.id.as_byte(), e.name.clone()))
                        .collect()
                })
                .unwrap_or_default();
            let band_labels = if self.eq_bands_desc.len() == p.bands.len() {
                self.eq_bands_desc.iter().map(|b| b.label()).collect()
            } else {
                (0..p.bands.len()).map(|i| format!("Band {}", i + 1)).collect()
            };
            EqView {
                inquired_type: p.inquired_type,
                preset_id: p.preset.as_byte(),
                preset_name: p.preset.default_name().to_string(),
                level_steps,
                bands: p.bands.clone(),
                band_labels,
                presets,
            }
        });

        DeviceView {
            connected: self.connected,
            mac: self.mac.clone(),
            name: self.display_name().to_string(),
            firmware: self.firmware_version.clone(),
            battery_text: self.battery_summary(),
            battery_pct: self.primary_battery_pct(),
            codec: self.codec.map(|c| c.label().to_string()),
            dsee_supported: self.upscaling_inquired_type().is_some(),
            dsee_enabled: self
                .upscaling_mode
                .map(|(_, m)| matches!(m, UpscalingMode::Auto)),
            connection_mode_supported: self.connection_mode_inquired_type().is_some(),
            connection_mode: self.connection_mode.map(|(_, m)| m.as_byte()),
            auto_power_off_supported: self.has_t1(FeatureId::AutoPowerOff),
            auto_power_off: self.auto_power_off.map(|d| d.as_byte()),
            eq,
            peers: self
                .peripheral
                .as_ref()
                .map(|p| {
                    p.peers
                        .iter()
                        .map(|peer| PeerView {
                            mac: peer.mac.clone(),
                            name: peer.name.clone(),
                            connected_slot: peer.connected_slot,
                            is_playback_focus: peer.connected_slot != 0
                                && peer.connected_slot == p.playback_focus_slot,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            source_switch_control: self.source_switch_control,
            general_settings: self.general_settings.clone(),
            ncasm_supported: self.ncasm_inquired_type().is_some(),
            ncasm_mode: self.ncasm.as_ref().map(|n| format!("{:?}", n.mode)),
            language: "auto".to_string(),
            theme_mode: "dark".to_string(),
            accent_color: "blue".to_string(),
        }
    }
}

/// Serializable snapshot shared over IPC between the tray daemon and the EQ/settings window.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceView {
    pub connected: bool,
    pub mac: String,
    pub name: String,
    pub firmware: Option<String>,
    pub battery_text: String,
    pub battery_pct: Option<u8>,
    pub codec: Option<String>,
    pub dsee_supported: bool,
    pub dsee_enabled: Option<bool>,
    pub connection_mode_supported: bool,
    pub connection_mode: Option<u8>,
    pub auto_power_off_supported: bool,
    pub auto_power_off: Option<u8>,
    pub eq: Option<EqView>,
    pub peers: Vec<PeerView>,
    pub source_switch_control: Option<bool>,
    pub general_settings: Vec<GeneralSettingState>,
    pub ncasm_supported: bool,
    pub ncasm_mode: Option<String>,
    pub language: String,
    pub theme_mode: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqView {
    pub inquired_type: u8,
    pub preset_id: u8,
    pub preset_name: String,
    pub level_steps: u8,
    pub bands: Vec<u8>,
    pub band_labels: Vec<String>,
    pub presets: Vec<(u8, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerView {
    pub mac: String,
    pub name: String,
    pub connected_slot: u8,
    pub is_playback_focus: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tandem_wire::{EqPresetEntry, EqPresetId, PairedPeer};

    #[test]
    fn dynamic_capabilities_build_view_accurately() {
        let mut s = DeviceState::default();
        s.connected = true;
        s.mac = "02:00:00:11:22:33".into();
        s.apply(MdrMessage::DeviceInfo(DeviceInfoValue::ModelName(
            "WH-CH520".into(),
        )));
        s.apply(MdrMessage::SupportFunctions {
            table: TableKind::Table1,
            features: vec![
                FeatureDescriptor {
                    feature: FeatureId::BatteryLevel,
                    version: 255,
                },
                FeatureDescriptor {
                    feature: FeatureId::PresetEq,
                    version: 9,
                },
                FeatureDescriptor {
                    feature: FeatureId::UpscalingAutoOff,
                    version: 20,
                },
                FeatureDescriptor {
                    feature: FeatureId::GeneralSetting1,
                    version: 22,
                },
            ],
        });
        s.apply(MdrMessage::EqCapability(EqCapability {
            inquired_type: 0,
            band_count: 6,
            level_steps: 21,
            presets: vec![EqPresetEntry {
                id: EqPresetId::Off,
                name: "Off".into(),
            }],
        }));
        s.apply(MdrMessage::EqParams(EqParams {
            inquired_type: 0,
            preset: EqPresetId::Off,
            bands: vec![10, 10, 10, 10, 10, 10],
        }));
        s.apply(MdrMessage::PeripheralDevices(PeripheralSnapshot {
            inquired_type: 0,
            peers: vec![PairedPeer {
                mac: "02:00:00:44:55:66".into(),
                connected_slot: 2,
                class_of_device: None,
                name: "Laptop".into(),
            }],
            playback_focus_slot: 2,
        }));

        let view = s.to_view();
        assert_eq!(view.name, "WH-CH520");
        assert!(view.dsee_supported);
        assert!(!view.auto_power_off_supported);
        assert!(!view.ncasm_supported);
        assert_eq!(view.theme_mode, "dark");
        assert_eq!(view.accent_color, "blue");
        assert_eq!(crate::ThemeMode::from_code("light"), crate::ThemeMode::Light);
        assert_eq!(
            crate::AccentColor::from_code("green"),
            crate::AccentColor::Green
        );
        assert_eq!(view.eq.unwrap().bands.len(), 6);
        assert!(view.peers[0].is_playback_focus);
    }
}
