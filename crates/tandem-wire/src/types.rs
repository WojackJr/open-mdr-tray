/// Protocol command table selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableKind {
    Table1,
    Table2,
}

/// Capabilities advertised dynamically by a connected accessory via `GET_SUPPORT_FUNCTION`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureId {
    // Table 1 — Core & Power
    Concierge,
    ConnectionStatus,
    CodecIndicator,
    UpscalingIndicator,
    KeepAlive,
    DisplayFwVersion,
    BatteryLevel,
    LeftRightBatteryLevel,
    CradleBatteryLevel,
    PowerOff,
    AutoPowerOff,
    AutoPowerOffWearingDetection,
    PowerSavingMode,
    BatteryWithThreshold,
    LeftRightBatteryWithThreshold,
    CradleBatteryWithThreshold,
    BatterySafeMode,
    CaringCharge,

    // Table 1 — Equalizer & Sound Effects
    PresetEq,
    Ebb,
    PresetEqNonCustomizable,
    PresetEqAndUltMode,
    SoundEffect,
    CustomEq,
    PresetEqAndErrorCode,

    // Table 1 — Noise Cancelling & Ambient Sound
    NcOnOff,
    NcOnOffAndAsmOnOff,
    NcModeAndAsmOnOff,
    NcOnOffAndAsmSeamless,
    NcModeAndAsmSeamless,
    AutoNcAsm,
    ModeNcAsmDualSingleSeamless,
    ModeNcAsmDualSeamless,
    AsmOnOff,
    AsmSeamless,
    NcAmbToggle,

    // Table 1 — Playback & Audio
    PlaybackControllerWithCallVol,
    PlaybackControllerWithCallVolMute,
    PlaybackController,
    ConnectionModeQualityVsStability,
    UpscalingAutoOff,
    ConnectionModeWithLdac,
    ConnectionModeClassicVsLe,
    UpscalingAutoOffWithReason,
    AssignableSettings,
    AssignableSettingsWithLimit,
    WearingDetectionPlayback,
    SmartTalkingMode,
    CallSettings,
    GeneralSetting1,
    GeneralSetting2,
    GeneralSetting3,
    GeneralSetting4,

    // Table 2 — Multipoint, Voice Guidance, LE Audio
    PairingDeviceMgmtClassicBt,
    SourceSwitchControl,
    PairingDeviceMgmtWithCod,
    PairingDeviceMgmtWithCodLe,
    MusicHandOver,
    VoiceGuidanceMtkNoLang,
    VoiceGuidanceMtkLang,
    VoiceGuidanceMtkLangVol,
    VoiceGuidanceSupportLang,
    VoiceGuidanceOnlyOnOff,
    VoiceGuidanceBatteryVoice,
    VoiceGuidancePowerSound,
    LeAudioConnectionState,
    LeAudioConnectionMode,

    /// Unmapped feature byte for forward compatibility.
    Other(TableKind, u8),
}

impl FeatureId {
    pub fn from_table_byte(table: TableKind, code: u8) -> Self {
        match (table, code) {
            (TableKind::Table1, 16) => Self::Concierge,
            (TableKind::Table1, 17) => Self::ConnectionStatus,
            (TableKind::Table1, 18) => Self::CodecIndicator,
            (TableKind::Table1, 19) => Self::UpscalingIndicator,
            (TableKind::Table1, 27) => Self::DisplayFwVersion,
            (TableKind::Table1, 32) => Self::BatteryLevel,
            (TableKind::Table1, 33) => Self::LeftRightBatteryLevel,
            (TableKind::Table1, 34) => Self::CradleBatteryLevel,
            (TableKind::Table1, 35) => Self::PowerOff,
            (TableKind::Table1, 36) => Self::AutoPowerOff,
            (TableKind::Table1, 37) => Self::AutoPowerOffWearingDetection,
            (TableKind::Table1, 38) => Self::PowerSavingMode,
            (TableKind::Table1, 39) => Self::KeepAlive,
            (TableKind::Table1, 40) => Self::BatteryWithThreshold,
            (TableKind::Table1, 41) => Self::LeftRightBatteryWithThreshold,
            (TableKind::Table1, 42) => Self::CradleBatteryWithThreshold,
            (TableKind::Table1, 43) => Self::BatterySafeMode,
            (TableKind::Table1, 44) => Self::CaringCharge,
            (TableKind::Table1, 80) => Self::PresetEq,
            (TableKind::Table1, 81) => Self::Ebb,
            (TableKind::Table1, 82) => Self::PresetEqNonCustomizable,
            (TableKind::Table1, 83) => Self::PresetEqAndUltMode,
            (TableKind::Table1, 84) => Self::SoundEffect,
            (TableKind::Table1, 85) => Self::CustomEq,
            (TableKind::Table1, 87) => Self::PresetEqAndErrorCode,
            (TableKind::Table1, 97) => Self::NcOnOff,
            (TableKind::Table1, 98) => Self::NcOnOffAndAsmOnOff,
            (TableKind::Table1, 99) => Self::NcModeAndAsmOnOff,
            (TableKind::Table1, 100) => Self::NcOnOffAndAsmSeamless,
            (TableKind::Table1, 101) => Self::NcModeAndAsmSeamless,
            (TableKind::Table1, 102) => Self::AsmOnOff,
            (TableKind::Table1, 103) => Self::AsmSeamless,
            (TableKind::Table1, 105) => Self::NcAmbToggle,
            (TableKind::Table1, 106) => Self::ModeNcAsmDualSingleSeamless,
            (TableKind::Table1, 107) => Self::ModeNcAsmDualSeamless,
            (TableKind::Table1, 112) => Self::AutoNcAsm,
            (TableKind::Table1, 0xA1) => Self::PlaybackControllerWithCallVol,
            (TableKind::Table1, 0xA2) => Self::PlaybackControllerWithCallVolMute,
            (TableKind::Table1, 0xA4) => Self::PlaybackController,
            (TableKind::Table1, 0xD1) => Self::GeneralSetting1,
            (TableKind::Table1, 0xD2) => Self::GeneralSetting2,
            (TableKind::Table1, 0xD3) => Self::GeneralSetting3,
            (TableKind::Table1, 0xD4) => Self::GeneralSetting4,
            (TableKind::Table1, 0xE1) => Self::ConnectionModeQualityVsStability,
            (TableKind::Table1, 0xE2) => Self::UpscalingAutoOff,
            (TableKind::Table1, 0xE3) => Self::ConnectionModeWithLdac,
            (TableKind::Table1, 0xE7) => Self::ConnectionModeClassicVsLe,
            (TableKind::Table1, 0xED) => Self::UpscalingAutoOffWithReason,
            (TableKind::Table1, 0xF1) => Self::WearingDetectionPlayback,
            (TableKind::Table1, 0xF2) => Self::SmartTalkingMode,
            (TableKind::Table1, 0xF3) => Self::AssignableSettings,
            (TableKind::Table1, 0xF8) => Self::CallSettings,
            (TableKind::Table1, 0xFE) => Self::AssignableSettingsWithLimit,

            (TableKind::Table2, 48) => Self::PairingDeviceMgmtClassicBt,
            (TableKind::Table2, 49) => Self::SourceSwitchControl,
            (TableKind::Table2, 50) => Self::PairingDeviceMgmtWithCod,
            (TableKind::Table2, 51) => Self::PairingDeviceMgmtWithCodLe,
            (TableKind::Table2, 52) => Self::MusicHandOver,
            (TableKind::Table2, 64) => Self::VoiceGuidanceMtkNoLang,
            (TableKind::Table2, 65) => Self::VoiceGuidanceMtkLang,
            (TableKind::Table2, 66) => Self::VoiceGuidanceMtkLangVol,
            (TableKind::Table2, 68) => Self::VoiceGuidanceSupportLang,
            (TableKind::Table2, 69) => Self::VoiceGuidanceOnlyOnOff,
            (TableKind::Table2, 70) => Self::VoiceGuidanceBatteryVoice,
            (TableKind::Table2, 71) => Self::VoiceGuidancePowerSound,
            (TableKind::Table2, 96) => Self::LeAudioConnectionState,
            (TableKind::Table2, 98) => Self::LeAudioConnectionMode,

            _ => Self::Other(table, code),
        }
    }
}

/// Capability entry returned during handshake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureDescriptor {
    pub feature: FeatureId,
    pub version: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioCodec {
    Unsettled,
    Sbc,
    Aac,
    Ldac,
    AptX,
    AptXHd,
    Lc3,
    Other,
    Unknown(u8),
}

impl AudioCodec {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x00 => Self::Unsettled,
            0x01 => Self::Sbc,
            0x02 => Self::Aac,
            0x10 => Self::Ldac,
            0x20 => Self::AptX,
            0x21 => Self::AptXHd,
            0x30 => Self::Lc3,
            0xFF => Self::Other,
            x => Self::Unknown(x),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unsettled => "—",
            Self::Sbc => "SBC",
            Self::Aac => "AAC",
            Self::Ldac => "LDAC",
            Self::AptX => "aptX",
            Self::AptXHd => "aptX HD",
            Self::Lc3 => "LC3",
            Self::Other => "Other",
            Self::Unknown(_) => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargingState {
    NotCharging,
    Charging,
    Unknown,
    Charged,
    Other(u8),
}

impl ChargingState {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::NotCharging,
            1 => Self::Charging,
            2 => Self::Unknown,
            3 => Self::Charged,
            x => Self::Other(x),
        }
    }

    pub fn is_charging(self) -> bool {
        matches!(self, Self::Charging)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryReading {
    pub level: u8,
    pub charging: ChargingState,
    pub threshold: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatterySnapshot {
    Single(BatteryReading),
    LeftRight {
        left: BatteryReading,
        right: BatteryReading,
    },
    Cradle(BatteryReading),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoPowerOffDelay {
    Minutes5,
    Minutes15,
    Minutes30,
    Minutes60,
    Minutes180,
    WhenRemovedFromEars,
    Disabled,
    Unknown(u8),
}

impl AutoPowerOffDelay {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x00 => Self::Minutes5,
            0x01 => Self::Minutes30,
            0x02 => Self::Minutes60,
            0x03 => Self::Minutes180,
            0x04 => Self::Minutes15,
            0x10 => Self::WhenRemovedFromEars,
            0x11 => Self::Disabled,
            x => Self::Unknown(x),
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::Minutes5 => 0x00,
            Self::Minutes30 => 0x01,
            Self::Minutes60 => 0x02,
            Self::Minutes180 => 0x03,
            Self::Minutes15 => 0x04,
            Self::WhenRemovedFromEars => 0x10,
            Self::Disabled => 0x11,
            Self::Unknown(x) => x,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Minutes5 => "5 min",
            Self::Minutes15 => "15 min",
            Self::Minutes30 => "30 min",
            Self::Minutes60 => "1 hour",
            Self::Minutes180 => "3 hours",
            Self::WhenRemovedFromEars => "When taken off",
            Self::Disabled => "Do not turn off",
            Self::Unknown(_) => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionPriority {
    SoundQuality,
    StableConnection,
    LowLatency,
    Unknown(u8),
}

impl ConnectionPriority {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::SoundQuality,
            1 => Self::StableConnection,
            2 => Self::LowLatency,
            x => Self::Unknown(x),
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::SoundQuality => 0,
            Self::StableConnection => 1,
            Self::LowLatency => 2,
            Self::Unknown(x) => x,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SoundQuality => "Priority on Sound Quality",
            Self::StableConnection => "Priority on Stable Connection",
            Self::LowLatency => "Low Latency",
            Self::Unknown(_) => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalingMode {
    Off,
    Auto,
    Unknown(u8),
}

impl UpscalingMode {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Off,
            1 => Self::Auto,
            x => Self::Unknown(x),
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Auto => 1,
            Self::Unknown(x) => x,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalingEffectType {
    DseeHx,
    Dsee,
    DseeHxAi,
    DseeUltimate,
    Unknown(u8),
}

impl UpscalingEffectType {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::DseeHx,
            1 => Self::Dsee,
            2 => Self::DseeHxAi,
            3 => Self::DseeUltimate,
            x => Self::Unknown(x),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DseeHx => "DSEE HX",
            Self::Dsee => "DSEE",
            Self::DseeHxAi => "DSEE HX AI",
            Self::DseeUltimate => "DSEE Ultimate",
            Self::Unknown(_) => "DSEE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalingEffectStatus {
    Off,
    Active,
    Inactive,
    Unknown(u8),
}

impl UpscalingEffectStatus {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Off,
            1 => Self::Active,
            2 => Self::Inactive,
            x => Self::Unknown(x),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EqPresetId {
    Off,
    Rock,
    Pop,
    Jazz,
    Dance,
    Edm,
    RnbHipHop,
    Acoustic,
    Bright,
    Excited,
    Mellow,
    Relaxed,
    Vocal,
    Treble,
    Bass,
    Speech,
    Heavy,
    Clear,
    Hard,
    Soft,
    Custom,
    User1,
    User2,
    User3,
    User4,
    User5,
    Unknown(u8),
}

impl EqPresetId {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Off,
            1 => Self::Rock,
            2 => Self::Pop,
            3 => Self::Jazz,
            4 => Self::Dance,
            5 => Self::Edm,
            6 => Self::RnbHipHop,
            7 => Self::Acoustic,
            16 => Self::Bright,
            17 => Self::Excited,
            18 => Self::Mellow,
            19 => Self::Relaxed,
            20 => Self::Vocal,
            21 => Self::Treble,
            22 => Self::Bass,
            23 => Self::Speech,
            48 => Self::Heavy,
            49 => Self::Clear,
            50 => Self::Hard,
            51 => Self::Soft,
            0xA0 => Self::Custom,
            0xA1 => Self::User1,
            0xA2 => Self::User2,
            0xA3 => Self::User3,
            0xA4 => Self::User4,
            0xA5 => Self::User5,
            x => Self::Unknown(x),
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Rock => 1,
            Self::Pop => 2,
            Self::Jazz => 3,
            Self::Dance => 4,
            Self::Edm => 5,
            Self::RnbHipHop => 6,
            Self::Acoustic => 7,
            Self::Bright => 16,
            Self::Excited => 17,
            Self::Mellow => 18,
            Self::Relaxed => 19,
            Self::Vocal => 20,
            Self::Treble => 21,
            Self::Bass => 22,
            Self::Speech => 23,
            Self::Heavy => 48,
            Self::Clear => 49,
            Self::Hard => 50,
            Self::Soft => 51,
            Self::Custom => 0xA0,
            Self::User1 => 0xA1,
            Self::User2 => 0xA2,
            Self::User3 => 0xA3,
            Self::User4 => 0xA4,
            Self::User5 => 0xA5,
            Self::Unknown(x) => x,
        }
    }

    pub fn default_name(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Rock => "Rock",
            Self::Pop => "Pop",
            Self::Jazz => "Jazz",
            Self::Dance => "Dance",
            Self::Edm => "EDM",
            Self::RnbHipHop => "R&B/Hip-Hop",
            Self::Acoustic => "Acoustic",
            Self::Bright => "Bright",
            Self::Excited => "Excited",
            Self::Mellow => "Mellow",
            Self::Relaxed => "Relaxed",
            Self::Vocal => "Vocal",
            Self::Treble => "Treble Boost",
            Self::Bass => "Bass Boost",
            Self::Speech => "Speech",
            Self::Heavy => "Heavy",
            Self::Clear => "Clear",
            Self::Hard => "Hard",
            Self::Soft => "Soft",
            Self::Custom => "Custom",
            Self::User1 => "Custom 1",
            Self::User2 => "Custom 2",
            Self::User3 => "Custom 3",
            Self::User4 => "Custom 4",
            Self::User5 => "Custom 5",
            Self::Unknown(_) => "Preset",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqPresetEntry {
    pub id: EqPresetId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EqBandDesc {
    Hz(u16),
    Khz(u16),
    ClearBass,
    Unspecified,
}

impl EqBandDesc {
    pub fn label(&self) -> String {
        match self {
            Self::Hz(hz) => format!("{hz} Hz"),
            Self::Khz(khz) => format!("{khz} kHz"),
            Self::ClearBass => "Clear Bass".to_string(),
            Self::Unspecified => "Band".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqCapability {
    pub inquired_type: u8,
    pub band_count: u8,
    pub level_steps: u8,
    pub presets: Vec<EqPresetEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqParams {
    pub inquired_type: u8,
    pub preset: EqPresetId,
    pub bands: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NcAsmMode {
    Off,
    NoiseCancelling,
    AmbientSound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcAsmParams {
    pub inquired_type: u8,
    pub value_change_status: u8,
    pub mode: NcAsmMode,
    pub ambient_level: u8,
    pub raw_tail: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedPeer {
    pub mac: String,
    pub connected_slot: u8,
    pub class_of_device: Option<u32>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeripheralSnapshot {
    pub inquired_type: u8,
    pub peers: Vec<PairedPeer>,
    pub playback_focus_slot: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeripheralAction {
    Disconnect = 0,
    Connect = 1,
    Unpair = 2,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceInfoValue {
    ModelName(String),
    FirmwareVersion(String),
    SeriesAndColor { series: u8, color: u8 },
    InstructionGuide(Vec<u8>),
    Unknown(u8, Vec<u8>),
}

/// Unified parsed message from either Table 1 or Table 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdrMessage {
    ProtocolInfo {
        protocol_version: u32,
        table1_enabled: bool,
        table2_enabled: bool,
    },
    CapabilityInfo {
        capability_counter: u8,
        unique_id: String,
    },
    DeviceInfo(DeviceInfoValue),
    SupportFunctions {
        table: TableKind,
        features: Vec<FeatureDescriptor>,
    },
    AudioCodec(AudioCodec),
    UpscalingEffect {
        effect_type: UpscalingEffectType,
        status: UpscalingEffectStatus,
    },
    Battery(BatterySnapshot),
    AutoPowerOffEnabled(bool),
    AutoPowerOffParam {
        active: AutoPowerOffDelay,
        wearing_active: AutoPowerOffDelay,
    },
    EqCapability(EqCapability),
    EqExtendedInfo {
        inquired_type: u8,
        bands: Vec<EqBandDesc>,
    },
    EqStatus {
        inquired_type: u8,
        enabled: bool,
    },
    EqParams(EqParams),
    ConnectionMode(ConnectionPriority),
    UpscalingMode {
        inquired_type: u8,
        mode: UpscalingMode,
    },
    NcAsmParams(NcAsmParams),
    PeripheralDevices(PeripheralSnapshot),
    SourceSwitchControl(bool),
    VoiceGuidanceEnabled {
        inquired_type: u8,
        enabled: bool,
    },
    GeneralSettingBoolean {
        inquired_type: u8,
        title: String,
        summary: Option<String>,
        enabled: Option<bool>,
    },
    Unhandled {
        table: TableKind,
        payload: Vec<u8>,
    },
}
