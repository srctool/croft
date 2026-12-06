// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    croft_host::run();
}
