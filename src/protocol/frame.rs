//! Cadrage TCP écrit à la main, annexe K.2.

use std::io::{self, Read, Write};

use serde::Serialize;

pub const CLIENT_PAYLOAD_MAX: usize = 98307;
pub const SERVER_PAYLOAD_MAX: usize = 4194304;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageType {
    Open = 0x11,
    Ready = 0x12,
    Submit = 0x13,
    Session = 0x14,
    Exec = 0x15,
    Sense = 0x16,
    Sensed = 0x17,
    Act = 0x18,
    Acted = 0x19,
    Rand = 0x1a,
    Drew = 0x1b,
    Result = 0x1c,
    Error = 0x1d,
}

impl TryFrom<u8> for MessageType {
    type Error = FrameError;

    fn try_from(value: u8) -> Result<Self, FrameError> {
        match value {
            0x11 => Ok(Self::Open),
            0x12 => Ok(Self::Ready),
            0x13 => Ok(Self::Submit),
            0x14 => Ok(Self::Session),
            0x15 => Ok(Self::Exec),
            0x16 => Ok(Self::Sense),
            0x17 => Ok(Self::Sensed),
            0x18 => Ok(Self::Act),
            0x19 => Ok(Self::Acted),
            0x1a => Ok(Self::Rand),
            0x1b => Ok(Self::Drew),
            0x1c => Ok(Self::Result),
            0x1d => Ok(Self::Error),
            _ => Err(FrameError::BadFrame),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: MessageType,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn json(kind: MessageType, payload: &impl Serialize) -> io::Result<Self> {
        Ok(Self {
            kind,
            payload: serde_json::to_vec(payload).map_err(io::Error::other)?,
        })
    }
}

#[derive(Debug)]
pub enum FrameError {
    Io(io::Error),
    Truncated,
    BadFrame,
}

fn read_exact(reader: &mut impl Read, bytes: &mut [u8]) -> Result<(), FrameError> {
    reader.read_exact(bytes).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            FrameError::Truncated
        } else {
            FrameError::Io(error)
        }
    })
}

/// None signifie EOF entre deux trames ; Truncated signifie EOF au milieu.
pub fn read_frame(reader: &mut impl Read, limit: usize) -> Result<Option<Frame>, FrameError> {
    let mut first = [0];
    loop {
        match reader.read(&mut first) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(FrameError::Io(error)),
        }
    }
    let kind = MessageType::try_from(first[0])?;
    let mut length = [0; 4];
    read_exact(reader, &mut length)?;
    let length = usize::try_from(u32::from_be_bytes(length)).map_err(|_| FrameError::BadFrame)?;
    if length > limit {
        return Err(FrameError::BadFrame);
    }
    let mut payload = vec![0; length];
    read_exact(reader, &mut payload)?;
    Ok(Some(Frame { kind, payload }))
}

pub fn write_frame(writer: &mut impl Write, frame: &Frame, limit: usize) -> io::Result<()> {
    if frame.payload.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "trame trop longue",
        ));
    }
    let length = u32::try_from(frame.payload.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "longueur hors u32"))?;
    writer.write_all(&[frame.kind as u8])?;
    writer.write_all(&length.to_be_bytes())?;
    writer.write_all(&frame.payload)?;
    writer.flush()
}
