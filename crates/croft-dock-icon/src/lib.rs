// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The macOS Dock icon of the running app. AppKit's call is `unsafe`, and this crate's `macos`
//! module is where it is allowed (Wiki's ruling). The crate is empty on other systems, where
//! Tauri sets each window's icon itself.

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{Error, set};
