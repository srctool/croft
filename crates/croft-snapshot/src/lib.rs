// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A PNG of the app's real window, for the automation bridge (headless Croft, H4b,
//! srctool/croft#221). WebKit has no DevTools protocol and Tauri has no screenshot call, so on
//! macOS this asks the window's own `WKWebView` (`takeSnapshot`). That call is `unsafe`, and
//! this crate's `macos` module is the only place in Croft where it is allowed (Wiki's ruling).
//! Other systems answer that they can't yet; the browser driver covers them.

use tauri::{Runtime, WebviewWindow};

#[cfg(target_os = "macos")]
mod macos;

/// Why no picture came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Takes a PNG of `window`'s page and hands it to `done`, from whichever thread finishes it.
/// `done` runs exactly once, also on failure.
pub fn png<R: Runtime>(
    window: &WebviewWindow<R>,
    done: impl FnOnce(Result<Vec<u8>, Error>) + Send + 'static,
) {
    #[cfg(target_os = "macos")]
    macos::png(window, done);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        done(Err(Error(
            "A screenshot of the real window is only built for macOS so far.".to_owned(),
        )));
    }
}
