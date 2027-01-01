// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Croft's core: everything the host does without Tauri (permission broker, projects,
//! sprouts, sidecars, the plugin API), so it can run headless (`croft serve`, R1) and in tests.
//!
//! Spec: `docs/design/05 - Host Development/02 - Architecture.md`. Modules arrive in L1 and L2.

pub mod address;
pub mod api;
pub mod assets;
pub mod atomic;
pub mod broker;
pub mod commands;
pub mod companions;
pub mod devwatch;
pub mod dock;
pub mod field_file;
pub mod fields;
pub mod headless;
pub mod images;
pub mod installer;
pub mod keymap;
pub mod lifecycle;
pub mod login;
pub mod look;
pub mod manage;
pub mod mcp;
pub mod menu;
pub mod notifications;
pub mod package;
pub mod paths;
pub mod projects;
pub mod providers;
pub mod resources;
pub mod serve;
pub mod settings;
pub mod settings_buttons;
pub mod settings_items;
pub mod sidecar_items;
pub mod sidecars;
pub mod sprouts;
pub mod tools;
pub mod usage;
pub mod worktrees;

pub use croft_protocol::API_VERSION;
