// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `sprout` command for sprout authors: `new`, `dev`, `validate`, `pack`, `keygen`, `sign`.
//! `dev --browser` is built (L0-5); the others arrive with L0-6 and L8-1.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use sprout_cli::dev::{self, DevOptions};

#[derive(Parser)]
#[command(name = "sprout", version, about = "Tools for writing Croft sprouts")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run a sprout against the fake host in a browser, with its sidecar.
    Dev(DevArgs),
    /// Check a sprout's sprout.toml and the files it names.
    Validate(ValidateArgs),
}

#[derive(Args)]
struct ValidateArgs {
    /// The sprout's folder (the one with sprout.toml); the current folder by default.
    #[arg(default_value = ".")]
    path: PathBuf,
}

#[derive(Args)]
struct DevArgs {
    /// The sprout's folder (the one with sprout.toml).
    path: PathBuf,
    /// Serve the views and the fake host in a browser tab (the only mode before L1).
    #[arg(long)]
    browser: bool,
    /// Port to listen on; a free one by default.
    #[arg(long, default_value_t = 0)]
    port: u16,
    /// Don't open the page; just print its address.
    #[arg(long)]
    no_open: bool,
    /// Which view to open, by id; the first by default.
    #[arg(long)]
    view: Option<String>,
    /// Hand this resource URI (for example `croft://local/demo/a.png`) to the sprout's first opener
    /// once the view is up, as the file tree or Open With would.
    #[arg(long)]
    open: Option<String>,
    /// A checkout of the croft repository with built packages (default: the one this binary was built from).
    #[arg(long)]
    assets: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        None => {
            println!(
                "sprout {} (plugin API {}): run `sprout dev --browser <folder>`",
                env!("CARGO_PKG_VERSION"),
                croft_protocol::API_VERSION
            );
            ExitCode::SUCCESS
        }
        Some(Command::Validate(args)) => validate(&args.path),
        Some(Command::Dev(args)) => {
            if !args.browser {
                eprintln!(
                    "error: only `sprout dev --browser` exists until the host runs sprouts (L1); add --browser"
                );
                return ExitCode::from(2);
            }
            let assets_root = args
                .assets
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
            let options = DevOptions {
                sprout_dir: args.path,
                assets_root,
                port: args.port,
                view: args.view,
                open: args.open,
            };
            match dev::run(options, !args.no_open).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

/// Prints what `sprout validate` found; exits 1 if there are errors (warnings don't fail it).
fn validate(path: &std::path::Path) -> ExitCode {
    let validated = sprout_cli::validate::validate_dir(path);
    for diagnostic in &validated.report.diagnostics {
        eprintln!("{diagnostic}");
    }
    let (errors, warnings) = (
        validated.report.errors().count(),
        validated.report.warnings().count(),
    );
    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    if errors == 0 {
        println!(
            "ok: {} is a valid sprout ({})",
            validated.name.as_deref().unwrap_or("the manifest"),
            plural(warnings, "warning")
        );
        ExitCode::SUCCESS
    } else {
        println!(
            "invalid: {}, {}",
            plural(errors, "error"),
            plural(warnings, "warning")
        );
        ExitCode::FAILURE
    }
}
