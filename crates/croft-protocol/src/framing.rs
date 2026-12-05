// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `Content-Length` framing for sidecars over stdio, as in LSP.
//!
//! Spec: Plugin API › Transport; FR-26. A frame is ASCII header lines ending in `\r\n`,
//! an empty line, then exactly `Content-Length` bytes of UTF-8 JSON:
//!
//! ```text
//! Content-Length: 52\r\n
//! \r\n
//! {"jsonrpc":"2.0","id":1,"method":"initialize", ...}
//! ```
//!
//! `Content-Length` is required; other headers (such as LSP's `Content-Type`) are accepted
//! and ignored. The decoder is sans-IO: feed it whatever bytes arrived, in any split, and
//! take whole frames out. A framing error leaves the stream out of step, so the caller
//! closes the connection (for a sidecar: stops it and shows the recovery panel).

use bytes::{Buf, BufMut, Bytes, BytesMut};

/// Largest frame body accepted or written by default: 16 MiB. Bulk data goes through
/// `streams` instead (ruling in `plans/progress.md`).
pub const DEFAULT_MAX_FRAME_LEN: usize = 16 * 1024 * 1024;

/// Largest header block accepted, so a peer that never sends `\r\n\r\n` can't grow the
/// buffer without limit.
pub const MAX_HEADER_LEN: usize = 8 * 1024;

const HEADER_END: &[u8] = b"\r\n\r\n";

/// A framing failure. Every variant is fatal for the connection.
#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("the frame has no Content-Length header")]
    MissingContentLength,
    #[error("Content-Length isn't a length: {0:?}")]
    InvalidContentLength(String),
    #[error("the frame has two Content-Length headers")]
    DuplicateContentLength,
    #[error("malformed header line: {0:?}")]
    MalformedHeader(String),
    #[error("the header block is over {max} bytes")]
    HeaderTooLarge { max: usize },
    #[error("a frame of {len} bytes is over the limit of {max} bytes")]
    FrameTooLarge { len: usize, max: usize },
    #[error("I/O error on the transport: {0}")]
    Io(#[from] std::io::Error),
}

impl FrameError {
    /// The stable error code (`module-layer-function-type`), for logs and the recovery panel.
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingContentLength => "croft-protocol-framing-missingContentLength",
            Self::InvalidContentLength(_) => "croft-protocol-framing-invalidContentLength",
            Self::DuplicateContentLength => "croft-protocol-framing-duplicateContentLength",
            Self::MalformedHeader(_) => "croft-protocol-framing-malformedHeader",
            Self::HeaderTooLarge { .. } => "croft-protocol-framing-headerTooLarge",
            Self::FrameTooLarge { .. } => "croft-protocol-framing-frameTooLarge",
            Self::Io(_) => "croft-protocol-framing-io",
        }
    }
}

/// Splits a byte stream into frame bodies.
#[derive(Debug, Clone)]
pub struct FrameDecoder {
    max_frame_len: usize,
    /// The body length once the header of the current frame has been read.
    body_len: Option<usize>,
}

impl Default for FrameDecoder {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_FRAME_LEN)
    }
}

impl FrameDecoder {
    /// A decoder that refuses bodies over `max_frame_len` bytes.
    pub fn new(max_frame_len: usize) -> Self {
        Self {
            max_frame_len,
            body_len: None,
        }
    }

    pub fn max_frame_len(&self) -> usize {
        self.max_frame_len
    }

    /// Takes the next whole frame body out of `buf`, or `None` until more bytes arrive.
    /// Bytes of later frames stay in `buf`; call again until it returns `None`.
    pub fn decode(&mut self, buf: &mut BytesMut) -> Result<Option<Bytes>, FrameError> {
        let body_len = match self.body_len {
            Some(len) => len,
            None => {
                let Some(end) = find(buf, HEADER_END) else {
                    if buf.len() > MAX_HEADER_LEN {
                        return Err(FrameError::HeaderTooLarge {
                            max: MAX_HEADER_LEN,
                        });
                    }
                    return Ok(None);
                };
                if end > MAX_HEADER_LEN {
                    return Err(FrameError::HeaderTooLarge {
                        max: MAX_HEADER_LEN,
                    });
                }
                let len = parse_header(&buf[..end])?;
                // Refuse before buffering the body, so an oversized frame costs nothing.
                if len > self.max_frame_len {
                    return Err(FrameError::FrameTooLarge {
                        len,
                        max: self.max_frame_len,
                    });
                }
                buf.advance(end + HEADER_END.len());
                self.body_len = Some(len);
                len
            }
        };
        if buf.len() < body_len {
            buf.reserve(body_len - buf.len());
            return Ok(None);
        }
        self.body_len = None;
        Ok(Some(buf.split_to(body_len).freeze()))
    }
}

/// Writes frames, refusing bodies the peer's decoder would refuse.
#[derive(Debug, Clone)]
pub struct FrameEncoder {
    max_frame_len: usize,
}

impl Default for FrameEncoder {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_FRAME_LEN)
    }
}

impl FrameEncoder {
    pub fn new(max_frame_len: usize) -> Self {
        Self { max_frame_len }
    }

    /// Appends one frame holding `body` to `buf`.
    pub fn encode(&self, body: &[u8], buf: &mut BytesMut) -> Result<(), FrameError> {
        if body.len() > self.max_frame_len {
            return Err(FrameError::FrameTooLarge {
                len: body.len(),
                max: self.max_frame_len,
            });
        }
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        buf.reserve(header.len() + body.len());
        buf.put_slice(header.as_bytes());
        buf.put_slice(body);
        Ok(())
    }

    /// One frame as bytes.
    pub fn frame(&self, body: &[u8]) -> Result<Vec<u8>, FrameError> {
        let mut buf = BytesMut::new();
        self.encode(body, &mut buf)?;
        Ok(buf.to_vec())
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

fn parse_header(block: &[u8]) -> Result<usize, FrameError> {
    let block = std::str::from_utf8(block)
        .ok()
        .filter(|text| text.is_ascii())
        .ok_or_else(|| FrameError::MalformedHeader(String::from_utf8_lossy(block).into_owned()))?;
    let mut length = None;
    for line in block.split("\r\n") {
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| FrameError::MalformedHeader(line.to_owned()))?;
        // Header names are HTTP tokens (RFC 9110 §5.6.2), so a JSON body sent without a
        // header ends here instead of being read as a header named `{"jsonrpc"`.
        if name.is_empty() || !name.bytes().all(is_token_byte) {
            return Err(FrameError::MalformedHeader(line.to_owned()));
        }
        if !name.eq_ignore_ascii_case("Content-Length") {
            // Content-Type and anything else: accepted and ignored.
            continue;
        }
        let value = value.trim();
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(FrameError::InvalidContentLength(value.to_owned()));
        }
        let len = value
            .parse::<usize>()
            .map_err(|_| FrameError::InvalidContentLength(value.to_owned()))?;
        if length.replace(len).is_some() {
            return Err(FrameError::DuplicateContentLength);
        }
    }
    length.ok_or(FrameError::MissingContentLength)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(body: &str) -> Vec<u8> {
        FrameEncoder::default()
            .frame(body.as_bytes())
            .expect("fits")
    }

    fn decode_all(decoder: &mut FrameDecoder, buf: &mut BytesMut) -> Vec<Bytes> {
        let mut frames = Vec::new();
        while let Some(frame) = decoder.decode(buf).expect("valid") {
            frames.push(frame);
        }
        frames
    }

    #[test]
    fn fr26_a_frame_round_trips() {
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
        let bytes = frame(body);
        assert!(bytes.starts_with(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes()));
        let mut buf = BytesMut::from(&bytes[..]);
        let frames = decode_all(&mut FrameDecoder::default(), &mut buf);
        assert_eq!(frames, vec![Bytes::from(body)]);
        assert!(buf.is_empty());
    }

    #[test]
    fn fr26_a_frame_split_byte_by_byte_decodes_once_whole() {
        let body = r#"{"jsonrpc":"2.0","method":"initialized","params":{"é":"ü"}}"#;
        let bytes = frame(body);
        let mut decoder = FrameDecoder::default();
        let mut buf = BytesMut::new();
        let mut frames = Vec::new();
        for (i, byte) in bytes.iter().enumerate() {
            buf.put_u8(*byte);
            if let Some(frame) = decoder.decode(&mut buf).expect("valid") {
                assert_eq!(i, bytes.len() - 1, "only the last byte completes it");
                frames.push(frame);
            }
        }
        assert_eq!(frames, vec![Bytes::from(body)]);
    }

    #[test]
    fn fr26_frames_split_at_every_point_decode_the_same() {
        let bodies = [r#"{"a":1}"#, r#"{"b":[1,2,3]}"#, "{}"];
        let stream: Vec<u8> = bodies.iter().flat_map(|body| frame(body)).collect();
        for cut in 0..=stream.len() {
            let mut decoder = FrameDecoder::default();
            let mut buf = BytesMut::from(&stream[..cut]);
            let mut frames = decode_all(&mut decoder, &mut buf);
            buf.extend_from_slice(&stream[cut..]);
            frames.extend(decode_all(&mut decoder, &mut buf));
            let expected: Vec<Bytes> = bodies.iter().map(|body| Bytes::from(*body)).collect();
            assert_eq!(frames, expected, "cut at {cut}");
        }
    }

    #[test]
    fn fr26_several_frames_in_one_read_all_decode() {
        let mut buf = BytesMut::new();
        for i in 0..5 {
            buf.extend_from_slice(&frame(&format!(r#"{{"n":{i}}}"#)));
        }
        let frames = decode_all(&mut FrameDecoder::default(), &mut buf);
        assert_eq!(frames.len(), 5);
        assert_eq!(frames[4], Bytes::from(r#"{"n":4}"#));
    }

    #[test]
    fn fr26_other_headers_are_accepted_and_ignored() {
        let body = "{}";
        let raw = format!(
            "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\ncontent-length:  {}\r\nX-Trace: 1\r\n\r\n{body}",
            body.len()
        );
        let mut buf = BytesMut::from(raw.as_bytes());
        let frames = decode_all(&mut FrameDecoder::default(), &mut buf);
        assert_eq!(frames, vec![Bytes::from(body)]);
    }

    #[test]
    fn fr26_an_empty_body_is_a_frame() {
        let mut buf = BytesMut::from(&b"Content-Length: 0\r\n\r\n"[..]);
        let frames = decode_all(&mut FrameDecoder::default(), &mut buf);
        assert_eq!(frames, vec![Bytes::new()]);
    }

    #[test]
    fn fr26_an_oversized_frame_is_refused_before_its_body_arrives() {
        let mut decoder = FrameDecoder::new(10);
        let mut buf = BytesMut::from(&b"Content-Length: 11\r\n\r\n"[..]);
        let error = decoder.decode(&mut buf).expect_err("too large");
        assert!(matches!(
            error,
            FrameError::FrameTooLarge { len: 11, max: 10 }
        ));
        assert_eq!(error.code(), "croft-protocol-framing-frameTooLarge");

        let mut buf = BytesMut::from(&b"Content-Length: 10\r\n\r\n0123456789"[..]);
        assert_eq!(
            decoder.decode(&mut buf).expect("at the limit"),
            Some(Bytes::from("0123456789"))
        );
    }

    #[test]
    fn fr26_the_default_limit_is_16_mib() {
        assert_eq!(DEFAULT_MAX_FRAME_LEN, 16 * 1024 * 1024);
        let raw = format!("Content-Length: {}\r\n\r\n", DEFAULT_MAX_FRAME_LEN + 1);
        let mut buf = BytesMut::from(raw.as_bytes());
        assert!(matches!(
            FrameDecoder::default().decode(&mut buf),
            Err(FrameError::FrameTooLarge { .. })
        ));
    }

    #[test]
    fn fr26_the_encoder_refuses_what_the_peer_would_refuse() {
        let error = FrameEncoder::new(3).frame(b"1234").expect_err("too large");
        assert!(matches!(
            error,
            FrameError::FrameTooLarge { len: 4, max: 3 }
        ));
    }

    #[test]
    fn fr26_a_header_without_an_end_is_bounded() {
        let mut buf = BytesMut::from(vec![b'a'; MAX_HEADER_LEN + 1].as_slice());
        let error = FrameDecoder::default()
            .decode(&mut buf)
            .expect_err("never ends");
        assert!(matches!(error, FrameError::HeaderTooLarge { .. }));

        let mut buf = BytesMut::from(vec![b'a'; MAX_HEADER_LEN].as_slice());
        assert!(
            FrameDecoder::default()
                .decode(&mut buf)
                .expect("waits")
                .is_none()
        );
    }

    #[test]
    fn fr26_malformed_headers_are_refused_with_codes() {
        let cases: &[(&[u8], &str)] = &[
            (
                b"Content-Type: x\r\n\r\n{}",
                "croft-protocol-framing-missingContentLength",
            ),
            (
                b"Content-Length: -1\r\n\r\n",
                "croft-protocol-framing-invalidContentLength",
            ),
            (
                b"Content-Length: 1e3\r\n\r\n",
                "croft-protocol-framing-invalidContentLength",
            ),
            (
                b"Content-Length:\r\n\r\n",
                "croft-protocol-framing-invalidContentLength",
            ),
            (
                b"Content-Length: 99999999999999999999999\r\n\r\n",
                "croft-protocol-framing-invalidContentLength",
            ),
            (
                b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
                "croft-protocol-framing-duplicateContentLength",
            ),
            (
                b"Content-Length 2\r\n\r\n{}",
                "croft-protocol-framing-malformedHeader",
            ),
            (b": 2\r\n\r\n{}", "croft-protocol-framing-malformedHeader"),
            (
                b"Content-L\xc3\xa9ngth: 2\r\n\r\n{}",
                "croft-protocol-framing-malformedHeader",
            ),
            (
                b"{\"jsonrpc\":\"2.0\"}\r\n\r\n",
                "croft-protocol-framing-malformedHeader",
            ),
        ];
        for (raw, code) in cases {
            let mut buf = BytesMut::from(*raw);
            let error = FrameDecoder::default()
                .decode(&mut buf)
                .expect_err(&String::from_utf8_lossy(raw));
            assert_eq!(error.code(), *code, "{}", String::from_utf8_lossy(raw));
        }
    }
}
