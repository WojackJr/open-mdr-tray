//! Clean-room implementation of the Tandem/MDR binary wire framing,
//! alternating-bit acknowledgments, and table 1 / table 2 message codecs.

pub mod frame;
pub mod table1;
pub mod table2;
pub mod types;

pub use frame::{
    END_MARKER, ESCAPE_BYTE, FrameDecoder, PacketKind, START_MARKER, WireFrame, encode_ack,
    encode_frame,
};
pub use types::*;

/// RFCOMM Service UUIDs used by MDR/Tandem audio accessories (priority order).
pub const SERVICE_UUID_V2: &str = "956c7b26-d49a-4ba8-b03f-b17d393cb6e2";
pub const SERVICE_UUID_V1: &str = "96cc203e-5068-46ad-b32d-e316f5e069ba";

/// Errors returned while decoding wire frames or command payloads.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WireError {
    #[error("frame checksum mismatch: expected 0x{expected:02x}, got 0x{actual:02x}")]
    ChecksumMismatch { expected: u8, actual: u8 },

    #[error("dangling escape marker at end of frame")]
    DanglingEscape,

    #[error("frame too short ({0} bytes)")]
    FrameTooShort(usize),

    #[error("payload length mismatch: header declares {declared} bytes, frame has {actual}")]
    LengthMismatch { declared: usize, actual: usize },

    #[error("invalid UTF-8 string in payload")]
    InvalidUtf8,

    #[error("unexpected or malformed command payload (opcode 0x{0:02x})")]
    MalformedPayload(u8),
}
