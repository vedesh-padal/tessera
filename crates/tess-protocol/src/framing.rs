//! LSP-style `Content-Length` framing for JSON-RPC 2.0 over a byte stream.
//!
//! One frame is `Content-Length: <bytes>\r\n\r\n<body>`, where the length is the
//! UTF-8 body size in bytes, not characters. The header is ASCII; the body is
//! UTF-8. A frame may be split across reads.

use std::io::{self, BufRead, Write};

/// The largest body the engine accepts, per `06 §8`.
pub const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;

/// Why a frame could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// The underlying stream failed.
    Io(io::Error),
    /// The stream ended in the middle of a frame.
    UnexpectedEof,
    /// A header line had no colon.
    MalformedHeader,
    /// No `Content-Length` header before the blank line.
    MissingLength,
    /// `Content-Length` was not a non-negative integer.
    InvalidLength,
    /// A body larger than [`MAX_FRAME_BYTES`].
    TooLarge(usize),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "io error: {error}"),
            Self::UnexpectedEof => f.write_str("unexpected end of stream inside a frame"),
            Self::MalformedHeader => f.write_str("malformed frame header"),
            Self::MissingLength => f.write_str("frame has no Content-Length header"),
            Self::InvalidLength => f.write_str("Content-Length is not a valid byte count"),
            Self::TooLarge(bytes) => write!(f, "frame body of {bytes} bytes exceeds the limit"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for FrameError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Reads one frame body. `Ok(None)` means the stream ended cleanly before a frame.
pub fn read_frame<R: BufRead>(reader: &mut R) -> Result<Option<Vec<u8>>, FrameError> {
    let mut length: Option<usize> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return if length.is_none() {
                Ok(None)
            } else {
                Err(FrameError::UnexpectedEof)
            };
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':').ok_or(FrameError::MalformedHeader)?;
        if name.eq_ignore_ascii_case("content-length") {
            length = Some(
                value
                    .trim()
                    .parse()
                    .map_err(|_| FrameError::InvalidLength)?,
            );
        }
    }

    let length = length.ok_or(FrameError::MissingLength)?;
    if length > MAX_FRAME_BYTES {
        return Err(FrameError::TooLarge(length));
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    Ok(Some(body))
}

/// Writes one frame and flushes it, so a reader on the other end never waits on a buffer.
pub fn write_frame<W: Write>(writer: &mut W, body: &[u8]) -> io::Result<()> {
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(body)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// Independent source: the byte length of this literal, header included.
    const MULTIBYTE_BODY: &str = "{\"text\":\"→ café \r\n done\"}";

    #[test]
    fn round_trips_a_body_with_crlf_and_a_multibyte_character() {
        let mut wire = Vec::new();
        write_frame(&mut wire, MULTIBYTE_BODY.as_bytes()).unwrap();

        let header_end = wire.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let header = std::str::from_utf8(&wire[..header_end]).unwrap();
        assert_eq!(
            header,
            format!("Content-Length: {}", MULTIBYTE_BODY.len()),
            "the header counts bytes, not characters"
        );
        assert!(MULTIBYTE_BODY.len() > MULTIBYTE_BODY.chars().count());

        let body = read_frame(&mut Cursor::new(wire)).unwrap().unwrap();
        assert_eq!(std::str::from_utf8(&body).unwrap(), MULTIBYTE_BODY);
    }

    #[test]
    fn reads_back_to_back_frames_in_order() {
        let mut wire = Vec::new();
        write_frame(&mut wire, b"{\"n\":1}").unwrap();
        write_frame(&mut wire, b"{\"n\":2}").unwrap();

        let mut reader = Cursor::new(wire);
        assert_eq!(read_frame(&mut reader).unwrap().unwrap(), b"{\"n\":1}");
        assert_eq!(read_frame(&mut reader).unwrap().unwrap(), b"{\"n\":2}");
        assert!(read_frame(&mut reader).unwrap().is_none());
    }

    #[test]
    fn rejects_a_message_without_a_length() {
        let error = read_frame(&mut Cursor::new(b"X-Test: 1\r\n\r\n{}")).unwrap_err();
        assert!(matches!(error, FrameError::MissingLength));
    }

    #[test]
    fn rejects_a_body_past_the_limit_before_allocating() {
        let header = format!("Content-Length: {}\r\n\r\n", MAX_FRAME_BYTES + 1);
        let error = read_frame(&mut Cursor::new(header.into_bytes())).unwrap_err();
        assert!(matches!(error, FrameError::TooLarge(_)));
    }
}
