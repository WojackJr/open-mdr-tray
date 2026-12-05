use crate::table1::OutboundCommand;
use crate::types::{
    FeatureDescriptor, FeatureId, MdrMessage, PairedPeer, PeripheralAction, PeripheralSnapshot,
    TableKind,
};
use crate::{PacketKind, WireError};

/// Table 2 command opcodes.
pub mod op {
    pub const CONNECT_GET_SUPPORT_FUNCTION: u8 = 0x06;
    pub const CONNECT_RET_SUPPORT_FUNCTION: u8 = 0x07;

    pub const PERI_SET_STATUS: u8 = 0x34;
    pub const PERI_GET_PARAM: u8 = 0x36;
    pub const PERI_RET_PARAM: u8 = 0x37;
    pub const PERI_SET_PARAM: u8 = 0x38;
    pub const PERI_NTFY_PARAM: u8 = 0x39;
    pub const PERI_SET_EXTENDED_PARAM: u8 = 0x3C;
    pub const PERI_NTFY_EXTENDED_PARAM: u8 = 0x3D;

    pub const VOICE_GUIDANCE_GET_STATUS: u8 = 0x42;
    pub const VOICE_GUIDANCE_RET_STATUS: u8 = 0x43;
    pub const VOICE_GUIDANCE_NTFY_STATUS: u8 = 0x45;
    pub const VOICE_GUIDANCE_GET_PARAM: u8 = 0x46;
    pub const VOICE_GUIDANCE_RET_PARAM: u8 = 0x47;
    pub const VOICE_GUIDANCE_SET_PARAM: u8 = 0x48;
    pub const VOICE_GUIDANCE_NTFY_PARAM: u8 = 0x49;
}

pub fn get_support_function() -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![op::CONNECT_GET_SUPPORT_FUNCTION, 0x00],
    }
}

pub fn get_peripheral_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![op::PERI_GET_PARAM, inquired_type],
    }
}

pub fn set_source_switch_control(enabled: bool) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![op::PERI_SET_PARAM, 0x01, if enabled { 0x00 } else { 0x01 }],
    }
}

pub fn switch_playback_source(mac_ascii: &str) -> Result<OutboundCommand, WireError> {
    if mac_ascii.len() != 17 {
        return Err(WireError::MalformedPayload(op::PERI_SET_EXTENDED_PARAM));
    }
    let mut payload = Vec::with_capacity(19);
    payload.push(op::PERI_SET_EXTENDED_PARAM);
    payload.push(0x01); // SOURCE_SWITCH_CONTROL
    payload.extend_from_slice(mac_ascii.as_bytes());
    Ok(OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload,
    })
}

pub fn control_paired_peer(
    inquired_type: u8,
    action: PeripheralAction,
    mac_ascii: &str,
) -> Result<OutboundCommand, WireError> {
    if mac_ascii.len() != 17 {
        return Err(WireError::MalformedPayload(op::PERI_SET_EXTENDED_PARAM));
    }
    let mut payload = Vec::with_capacity(20);
    payload.push(op::PERI_SET_EXTENDED_PARAM);
    payload.push(inquired_type);
    payload.push(action as u8);
    payload.extend_from_slice(mac_ascii.as_bytes());
    Ok(OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload,
    })
}

pub fn set_pairing_inquiry_mode(inquired_type: u8, pairing_mode: bool) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![
            op::PERI_SET_STATUS,
            inquired_type,
            u8::from(pairing_mode), // 0 = Normal, 1 = InquiryScan
            0x00,                   // 0 = Enable
        ],
    }
}

pub fn get_voice_guidance_status(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![op::VOICE_GUIDANCE_GET_STATUS, inquired_type],
    }
}

pub fn get_voice_guidance_param(inquired_type: u8) -> OutboundCommand {
    OutboundCommand {
        kind: PacketKind::DataMdrTable2,
        payload: vec![op::VOICE_GUIDANCE_GET_PARAM, inquired_type],
    }
}

/// Parses a Table 2 (`DATA_MDR_NO2` / `SHOT_MDR_NO2`) command payload.
pub fn parse_message(payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.is_empty() {
        return Err(WireError::FrameTooShort(0));
    }
    let cmd = payload[0];
    match cmd {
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
                        feature: FeatureId::from_table_byte(TableKind::Table2, code),
                        version,
                    });
                }
            }
            Ok(MdrMessage::SupportFunctions {
                table: TableKind::Table2,
                features,
            })
        }
        op::PERI_RET_PARAM | op::PERI_NTFY_PARAM => parse_peripheral_param(cmd, payload),
        op::VOICE_GUIDANCE_RET_STATUS | op::VOICE_GUIDANCE_NTFY_STATUS => {
            if payload.len() >= 4 {
                Ok(MdrMessage::VoiceGuidanceEnabled {
                    inquired_type: payload[1],
                    enabled: payload[3] == 0,
                })
            } else if payload.len() >= 3 {
                Ok(MdrMessage::VoiceGuidanceEnabled {
                    inquired_type: payload[1],
                    enabled: payload[2] == 0,
                })
            } else {
                Err(WireError::MalformedPayload(cmd))
            }
        }
        op::VOICE_GUIDANCE_RET_PARAM | op::VOICE_GUIDANCE_NTFY_PARAM => {
            if payload.len() >= 3 {
                Ok(MdrMessage::VoiceGuidanceEnabled {
                    inquired_type: payload[1],
                    enabled: payload[2] == 0,
                })
            } else {
                Err(WireError::MalformedPayload(cmd))
            }
        }
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table2,
            payload: payload.to_vec(),
        }),
    }
}

fn parse_peripheral_param(cmd: u8, payload: &[u8]) -> Result<MdrMessage, WireError> {
    if payload.len() < 3 {
        return Err(WireError::MalformedPayload(cmd));
    }
    let inquired_type = payload[1];
    match inquired_type {
        1 => Ok(MdrMessage::SourceSwitchControl(payload[2] == 0)),
        0 | 2 => {
            let count = payload[2] as usize;
            let has_cod = inquired_type == 2;
            let mut peers = Vec::with_capacity(count);
            let mut cursor = 3;
            for _ in 0..count {
                let min_fixed = if has_cod { 22 } else { 19 };
                if payload.len() < cursor + min_fixed {
                    return Err(WireError::MalformedPayload(cmd));
                }
                let mac = std::str::from_utf8(&payload[cursor..cursor + 17])
                    .map_err(|_| WireError::InvalidUtf8)?
                    .to_string();
                let connected_slot = payload[cursor + 17];
                let (cod, name_len_idx) = if has_cod {
                    let cod = ((payload[cursor + 18] as u32) << 16)
                        | ((payload[cursor + 19] as u32) << 8)
                        | (payload[cursor + 20] as u32);
                    (Some(cod), cursor + 21)
                } else {
                    (None, cursor + 18)
                };
                let name_len = payload[name_len_idx] as usize;
                let name_start = name_len_idx + 1;
                if payload.len() < name_start + name_len {
                    return Err(WireError::MalformedPayload(cmd));
                }
                let name = std::str::from_utf8(&payload[name_start..name_start + name_len])
                    .map_err(|_| WireError::InvalidUtf8)?
                    .to_string();
                peers.push(PairedPeer {
                    mac,
                    connected_slot,
                    class_of_device: cod,
                    name,
                });
                cursor = name_start + name_len;
            }
            if payload.len() != cursor + 1 {
                return Err(WireError::MalformedPayload(cmd));
            }
            Ok(MdrMessage::PeripheralDevices(PeripheralSnapshot {
                inquired_type,
                peers,
                playback_focus_slot: payload[cursor],
            }))
        }
        _ => Ok(MdrMessage::Unhandled {
            table: TableKind::Table2,
            payload: payload.to_vec(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multipoint_devices_with_cod() {
        let mut pkt = vec![0x37, 0x02, 2];
        pkt.extend_from_slice(b"02:00:00:11:22:33");
        pkt.push(1); // connected slot 1
        pkt.extend_from_slice(&[0x00, 0x01, 0x0C]); // CoD
        pkt.push(7);
        pkt.extend_from_slice(b"Desktop");

        pkt.extend_from_slice(b"AA:BB:CC:DD:EE:FF");
        pkt.push(0); // disconnected
        pkt.extend_from_slice(&[0x00, 0x00, 0x00]);
        pkt.push(5);
        pkt.extend_from_slice(b"Phone");

        pkt.push(1); // playback focus slot 1

        let msg = parse_message(&pkt).unwrap();
        match msg {
            MdrMessage::PeripheralDevices(snap) => {
                assert_eq!(snap.peers.len(), 2);
                assert_eq!(snap.peers[0].name, "Desktop");
                assert_eq!(snap.peers[0].connected_slot, 1);
                assert_eq!(snap.peers[1].name, "Phone");
                assert_eq!(snap.playback_focus_slot, 1);
            }
            _ => panic!("unexpected variant"),
        }
    }
}
