// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `cargo run -p croft-codegen` writes the bundle and the Rust types;
//! `cargo run -p croft-codegen -- --check` fails when they're stale.

use std::path::PathBuf;
use std::process::ExitCode;

use croft_codegen::{Paths, stale, write};

fn main() -> ExitCode {
    // The workspace root is two levels above this crate.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let paths = Paths::in_repo(&root);
    let check = std::env::args().any(|arg| arg == "--check");
    let result = if check {
        stale(&paths).map(|files| {
            for file in &files {
                eprintln!(
                    "stale: {} (run `cargo run -p croft-codegen`)",
                    file.display()
                );
            }
            files.is_empty()
        })
    } else {
        write(&paths).map(|files| {
            for file in &files {
                println!("wrote {}", file.display());
            }
            true
        })
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
