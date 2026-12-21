// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! A build without the shell says so (srctool/croft#229). A plain `cargo build` or `cargo run`
//! makes a binary that loads the shell from the dev server (`build.devUrl`), not from the files
//! `pnpm tauri build` embeds. With no dev server running the window stays blank and nothing says
//! why, so a few seconds after start the host looks, and if nothing answers it writes the reason
//! into the window and to stderr.

use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use tauri::{AppHandle, Manager, Url};

/// How long the window gets to load before the host looks for the dev server.
const GRACE: Duration = Duration::from_secs(3);
/// How long one connection attempt may take; a local server answers at once.
const CONNECT: Duration = Duration::from_millis(500);

/// What the window shows and stderr says.
pub const MESSAGE: &str = "This Croft build has no shell: it loads the shell from the dev server, and none is running.\n\
Start it with `pnpm shell:dev`, or build the app with `pnpm tauri build --debug --no-bundle` (a plain `cargo build` does not embed the shell).";

/// The host and port a dev URL points at.
#[must_use]
pub fn address(url: &Url) -> Option<(String, u16)> {
    Some((url.host_str()?.to_owned(), url.port_or_known_default()?))
}

/// Whether nothing answers at `host:port` within `timeout`.
#[must_use]
pub fn nothing_answers(host: &str, port: u16, timeout: Duration) -> bool {
    let Ok(addresses) = (host, port).to_socket_addrs() else {
        return true;
    };
    !addresses
        .into_iter()
        .any(|address| TcpStream::connect_timeout(&address, timeout).is_ok())
}

/// The page body for [`MESSAGE`], as a script for the window.
fn script() -> String {
    let text = MESSAGE.replace('\\', "\\\\").replace('`', "\\`");
    format!(
        "document.body.style.cssText = 'font:16px system-ui;margin:3rem;white-space:pre-wrap;color:#c33';\
         document.body.textContent = `{text}`;"
    )
}

/// Looks for the dev server once the window has had a moment, when this build would use one.
pub fn watch(app: &AppHandle) {
    // `is_dev` is false for a build that embeds the shell: nothing to look for.
    if !tauri::is_dev() {
        return;
    }
    let Some((host, port)) = app.config().build.dev_url.as_ref().and_then(address) else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(GRACE);
        if !nothing_answers(&host, port, CONNECT) {
            return;
        }
        eprintln!("croft: {MESSAGE}");
        for window in app.webview_windows().values() {
            // The window may not have a page to write to; it is a hint, stderr has the reason.
            let _ = window.eval(script());
        }
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn l1_1_a_dev_url_names_its_host_and_port() {
        let url: Url = "http://localhost:5173".parse().unwrap();
        assert_eq!(address(&url), Some(("localhost".to_owned(), 5173)));
        let plain: Url = "http://example.test".parse().unwrap();
        assert_eq!(address(&plain), Some(("example.test".to_owned(), 80)));
    }

    #[test]
    fn l1_1_a_closed_port_is_nothing_answering_and_an_open_one_is_not() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(!nothing_answers(
            "127.0.0.1",
            port,
            Duration::from_millis(500)
        ));
        drop(listener);
        assert!(nothing_answers(
            "127.0.0.1",
            port,
            Duration::from_millis(500)
        ));
    }

    #[test]
    fn l1_1_the_message_names_both_ways_out_and_survives_the_script() {
        assert!(MESSAGE.contains("pnpm shell:dev"));
        assert!(MESSAGE.contains("pnpm tauri build --debug --no-bundle"));
        let script = script();
        // Only the two delimiters of the template literal are bare backticks; the message's own
        // are escaped.
        let ticks = MESSAGE.matches('`').count();
        assert_eq!(script.matches('`').count(), 2 + ticks);
        assert_eq!(script.matches("\\`").count(), ticks);
    }
}
