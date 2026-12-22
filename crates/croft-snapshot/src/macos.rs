// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `WKWebView.takeSnapshot` as a PNG. The only `unsafe` in Croft (Wiki's ruling, srctool/croft#221,
//! H4b): each block says what it relies on.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::sync::Mutex;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
use objc2_foundation::{NSData, NSDictionary, NSError};
use objc2_web_kit::WKWebView;
use tauri::{Runtime, WebviewWindow};

use crate::Error;

type Done = Box<dyn FnOnce(Result<Vec<u8>, Error>) + Send>;

pub fn png<R: Runtime>(
    window: &WebviewWindow<R>,
    done: impl FnOnce(Result<Vec<u8>, Error>) + Send + 'static,
) {
    let done: Done = Box::new(done);
    // `with_webview` runs the closure on the main thread, where WebKit has to be called, and
    // hands over the window's own `WKWebView`.
    let slot = std::sync::Arc::new(Mutex::new(Some(done)));
    let again = std::sync::Arc::clone(&slot);
    let started = window.with_webview(move |webview| {
        let pointer: *mut c_void = webview.inner();
        let Some(done) = take(&again) else { return };
        // SAFETY: Tauri's `PlatformWebview::inner` is the `WKWebView` of this window on macOS,
        // alive for the duration of this closure; `retain` takes our own reference to it, which
        // keeps it alive until the snapshot's block has run.
        let Some(view) = (unsafe { Retained::<WKWebView>::retain(pointer.cast()) }) else {
            done(Err(Error("The window has no web view.".to_owned())));
            return;
        };
        snapshot(&view, done);
    });
    if let Err(e) = started
        && let Some(done) = take(&slot)
    {
        done(Err(Error(format!("The window can't be reached: {e}"))));
    }
}

fn take(slot: &Mutex<Option<Done>>) -> Option<Done> {
    slot.lock().ok().and_then(|mut slot| slot.take())
}

fn snapshot(view: &Retained<WKWebView>, done: Done) {
    let waiting = Mutex::new(Some(done));
    let block = RcBlock::new(move |image: *mut NSImage, error: *mut NSError| {
        let Some(done) = take(&waiting) else { return };
        // SAFETY: WebKit passes either an image or an error, each valid for this call.
        let result = match unsafe { image.as_ref() } {
            Some(image) => encode(image),
            None => Err(Error(match unsafe { error.as_ref() } {
                Some(error) => error.localizedDescription().to_string(),
                None => "WebKit gave no picture.".to_owned(),
            })),
        };
        done(result);
    });
    // SAFETY: called on the main thread (see `png`), with a block that outlives the call by
    // being copied by WebKit; the nil configuration means the whole page at its own size.
    unsafe { view.takeSnapshotWithConfiguration_completionHandler(None, &block) };
}

/// A PNG of an `NSImage`: through its TIFF, which AppKit turns into a bitmap and then encodes.
fn encode(image: &NSImage) -> Result<Vec<u8>, Error> {
    let fail = |what: &str| Error(format!("The picture couldn't be encoded ({what})."));
    let tiff: Retained<NSData> = image.TIFFRepresentation().ok_or_else(|| fail("tiff"))?;
    let bitmap = NSBitmapImageRep::imageRepWithData(&tiff).ok_or_else(|| fail("bitmap"))?;
    let properties = NSDictionary::new();
    // SAFETY: `properties` is an empty dictionary of the type AppKit expects.
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties)
    }
    .ok_or_else(|| fail("png"))?;
    Ok(png.to_vec())
}
