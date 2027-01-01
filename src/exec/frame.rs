use std::io::{Read, Write};

pub const OPEN: u8 = 0x11;
pub const READY: u8 = 0x12;
pub const SUBMIT: u8 = 0x13;
pub const SESSION: u8 = 0x14;
pub const EXEC: u8 = 0x15;
pub const SENSE: u8 = 0x16;
pub const SENSED: u8 = 0x17;
pub const ACT: u8 = 0x18;
pub const ACTED: u8 = 0x19;
pub const RAND: u8 = 0x1A;
pub const DREW: u8 = 0x1B;
pub const RESULT: u8 = 0x1C;
pub const ERROR: u8 = 0x1D;

pub const MAX_CLIENT_LEN: u32 = 98307;

pub struct Frame {
    pub kind: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum FrameError {
    Closed,
    BadFrame,
}

pub fn read_frame(reader: &mut dyn Read) -> Result<Frame, FrameError> {
    let mut header = [0; 5];
    if reader.read_exact(&mut header).is_err() {
        return Err(FrameError::Closed);
    }

    let kind = header[0];
    let len = u32::from_be_bytes([header[1], header[2], header[3], header[4]]);
    if !(OPEN..=ERROR).contains(&kind) {
        return Err(FrameError::BadFrame);
    }
    if len > MAX_CLIENT_LEN {
        return Err(FrameError::BadFrame);
    }

    let mut payload = vec![0; len as usize];
    if reader.read_exact(&mut payload).is_err() {
        return Err(FrameError::Closed);
    }
    Ok(Frame { kind, payload })
}

pub fn write_frame(writer: &mut dyn Write, kind: u8, payload: &[u8]) -> std::io::Result<()> {
    let len = payload.len() as u32;
    writer.write_all(&[kind])?;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(payload)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(kind: u8, len: u32) -> Vec<u8> {
        let mut bytes = vec![kind];
        bytes.extend_from_slice(&len.to_be_bytes());
        bytes
    }

    #[test]
    fn written_frame_is_read_back() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, OPEN, b"{\"proto\":1}").unwrap();
        let frame = read_frame(&mut bytes.as_slice()).unwrap();
        assert_eq!(frame.kind, OPEN);
        assert_eq!(frame.payload, b"{\"proto\":1}");
    }

    #[test]
    fn length_is_big_endian() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, RAND, b"{}").unwrap();
        assert_eq!(bytes, [RAND, 0, 0, 0, 2, b'{', b'}']);
    }

    #[test]
    fn unknown_type_is_a_bad_frame() {
        for kind in [0x10, 0x1E] {
            let bytes = header(kind, 0);
            assert_eq!(
                read_frame(&mut bytes.as_slice()).err(),
                Some(FrameError::BadFrame)
            );
        }
    }

    #[test]
    fn too_long_frame_is_refused_before_reading_the_payload() {
        let bytes = header(SUBMIT, MAX_CLIENT_LEN + 1);
        assert_eq!(
            read_frame(&mut bytes.as_slice()).err(),
            Some(FrameError::BadFrame)
        );
    }

    #[test]
    fn frame_at_the_maximum_length_is_accepted() {
        let mut bytes = header(SUBMIT, MAX_CLIENT_LEN);
        bytes.resize(bytes.len() + MAX_CLIENT_LEN as usize, 0);
        let frame = read_frame(&mut bytes.as_slice()).unwrap();
        assert_eq!(frame.payload.len(), MAX_CLIENT_LEN as usize);
    }

    #[test]
    fn cut_connection_is_closed() {
        let empty: Vec<u8> = Vec::new();
        let cut_header = vec![OPEN, 0, 0];
        let mut cut_payload = header(OPEN, 10);
        cut_payload.extend_from_slice(b"abc");
        for bytes in [empty, cut_header, cut_payload] {
            assert_eq!(
                read_frame(&mut bytes.as_slice()).err(),
                Some(FrameError::Closed)
            );
        }
    }
}
