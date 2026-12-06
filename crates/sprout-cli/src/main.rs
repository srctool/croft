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
