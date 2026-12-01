//! `FrameCodec`: the NDJSON framing adapter. Reads are bounded by `framing.rs`; writes are one
//! line, flushed, so a stray byte never reaches the protocol stream.

use std::io::{self, BufRead, Write};

use serde_json::Value;

use super::framing::{Line, read_line};

/// Pattern: Value Object (decoded frame): one decoded input frame.
///
/// # Examples
///
/// ```
/// use mda::serve::codec::Frame;
/// assert_eq!(Frame::Text(b"{}".to_vec()), Frame::Text(b"{}".to_vec()));
/// assert_ne!(Frame::Eof, Frame::Empty);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum Frame {
    /// End of input.
    Eof,
    /// A blank line: ignored, no reply.
    Empty,
    /// The line exceeded `MAX_LINE_BYTES` and was discarded.
    TooLong,
    /// One line of bytes, newline stripped.
    Text(Vec<u8>),
}

/// Pattern: Adapter (NDJSON lines to frames and back; wraps the bounded line reader).
///
/// # Examples
///
/// ```
/// use mda::serve::codec::{Frame, FrameCodec};
/// let mut input = &b"{}\n\n"[..];
/// assert_eq!(FrameCodec.read(&mut input).unwrap(), Frame::Text(b"{}".to_vec()));
/// assert_eq!(FrameCodec.read(&mut input).unwrap(), Frame::Empty);
/// assert_eq!(FrameCodec.read(&mut input).unwrap(), Frame::Eof);
/// let mut out = Vec::new();
/// FrameCodec.write(&mut out, &serde_json::json!({"a": 1})).unwrap();
/// assert_eq!(out, b"{\"a\":1}\n");
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameCodec;

impl FrameCodec {
    /// Read the next frame; the size cap is enforced while reading.
    pub fn read(&self, input: &mut impl BufRead) -> io::Result<Frame> {
        Ok(match read_line(input)? {
            Line::Eof => Frame::Eof,
            Line::TooLong => Frame::TooLong,
            Line::Text(t) if t.is_empty() => Frame::Empty,
            Line::Text(t) => Frame::Text(t),
        })
    }

    /// Write `value` as one line and flush.
    pub fn write(&self, out: &mut impl Write, value: &Value) -> io::Result<()> {
        writeln!(out, "{value}")?;
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_long_and_crlf() {
        let big = vec![b'a'; super::super::MAX_LINE_BYTES + 1];
        let mut input = [big, b"\nx\r\n".to_vec()].concat();
        let mut r = &input[..];
        assert_eq!(FrameCodec.read(&mut r).unwrap(), Frame::TooLong);
        assert_eq!(FrameCodec.read(&mut r).unwrap(), Frame::Text(b"x".to_vec()));
        input.clear();
    }
}
