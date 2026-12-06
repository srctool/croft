// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A `tokio_util::codec` for sidecar stdio: frames in, [`Message`]s out (feature `tokio`).
//!
//! A body that isn't a valid message is yielded as `Err(DecodeError)` inside the item, so
//! the stream keeps going and the receiver answers it (`-32700` or `-32600`). A framing
//! error ends the stream, because the bytes after it can't be trusted.

use bytes::BytesMut;
use tokio_util::codec::{Decoder, Encoder};

use crate::framing::{FrameDecoder, FrameEncoder, FrameError};
use crate::message::{DecodeError, Message, Transport};

/// Encodes and decodes [`Message`]s with `Content-Length` framing on [`Transport::Stdio`].
#[derive(Debug, Clone, Default)]
pub struct MessageCodec {
    decoder: FrameDecoder,
    encoder: FrameEncoder,
}

impl MessageCodec {
    /// A codec that refuses frames over `max_frame_len` bytes both ways.
    pub fn new(max_frame_len: usize) -> Self {
        Self {
            decoder: FrameDecoder::new(max_frame_len),
            encoder: FrameEncoder::new(max_frame_len),
        }
    }
}

impl Decoder for MessageCodec {
    type Item = Result<Message, DecodeError>;
    type Error = FrameError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        Ok(self
            .decoder
            .decode(src)?
            .map(|body| Message::decode(&body, Transport::Stdio)))
    }
}

impl Encoder<&Message> for MessageCodec {
    type Error = FrameError;

    fn encode(&mut self, item: &Message, dst: &mut BytesMut) -> Result<(), Self::Error> {
        self.encoder.encode(&item.to_vec(), dst)
    }
}

impl Encoder<Message> for MessageCodec {
    type Error = FrameError;

    fn encode(&mut self, item: Message, dst: &mut BytesMut) -> Result<(), Self::Error> {
        self.encode(&item, dst)
    }
}
