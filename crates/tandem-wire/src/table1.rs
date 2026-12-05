use crate::types::{
    AudioCodec, AutoPowerOffDelay, BatteryReading, BatterySnapshot, ChargingState,
    ConnectionPriority, DeviceInfoValue, EqBandDesc, EqCapability, EqParams, EqPresetEntry,
    EqPresetId, FeatureDescriptor, FeatureId, MdrMessage, NcAsmMode, NcAsmParams, TableKind,
    UpscalingEffectStatus, UpscalingEffectType, UpscalingMode,
};
use crate::{PacketKind, WireError};

/// Table 1 command opcodes.
pub mod op {
    pub const CONNECT_GET_PROTOCOL_INFO: u8 = 0x00;
    pub const CONNECT_RET_PROTOCOL_INFO: u8 = 0x01;
    pub const CONNECT_GET_CAPABILITY_INFO: u8 = 0x02;
    pub const CONNECT_RET_CAPABILITY_INFO: u8 = 0x03;
    pub const CONNECT_GET_DEVICE_INFO: u8 = 0x04;
    pub const CONNECT_RET_DEVICE_INFO: u8 = 0x05;
    pub const CONNECT_GET_SUPPORT_FUNCTION: u8 = 0x06;
    pub const CONNECT_RET_SUPPORT_FUNCTION: u8 = 0x07;

    pub const COMMON_GET_STATUS: u8 = 0x12;
    pub const COMMON_RET_STATUS: u8 = 0x13;
    pub const COMMON_NTFY_STATUS: u8 = 0x15;

    pub const POWER_GET_STATUS: u8 = 0x22;
    pub const POWER_RET_STATUS: u8 = 0x23;
    pub const POWER_SET_STATUS: u8 = 0x24;
    pub const POWER_NTFY_STATUS: u8 = 0x25;
    pub const POWER_GET_PARAM: u8 = 0x26;
    pub const POWER_RET_PARAM: u8 = 0x27;
    pub const POWER_SET_PARAM: u8 = 0x28;
    pub const POWER_NTFY_PARAM: u8 = 0x29;

    pub const EQEBB_GET_CAPABILITY: u8 = 0x50;
    pub const EQEBB_RET_CAPABILITY: u8 = 0x51;
    pub const EQEBB_GET_STATUS: u8 = 0x52;
    pub const EQEBB_RET_STATUS: u8 = 0x53;
    pub const EQEBB_NTFY_STATUS: u8 = 0x55;
    pub const EQEBB_GET_PARAM: u8 = 0x56;
    pub const EQEBB_RET_PARAM: u8 = 0x57;
    pub const EQEBB_SET_PARAM: u8 = 0x58;
    pub const EQEBB_NTFY_PARAM: u8 = 0x59;
    pub const EQEBB_GET_EXTENDED_INFO: u8 = 0x5A;
    pub const EQEBB_RET_EXTENDED_INFO: u8 = 0x5B;

    pub const NCASM_GET_PARAM: u8 = 0x66;
    pub const NCASM_RET_PARAM: u8 = 0x67;
    pub const NCASM_SET_PARAM: u8 = 0x68;
    pub const NCASM_NTFY_PARAM: u8 = 0x69;

    pub const GENERAL_SETTING_GET_CAPABILITY: u8 = 0xD0;
    pub const GENERAL_SETTING_RET_CAPABILITY: u8 = 0xD1;
    pub const GENERAL_SETTING_GET_STATUS: u8 = 0xD2;
    pub const GENERAL_SETTING_RET_STATUS: u8 = 0xD3;
    pub const GENERAL_SETTING_NTFY_STATUS: u8 = 0xD5;
    pub const GENERAL_SETTING_GET_PARAM: u8 = 0xD6;
    pub const GENERAL_SETTING_RET_PARAM: u8 = 0xD7;
    pub const GENERAL_SETTING_SET_PARAM: u8 = 0xD8;
    pub const GENERAL_SETTING_NTFY_PARAM: u8 = 0xD9;

    pub const AUDIO_GET_PARAM: u8 = 0xE6;
    pub const AUDIO_RET_PARAM: u8 = 0xE7;
    pub const AUDIO_SET_PARAM: u8 = 0xE8;
    pub const AUDIO_NTFY_PARAM: u8 = 0xE9;
}

/// Device info sub-selectors (`CONNECT_GET_DEVICE_INFO`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceInfoKind {
    ModelName = 1,
    FirmwareVersion = 2,
    SeriesAndColor = 3,
    InstructionGuide = 4,
}

/// Outbound Table 1 command payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundCommand {
    pub kind: PacketKind,
    pub payload: Vec<u8>,
}

pub fn get_protocol_info() -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::CONNECT_GET_PROTOCOL_INFO, 0x00],
    }
}

pub fn get_capability_info() -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::CONNECT_GET_CAPABILITY_INFO, 0x00],
    }
}

pub fn get_device_info(info: DeviceInfoKind) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::CONNECT_GET_DEVICE_INFO, info as u8],
    }
}

pub fn get_support_function() -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::CONNECT_GET_SUPPORT_FUNCTION, 0x00],
    }
}

pub fn get_common_status(inquired: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::COMMON_GET_STATUS, inquired],
    }
}

pub fn get_power_status(inquired: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::POWER_GET_STATUS, inquired],
    }
}

pub fn get_power_param(inquired: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::POWER_GET_PARAM, inquired],
    }
}

pub fn set_auto_power_off(active: AutoPowerOffDelay, wearing: AutoPowerOffDelay) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::POWER_SET_PARAM, 0x04, active.as_byte(), wearing.as_byte()],
    }
}

pub fn power_off() -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::POWER_SET_STATUS, 0x03, 0x01],
    }
}

pub fn get_eq_capability(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::EQEBB_GET_CAPABILITY, inquired_type],
    }
}

pub fn get_eq_status(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::EQEBB_GET_STATUS, inquired_type],
    }
}

pub fn get_eq_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::EQEBB_GET_PARAM, inquired_type],
    }
}

pub fn get_eq_extended_info(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::EQEBB_GET_EXTENDED_INFO, inquired_type],
    }
}

pub fn set_preset_eq(inquired_type: u8, preset: EqPresetId, bands: &[u8]) -> OutboundCommand {
    let mut payload = Vec::with_capacity(4 + bands.len());
    payload.push(op::EQEBB_SET_PARAM);
    payload.push(inquired_type);
    payload.push(preset.as_byte());
    payload.push(bands.len() as u8);
    payload.extend_from_slice(bands);
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload,
    }
}

pub fn set_custom_eq(bands: &[u8]) -> OutboundCommand {
    let mut payload = Vec::with_capacity(3 + bands.len());
    payload.push(op::EQEBB_SET_PARAM);
    payload.push(49); // EqEbbInquiredType::CUSTOM_EQ
    payload.push(bands.len() as u8);
    payload.extend_from_slice(bands);
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload,
    }
}

pub fn get_audio_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::AUDIO_GET_PARAM, inquired_type],
    }
}

pub fn set_connection_mode(inquired_type: u8, priority: ConnectionPriority) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::AUDIO_SET_PARAM, inquired_type, priority.as_byte()],
    }
}

pub fn set_upscaling(inquired_type: u8, mode: UpscalingMode) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::AUDIO_SET_PARAM, inquired_type, mode.as_byte()],
    }
}

pub fn get_general_setting_capability(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::GENERAL_SETTING_GET_CAPABILITY, inquired_type, 0x01], // 0x01 = English
    }
}

pub fn get_general_setting_status(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::GENERAL_SETTING_GET_STATUS, inquired_type],
    }
}

pub fn get_general_setting_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::GENERAL_SETTING_GET_PARAM, inquired_type],
    }
}

pub fn set_general_setting_bool(inquired_type: u8, enabled: bool) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![
            op::GENERAL_SETTING_SET_PARAM,
            inquired_type,
            0x00, // BOOLEAN_TYPE
            if enabled { 0x00 } else { 0x01 },
        ],
    }
}

pub fn get_ncasm_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![op::NCASM_GET_PARAM, inquired_type],
    }
}

pub fn set_ncasm_on_off(inquired_type: u8, enabled: bool) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![
            op::NCASM_SET_PARAM,
            inquired_type,
            0x01, // ValueChangeStatus::CHANGED
            u8::from(enabled),
        ],
    }
}

pub fn set_ncasm_dual_seamless(
    inquired_type: u8,
    value_change: u8,
    nc_asm_on: bool,
    nc_or_asm: u8,
    ambient_mode: u8,
    ambient_level: u8,
) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdr,
        payload: vec![
            op::NCASM_SET_PARAM,
            inquired_type,
            value_change,
            u8::from(nc_asm_on),
            nc_or_asm,
            ambient_mode,
            ambient_level,
        ],
    }
}

fn read_len_prefixed_utf8(bytes: &[u8]) -> Result<(String, usize), WireError> {
    if bytes.is_empty() {
        return Err(WireError::FrameTooShort(0));
    }
    let len = bytes[0] as usize;
    if bytes.len() < 1 + len {
        return Err(WireError::LengthMismatch {
            declared: len,
            actual: bytes.len().saturating_sub(1),
        });
    }
    let s = std::str::from_utf8(&bytes[1..1 + len])
        .map_err(|_| WireError::InvalidUtf8)?
        .to_string();
    Ok((s, 1 + len))
}

/// Parses a Table 1 (`DATA_MDR` / `SHOT_MDR`) command payload.
pub fn parse_message(payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.is_empty() {
        return Err(WireError::FrameTooShort(0));
    }
    let cmd = payload[0];
    match cmd {
        op::CONNECT_RET_PROTOCOL_INFO => {
            if payload.len() != 8 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let protocol_version =
                u32::from_be_bytes([payload[2], payload[3], payload[4], payload[5]]);
            Ok(MdrMessage::ProtocolInfo {
                protocol_version,
                table1_enabled: payload[6] == 0,
                table2_enabled: payload[7] == 0,
            })
        }
        op::CONNECT_RET_CAPABILITY_INFO => {
            if payload.len() < 4 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let capability_counter = payload[2];
            let (unique_id, _) = read_len_prefixed_utf8(&payload[3..])?;
            Ok(MdrMessage::CapabilityInfo {
                capability_counter,
                unique_id,
            })
        }
        op::CONNECT_RET_DEVICE_INFO => {
            if payload.len() < 3 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let info_type = payload[1];
            match info_type {
                1 => {
                    let (name, _) = read_len_prefixed_utf8(&payload[2..])?;
                    Ok(MdrMessage::DeviceInfo(DeviceInfoValue::ModelName(name)))
                }
                2 => {
                    let (fw, _) = read_len_prefixed_utf8(&payload[2..])?;
                    Ok(MdrMessage::DeviceInfo(DeviceInfoValue::FirmwareVersion(fw)))
                }
                3 if payload.len() == 4 => {
                    Ok(MdrMessage::DeviceInfo(DeviceInfoValue::SeriesAndColor {
                        series: payload[2],
                        color: payload[3],
                    }))
                }
                4 => Ok(MdrMessage::DeviceInfo(DeviceInfoValue::InstructionGuide(
                    payload[2..].to_vec(),
                ))),
                other => Ok(MdrMessage::DeviceInfo(DeviceInfoValue::Unknown(
                    other,
                    payload[2..].to_vec(),
                ))),
            }
        }
        op::CONNECT_RET_SUPPORT_FUNCTION => {
            if payload.len() < 3 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let count = payload[2] as usize;
            if payload.len() != 3 + count * 2 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let mut features = Vec::with_capacity(count);
            for i in 0..count {
                let code = payload[3 + i * 2];
                let version = payload[4 + i * 2];
                if code != 0x00 {
                    features.push(FeatureDescriptor {
                        feature: FeatureId::from_table_byte(TableKind::Table1, code),
                        version,
                    });
                }
            }
            Ok(MdrMessage::SupportFunctions {
                table: TableKind::Table1,
                features,
            })
        }
        op::COMMON_RET_STATUS | op::COMMON_NTFY_STATUS => {
            if payload.len() < 3 {
                return Err(WireError::MalformedPayload(cmd));
            }
            match payload[1] {
                2 => Ok(MdrMessage::AudioCodec(AudioCodec::from_byte(payload[2]))),
                3 if payload.len() >= 4 => Ok(MdrMessage::UpscalingEffect {
                    effect_type: UpscalingEffectType::from_byte(payload[2]),
                    status: UpscalingEffectStatus::from_byte(payload[3]),
                }),
                _ => Ok(MdrMessage::Unhandled {
                    table: TableKind::Table1,
                    payload: payload.to_vec(),
                }),
            }
        }
        op::POWER_RET_STATUS | op::POWER_NTFY_STATUS => parse_power_status(cmd, payload),
        op::POWER_RET_PARAM | op::POWER_NTFY_PARAM => {
            if payload.len() >= 4 && payload[1] == 0x04 {
                Ok(MdrMessage::AutoPowerOffParam {
                    active: AutoPowerOffDelay::from_byte(payload[2]),
                    wearing_active: AutoPowerOffDelay::from_byte(payload[3]),
                })
            } else {
                Ok(MdrMessage::Unhandled {
                    table: TableKind::Table1,
                    payload: payload.to_vec(),
                })
            }
        }
        op::EQEBB_RET_CAPABILITY => parse_eq_capability(cmd, payload),
        op::EQEBB_RET_EXTENDED_INFO => parse_eq_extended_info(cmd, payload),
        op::EQEBB_RET_STATUS | op::EQEBB_NTFY_STATUS => {
            if payload.len() < 3 {
                return Err(WireError::MalformedPayload(cmd));
            }
            Ok(MdrMessage::EqStatus {
                inquired_type: payload[1],
                enabled: payload[2] == 0,
            })
        }
        op::EQEBB_RET_PARAM | op::EQEBB_NTFY_PARAM => parse_eq_param(cmd, payload),
        op::AUDIO_RET_PARAM | op::AUDIO_NTFY_PARAM => parse_audio_param(cmd, payload),
        op::NCASM_RET_PARAM | op::NCASM_NTFY_PARAM => parse_ncasm_param(cmd, payload),
        op::GENERAL_SETTING_RET_CAPABILITY => parse_general_setting_cap(cmd, payload),
        op::GENERAL_SETTING_RET_PARAM | op::GENERAL_SETTING_NTFY_PARAM => {
            parse_general_setting_param(cmd, payload)
        }
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_power_status(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    match payload[1] {
        0 if payload.len() >= 4 => Ok(MdrMessage::Battery(BatterySnapshot::Single(
            BatteryReading {
                level: payload[2],
                charging: ChargingState::from_byte(payload[3]),
                threshold: None,
            },
        ))),
        8 if payload.len() >= 5 => Ok(MdrMessage::Battery(BatterySnapshot::Single(
            BatteryReading {
                level: payload[2],
                charging: ChargingState::from_byte(payload[3]),
                threshold: Some(payload[4]),
            },
        ))),
        1 if payload.len() >= 6 => Ok(MdrMessage::Battery(BatterySnapshot::LeftRight {
            left: BatteryReading {
                level: payload[2],
                charging: ChargingState::from_byte(payload[3]),
                threshold: None,
            },
            right: BatteryReading {
                level: payload[4],
                charging: ChargingState::from_byte(payload[5]),
                threshold: None,
            },
        })),
        9 if payload.len() >= 8 => Ok(MdrMessage::Battery(BatterySnapshot::LeftRight {
            left: BatteryReading {
                level: payload[2],
                charging: ChargingState::from_byte(payload[3]),
                threshold: Some(payload[4]),
            },
            right: BatteryReading {
                level: payload[5],
                charging: ChargingState::from_byte(payload[6]),
                threshold: Some(payload[7]),
            },
        })),
        2 if payload.len() >= 4 => Ok(MdrMessage::Battery(BatterySnapshot::Cradle(
            BatteryReading {
                level: payload[2],
                charging: ChargingState::from_byte(payload[3]),
                threshold: None,
            },
        ))),
        4 => Ok(MdrMessage::AutoPowerOffEnabled(payload[2] == 0)),
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_eq_capability(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 4 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    match inquired_type {
        // PRESET_EQ (0), PRESET_EQ_NONCUSTOMIZABLE (2), PRESET_EQ_AND_ERRORCODE (4)
        0 | 2 | 4 => {
            if payload.len() < 5 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let band_count = payload[2];
            let level_steps = payload[3];
            let preset_count = payload[4] as usize;
            let mut presets = Vec::with_capacity(preset_count);
            let mut cursor = 5;
            while cursor < payload.len() {
                let id = EqPresetId::from_byte(payload[cursor]);
                let (name, consumed) = read_len_prefixed_utf8(&payload[cursor + 1..])?;
                let display_name = if name.is_empty() {
                    id.default_name().to_string()
                } else {
                    name
                };
                presets.push(EqPresetEntry {
                    id,
                    name: display_name,
                });
                cursor += 1 + consumed;
            }
            Ok(MdrMessage::EqCapability(EqCapability {
                inquired_type,
                band_count,
                level_steps,
                presets,
            }))
        }
        // CUSTOM_EQ (49)
        49 => Ok(MdrMessage::EqCapability(EqCapability {
            inquired_type,
            band_count: payload[2],
            level_steps: payload[3],
            presets: Vec::new(),
        })),
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_eq_extended_info(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    let count = payload[2] as usize;
    if payload.len() < 3 + count * 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let mut bands = Vec::with_capacity(count);
    for i in 0..count {
        let off = 3 + i * 3;
        let info_kind = payload[off];
        let value = u16::from_be_bytes([payload[off + 1], payload[off + 2]]);
        let desc = match info_kind {
            1 => EqBandDesc::Hz(value),
            2 => EqBandDesc::Khz(value),
            16 if value == 1 => EqBandDesc::ClearBass,
            _ => EqBandDesc::Unspecified,
        };
        bands.push(desc);
    }
    Ok(MdrMessage::EqExtendedInfo {
        inquired_type,
        bands,
    })
}

fn parse_eq_param(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    match inquired_type {
        0 | 2 | 4 => {
            if payload.len() < 4 {
                return Err(WireError::MalformedPayload(cmd));
            }
            let preset = EqPresetId::from_byte(payload[2]);
            let count = payload[3] as usize;
            if payload.len() < 4 + count {
                return Err(WireError::MalformedPayload(cmd));
            }
            Ok(MdrMessage::EqParams(EqParams {
                inquired_type,
                preset,
                bands: payload[4..4 + count].to_vec(),
            }))
        }
        49 => {
            let count = payload[2] as usize;
            if payload.len() < 3 + count {
                return Err(WireError::MalformedPayload(cmd));
            }
            Ok(MdrMessage::EqParams(EqParams {
                inquired_type,
                preset: EqPresetId::Custom,
                bands: payload[3..3 + count].to_vec(),
            }))
        }
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_audio_param(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    match inquired_type {
        0 | 5 => Ok(MdrMessage::ConnectionMode(ConnectionPriority::from_byte(
            payload[2],
        ))),
        1 | 11 => Ok(MdrMessage::UpscalingMode {
            inquired_type,
            mode: UpscalingMode::from_byte(payload[2]),
        }),
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_ncasm_param(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 4 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    let value_change_status = payload[2];
    let on_off = payload[3] != 0;
    let mode = if !on_off {
        NcAsmMode::Off
    } else if payload.len() >= 5 && payload[4] == 1 {
        NcAsmMode::AmbientSound
    } else {
        NcAsmMode::NoiseCancelling
    };
    let ambient_level = if payload.len() >= 7 {
        payload[6]
    } else if payload.len() >= 6 {
        payload[5]
    } else {
        0
    };
    Ok(MdrMessage::NcAsmParams(NcAsmParams {
        inquired_type,
        value_change_status,
        mode,
        ambient_level,
        raw_tail: payload[4..].to_vec(),
    }))
}

fn parse_general_setting_cap(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 6 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    let setting_type = payload[2];
    if setting_type != 0 {
        return Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        });
    }
    // payload[3] = GsStringFormat, payload[4..] = len-prefixed title + len-prefixed summary
    let (title, consumed) = read_len_prefixed_utf8(&payload[4..])?;
    let summary = if payload.len() > 4 + consumed {
        let (s, _) = read_len_prefixed_utf8(&payload[4 + consumed..])?;
        if s.is_empty() { None } else { Some(s) }
    } else {
        None
    };
    Ok(MdrMessage::GeneralSettingBoolean {
        inquired_type,
        title,
        summary,
        enabled: None,
    })
}

fn parse_general_setting_param(_cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() == 4 && payload[2] == 0 {
        Ok(MdrMessage::GeneralSettingBoolean {
            inquired_type: payload[1],
            title: String::new(),
            summary: None,
            enabled: Some(payload[3] == 0),
        })
    } else {
        Ok(MdrMessage::Unhandled {
            table: TableKind::Table1,
            payload: payload.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_protocol_and_device_info() {
        let proto = [0x01, 0x00, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00];
        assert_eq!(
            parse_message(&proto).unwrap(),
            MdrMessage::ProtocolInfo {
                protocol_version: 0x3000,
                table1_enabled: true,
                table2_enabled: true,
            }
        );

        let mut model = vec![0x05, 0x01, 8];
        model.extend_from_slice(b"WH-CH520");
        assert_eq!(
            parse_message(&model).unwrap(),
            MdrMessage::DeviceInfo(DeviceInfoValue::ModelName("WH-CH520".to_string()))
        );
    }

    #[test]
    fn parses_battery_and_codec_and_eq() {
        let bat = [0x23, 0x00, 75, 0x01];
        assert_eq!(
            parse_message(&bat).unwrap(),
            MdrMessage::Battery(BatterySnapshot::Single(BatteryReading {
                level: 75,
                charging: ChargingState::Charging,
                threshold: None,
            }))
        );

        let codec = [0x13, 0x02, 0x02];
        assert_eq!(
            parse_message(&codec).unwrap(),
            MdrMessage::AudioCodec(AudioCodec::Aac)
        );

        let eq = [0x57, 0x00, 0xA0, 5, 10, 12, 8, 11, 13];
        assert_eq!(
            parse_message(&eq).unwrap(),
            MdrMessage::EqParams(EqParams {
                inquired_type: 0,
                preset: EqPresetId::Custom,
                bands: vec![10, 12, 8, 11, 13],
            })
        );
    }

    #[test]
    fn parses_general_setting_and_ncasm() {
        let mut gs_cap = vec![0xD1, 0xD1, 0x00, 0x01, 18];
        gs_cap.extend_from_slice(b"MULTIPOINT_SETTING");
        gs_cap.push(0);
        match parse_message(&gs_cap).unwrap() {
            MdrMessage::GeneralSettingBoolean {
                inquired_type,
                title,
                ..
            } => {
                assert_eq!(inquired_type, 0xD1);
                assert_eq!(title, "MULTIPOINT_SETTING");
            }
            _ => panic!("expected GeneralSettingBoolean"),
        }

        let gs_param = [0xD7, 0xD1, 0x00, 0x00];
        assert!(matches!(
            parse_message(&gs_param).unwrap(),
            MdrMessage::GeneralSettingBoolean {
                enabled: Some(true),
                ..
            }
        ));

        let nc = [0x67, 0x17, 0x01, 0x01, 0x00, 0x00, 10];
        match parse_message(&nc).unwrap() {
            MdrMessage::NcAsmParams(p) => {
                assert_eq!(p.mode, NcAsmMode::NoiseCancelling);
                assert_eq!(p.ambient_level, 10);
            }
            _ => panic!("expected NcAsmParams"),
        }
    }
}
