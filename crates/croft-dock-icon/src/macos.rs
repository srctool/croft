// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

#![allow(unsafe_code)]

use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::NSData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotOnMainThread,
    NotAnImage,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotOnMainThread => "the Dock icon can only be set on the main thread",
            Self::NotAnImage => "macOS couldn't read the icon image",
        })
    }
}

impl std::error::Error for Error {}

/// Shows `png` as the Dock icon until Croft quits. The bundle's own icon is not changed.
///
/// # Errors
///
/// Called off the main thread, or bytes that aren't an image.
pub fn set(png: &[u8]) -> Result<(), Error> {
    let main = MainThreadMarker::new().ok_or(Error::NotOnMainThread)?;
    let data = NSData::with_bytes(png);
    let image = NSImage::initWithData(NSImage::alloc(), &data).ok_or(Error::NotAnImage)?;
    // SAFETY: on the main thread, with a valid image; AppKit only rules out `None`.
    unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_the_main_thread_nothing_is_touched() {
        // A test runs on its own thread, never on the main one.
        assert_eq!(set(b"not an image"), Err(Error::NotOnMainThread));
    }
}
