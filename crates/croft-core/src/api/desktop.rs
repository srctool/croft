// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! What `fs` asks of the operating system outside the file tree: the trash and the file manager.
//! A trait so the core stays free of the desktop and the tests never touch the real trash.

use std::io;
use std::path::Path;
use std::process::Command;

pub trait Desktop: Send + Sync + 'static {
    /// Moves a file or folder to the OS trash.
    ///
    /// # Errors
    ///
    /// The OS's error.
    fn trash(&self, path: &Path) -> io::Result<()>;

    /// Shows a file in Finder or File Explorer (ADR-67).
    ///
    /// # Errors
    ///
    /// When the file manager can't be started.
    fn reveal(&self, path: &Path) -> io::Result<()>;

    /// Opens a file in the OS's default app (ADR-67); the broker has already asked.
    ///
    /// # Errors
    ///
    /// When the OS can't start it.
    fn open(&self, _path: &Path) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}

/// The real desktop.
pub struct OsDesktop;

impl Desktop for OsDesktop {
    fn trash(&self, path: &Path) -> io::Result<()> {
        trash::delete(path).map_err(io::Error::other)
    }

    fn reveal(&self, path: &Path) -> io::Result<()> {
        #[cfg(target_os = "macos")]
        let mut command = {
            let mut c = Command::new("open");
            c.arg("-R").arg(path);
            c
        };
        #[cfg(windows)]
        let mut command = {
            let mut c = Command::new("explorer");
            c.arg(format!("/select,{}", path.display()));
            c
        };
        #[cfg(not(any(target_os = "macos", windows)))]
        let mut command = {
            let mut c = Command::new("xdg-open");
            c.arg(path.parent().unwrap_or(path));
            c
        };
        command.spawn().map(|_| ())
    }

    fn open(&self, path: &Path) -> io::Result<()> {
        #[cfg(target_os = "macos")]
        let mut command = Command::new("open");
        #[cfg(windows)]
        // Not `cmd /C start`: cmd would read `&` and `^` in a file name as commands.
        let mut command = Command::new("explorer");
        #[cfg(not(any(target_os = "macos", windows)))]
        let mut command = Command::new("xdg-open");
        command.arg(path).spawn().map(|_| ())
    }
}
