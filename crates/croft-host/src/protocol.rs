// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `sprout` protocol (FR-25): how a sprout's views reach the webview.
//!
//! `sprout://<id>/<path>` on macOS and Linux, and `http://sprout.localhost/<id>/<path>` on
//! Windows, where WebView2 maps a custom scheme to that host (R-2) and wry turns the request back
//! into `sprout://localhost/<id>/<path>` before it gets here. This is only the Tauri wiring:
//! the rules (paths, the CSP, what is never served) are in `croft_core::serve`, and which folder a
//! sprout id means is `croft_core::sprouts`.

use croft_core::api::Api;
use croft_core::paths::Paths;
use croft_core::serve::{self, Served};
use croft_core::sprouts::Sprouts;
use tauri::http::{Request, Response, StatusCode};

/// Answers one request for a sprout's file.
///
/// Everything that goes wrong is the same 404 (or 403 for a request from another sprout's page),
/// so a probe learns nothing about what is installed.
pub fn respond(
    paths: &Paths,
    uri: &str,
    referer: Option<&str>,
    if_none_match: Option<&str>,
) -> Served {
    respond_with(paths, None, uri, referer, if_none_match, None)
}

/// [`respond`], and the stream URLs `fs.streamUrl` hands out (ADR-70) when `api` is there.
pub fn respond_with(
    paths: &Paths,
    api: Option<&Api>,
    uri: &str,
    referer: Option<&str>,
    if_none_match: Option<&str>,
    range: Option<&str>,
) -> Served {
    let Some(target) = serve::parse_url(uri) else {
        return Served::not_found();
    };
    if !serve::referer_allows(&target.id, referer) {
        return Served::forbidden();
    }
    if let Some(token) = serve::stream_token(&target.path) {
        // The token is for one sprout and one file; any other asker gets the plain 404.
        let file = api.and_then(|api| api.stream_file(&target.id, token));
        return file.map_or_else(Served::not_found, |file| {
            serve::stream(&target.id, &file, range)
        });
    }
    // The current version's folder, or the dev folder; a sprout that isn't installed is a 404.
    let Ok(sprout) = Sprouts::new(paths.clone()).get(&target.id) else {
        return Served::not_found();
    };
    serve::serve(&target.id, &sprout.dir, &target.path, if_none_match)
}

/// The Tauri handler: `register_uri_scheme_protocol("sprout", ...)`.
pub fn handle(paths: &Paths, api: Option<&Api>, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
    };
    let served = respond_with(
        paths,
        api,
        &request.uri().to_string(),
        header("referer"),
        header("if-none-match"),
        header("range"),
    );
    into_response(served)
}

fn into_response(served: Served) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(StatusCode::from_u16(served.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
    for (name, value) in &served.headers {
        builder = builder.header(*name, value.as_str());
    }
    builder
        .body(served.body)
        .unwrap_or_else(|_| Response::new(b"Internal error".to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// An installed (dev) sprout with one view, under a temporary Croft home.
    fn setup() -> (tempfile::TempDir, Paths) {
        let home = tempfile::tempdir().expect("home");
        let paths = Paths::under(home.path());
        let folder = home.path().join("my-sprout");
        fs::create_dir_all(folder.join("views")).expect("mkdir");
        fs::write(
            folder.join("sprout.toml"),
            "id = \"acme.notes\"\nname = \"Notes\"\nversion = \"0.1.0\"\napi = \"^0.4\"\nlicense = \"MIT\"\n",
        )
        .expect("manifest");
        fs::write(folder.join("views/index.html"), "<!doctype html>").expect("view");
        Sprouts::new(paths.clone())
            .add_dev(&folder)
            .expect("registered");
        (home, paths)
    }

    #[test]
    fn fr25_both_url_forms_reach_the_same_view() {
        let (_home, paths) = setup();
        for uri in [
            "sprout://acme.notes/views/index.html",
            "http://sprout.localhost/acme.notes/views/index.html",
            "sprout://localhost/acme.notes/views/index.html",
        ] {
            let response = respond(&paths, uri, None, None);
            assert_eq!(
                (response.status, response.body.as_slice()),
                (200, b"<!doctype html>".as_slice()),
                "{uri}"
            );
            assert!(
                response
                    .header("content-security-policy")
                    .is_some_and(|csp| csp.contains("connect-src 'none'"))
            );
        }
    }

    #[test]
    fn fr25_unknown_sprouts_paths_outside_and_other_urls_are_404() {
        let (_home, paths) = setup();
        for uri in [
            "sprout://acme.other/views/index.html",
            "sprout://acme.notes/../etc/passwd",
            "sprout://acme.notes/sprout.toml",
            "http://example.com/acme.notes/views/index.html",
        ] {
            assert_eq!(respond(&paths, uri, None, None).status, 404, "{uri}");
        }
    }

    #[test]
    fn nfr5_a_page_of_another_sprout_cannot_read_this_ones_files() {
        let (_home, paths) = setup();
        let uri = "http://sprout.localhost/acme.notes/views/index.html";
        assert_eq!(
            respond(
                &paths,
                uri,
                Some("http://sprout.localhost/acme.other/views/index.html"),
                None
            )
            .status,
            403
        );
        assert_eq!(
            respond(
                &paths,
                uri,
                Some("http://sprout.localhost/acme.notes/views/index.html"),
                None
            )
            .status,
            200
        );
        assert_eq!(respond(&paths, uri, None, None).status, 200);
        // Windows: the request comes rewritten, the Referer doesn't.
        let windows = "sprout://localhost/acme.notes/views/index.html";
        let from = |page| respond(&paths, windows, Some(page), None).status;
        assert_eq!(
            from("http://sprout.localhost/acme.other/views/index.html"),
            403
        );
        assert_eq!(
            from("http://sprout.localhost/acme.notes/views/index.html"),
            200
        );
    }

    #[test]
    fn fr25_the_tauri_response_carries_status_and_headers() {
        let (_home, paths) = setup();
        let request = Request::builder()
            .uri("sprout://acme.notes/views/index.html")
            .body(Vec::new())
            .expect("request");
        let response = handle(&paths, None, &request);
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get("x-content-type-options")
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );
        assert_eq!(response.body().as_slice(), b"<!doctype html>");
    }
}
