use crate::WireError;

/// Start-of-frame delimiter (`'>'`).
pub const START_MARKER: u8 = 0x3E;
/// End-of-frame delimiter (`'<'`).
pub const END_MARKER: u8 = 0x3C;
/// Escape prefix byte (`'='`).
pub const ESCAPE_BYTE: u8 = 0x3D;

/// Link-layer packet category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PacketKind {
    Data,
    Ack,
    DataMcNo1,
    DataSsh,
    DataIcd,
    DataEv,
    DataMdr,
    DataCommon,
    DataMdrTable2,
    Shot,
    ShotMcNo1,
    ShotIcd,
    ShotEv,
    ShotMdr,
    ShotCommon,
    ShotMdrTable2,
    LargeDataSsh,
    LargeDataMdr,
    LargeDataCommon,
    Unknown(u8),
}

impl PacketKind {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x00 => Self::Data,
            0x01 => Self::Ack,
            0x02 => Self::DataMcNo1,
            0x07 => Self::DataSsh,
            0x09 => Self::DataIcd,
            0x0A => Self::DataEv,
            0x0C => Self::DataMdr,
            0x0D => Self::DataCommon,
            0x0E => Self::DataMdrTable2,
            0x10 => Self::Shot,
            0x12 => Self::ShotMcNo1,
            0x19 => Self::ShotIcd,
            0x1A => Self::ShotEv,
            0x1C => Self::ShotMdr,
            0x1D => Self::ShotCommon,
            0x1E => Self::ShotMdrTable2,
            0x27 => Self::LargeDataSsh,
            0x2C => Self::LargeDataMdr,
            0x2D => Self::LargeDataCommon,
            other => Self::Unknown(other),
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::Data => 0x00,
            Self::Ack => 0x01,
            Self::DataMcNo1 => 0x02,
            Self::DataSsh => 0x07,
            Self::DataIcd => 0x09,
            Self::DataEv => 0x0A,
            Self::DataMdr => 0x0C,
            Self::DataCommon => 0x0D,
            Self::DataMdrTable2 => 0x0E,
            Self::Shot => 0x10,
            Self::ShotMcNo1 => 0x12,
            Self::ShotIcd => 0x19,
            Self::ShotEv => 0x1A,
            Self::ShotMdr => 0x1C,
            Self::ShotCommon => 0x1D,
            Self::ShotMdrTable2 => 0x1E,
            Self::LargeDataSsh => 0x27,
            Self::LargeDataMdr => 0x2C,
            Self::LargeDataCommon => 0x2D,
            Self::Unknown(b) => b,
        }
    }

    /// Whether the peer expects an `Ack` frame upon receiving this packet type.
    pub fn requires_ack(self) -> bool {
        !matches!(
            self,
            Self::Ack
                | Self::Shot
                | Self::ShotMcNo1
                | Self::ShotIcd
                | Self::ShotEv
                | Self::ShotMdr
                | Self::ShotCommon
                | Self::ShotMdrTable2
        )
    }
}

/// A decoded wire frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireFrame {
    pub kind: PacketKind,
    pub seq: u8,
    pub payload: Vec<u8>,
}

/// Computes the 8-bit additive checksum modulo 256.
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// Escapes special delimiter bytes inside an unframed packet body.
fn escape_body(raw: &[u8], out: &mut Vec<u8>) {
    for &b in raw {
        match b {
            END_MARKER | ESCAPE_BYTE | START_MARKER => {
                out.push(ESCAPE_BYTE);
                out.push(b & !0x10);
            }
            _ => out.push(b),
        }
    }
}

/// Unescapes an inner frame body (between start and end markers).
fn unescape_body(escaped: &[u8]) -> Result<Vec<u8>, WireError> {
    let mut out = Vec::with_capacity(escaped.len());
    let mut i = 0;
    while i < escaped.len() {
        let b = escaped[i];
        if b == ESCAPE_BYTE {
            i += 1;
            if i >= escaped.len() {
                return Err(WireError::DanglingEscape);
            }
            out.push(escaped[i] | 0x10);
        } else {
            out.push(b);
        }
        i += 1;
    }
    Ok(out)
}

/// Encodes a complete framed packet ready to be written to an RFCOMM socket.
pub fn encode_frame(kind: PacketKind, seq: u8, payload: &[u8]) -> Vec<u8> {
    let len = u32::try_from(payload.len()).expect("payload length fits u32");
    let mut body = Vec::with_capacity(7 + payload.len());
    body.push(kind.as_byte());
    body.push(seq);
    body.extend_from_slice(&len.to_be_bytes());
    body.extend_from_slice(payload);
    let csum = checksum(&body);
    body.push(csum);

    let mut framed = Vec::with_capacity(body.len() + 8);
    framed.push(START_MARKER);
    escape_body(&body, &mut framed);
    framed.push(END_MARKER);
    framed
}

/// Encodes an alternating-bit `Ack` frame for a received packet whose sequence number was `rx_seq`.
pub fn encode_ack(rx_seq: u8) -> [u8; 9] {
    let ack_seq = 1u8.wrapping_sub(rx_seq & 1);
    let sum = PacketKind::Ack.as_byte().wrapping_add(ack_seq);
    [
        START_MARKER,
        PacketKind::Ack.as_byte(),
        ack_seq,
        0,
        0,
        0,
        0,
        sum,
        END_MARKER,
    ]
}

/// Incremental stream decoder for Tandem wire frames.
#[derive(Debug, Default)]
pub struct FrameDecoder {
    in_frame: bool,
    buf: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds raw bytes from the Bluetooth stream and yields decoded frames (or per-frame errors).
    pub fn feed(&mut self, chunk: &[u8]) -> Vec<Result<WireFrame, WireError>> {
        let mut results = Vec::new();
        for &b in chunk {
            if !self.in_frame {
                if b == START_MARKER {
                    self.in_frame = true;
                    self.buf.clear();
                }
                continue;
            }

            if b == END_MARKER {
                self.in_frame = false;
                results.push(Self::decode_body(&self.buf));
                self.buf.clear();
            } else if b == START_MARKER {
                // Resynchronize if a previous frame was truncated without END_MARKER.
                self.buf.clear();
            } else {
                self.buf.push(b);
            }
        }
        results
    }

    fn decode_body(escaped: &[u8]) -> Result<WireFrame, WireError> {
        let raw = unescape_body(escaped)?;
        if raw.len() < 7 {
            return Err(WireError::FrameTooShort(raw.len()));
        }
        let body_len = raw.len() - 1;
        let expected_sum = checksum(&raw[..body_len]);
        let actual_sum = raw[body_len];
        if expected_sum != actual_sum {
            return Err(WireError::ChecksumMismatch {
                expected: expected_sum,
                actual: actual_sum,
            });
        }

        let kind = PacketKind::from_byte(raw[0]);
        let seq = raw[1];
        let declared_len = u32::from_be_bytes([raw[2], raw[3], raw[4], raw[5]]) as usize;
        let actual_payload_len = raw.len() - 7;
        if declared_len != actual_payload_len {
            return Err(WireError::LengthMismatch {
                declared: declared_len,
                actual: actual_payload_len,
            });
        }

        Ok(WireFrame {
            kind,
            seq,
            payload: raw[6..6 + declared_len].to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ack_encoding_matches_alternating_bit() {
        assert_eq!(
            encode_ack(0),
            [0x3E, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x02, 0x3C]
        );
        assert_eq!(
            encode_ack(1),
            [0x3E, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x3C]
        );
    }

    #[test]
    fn roundtrip_with_special_marker_bytes_and_chunking() {
        let payload = vec![0x3C, 0x3D, 0x3E, 0x00, 0xFF, 0x3D, 0x3E];
        let encoded = encode_frame(PacketKind::DataMdr, 1, &payload);

        // Must not contain raw markers inside the body.
        assert!(!encoded[1..encoded.len() - 1].contains(&START_MARKER));
        assert!(!encoded[1..encoded.len() - 1].contains(&END_MARKER));

        let mut dec = FrameDecoder::new();
        let mut decoded = Vec::new();
        for ch in encoded.chunks(3) {
            decoded.extend(dec.feed(ch));
        }

        assert_eq!(decoded.len(), 1);
        let frame = decoded.pop().unwrap().unwrap();
        assert_eq!(frame.kind, PacketKind::DataMdr);
        assert_eq!(frame.seq, 1);
        assert_eq!(frame.payload, payload);
    }

    #[test]
    fn payload_length_61_escapes_cleanly() {
        let payload = vec![0xAA; 61]; // 0x3D in header length field!
        let encoded = encode_frame(PacketKind::DataMdrTable2, 0, &payload);
        let mut dec = FrameDecoder::new();
        let mut out = dec.feed(&encoded);
        assert_eq!(out.len(), 1);
        let frame = out.pop().unwrap().unwrap();
        assert_eq!(frame.payload, payload);
    }

    #[test]
    fn bad_checksum_reports_error_and_recovers() {
        let mut bad = encode_frame(PacketKind::DataMdr, 0, &[0x00, 0x00]);
        let idx = bad.len() - 2;
        bad[idx] ^= 0x01;
        let good = encode_frame(PacketKind::DataMdr, 1, &[0x04, 0x01]);

        let mut stream = vec![0x99, 0x88]; // leading garbage
        stream.extend_from_slice(&bad);
        stream.extend_from_slice(&good);

        let mut dec = FrameDecoder::new();
        let out = dec.feed(&stream);
        assert_eq!(out.len(), 2);
        assert!(matches!(out[0], Err(WireError::ChecksumMismatch { .. })));
        assert_eq!(
            out[1].as_ref().unwrap(),
            &WireFrame {
                kind: PacketKind::DataMdr,
                seq: 1,
                payload: vec![0x04, 0x01]
            }
        );
    }
}
