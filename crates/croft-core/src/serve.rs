// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Serving a sprout's views (FR-25, NFR-5, ADR-18).
//!
//! A view is a web page loaded from `sprout://<id>/<path>` into a sandboxed frame. Windows' WebView2
//! can't give every custom scheme its own origin, so there the frame asks for
//! `http://sprout.localhost/<id>/<path>` (R-2), and wry hands that to the app as
//! `sprout://localhost/<id>/<path>`: [`parse_url`] reads all three forms.
//!
//! [`serve`] answers one request from one sprout's folder and nothing else:
//!
//! - a path can't leave the folder (`..`, links, dotfiles, backslashes, a NUL byte are a 404);
//! - what isn't a view's business is a 404: the manifest, the signature entries and `sidecar/`;
//! - every response carries a strict Content Security Policy (no network, no `eval`, no plugins,
//!   scripts and styles from the sprout's own folder only) and `nosniff`;
//! - `Access-Control-Allow-Origin: *`, because a sandboxed frame has an opaque origin and loads
//!   its module scripts with CORS.
//!
//! Which sprout and which version a request is for is the caller's business (the host looks it up
//! in [`sprouts`](crate::sprouts)); this module only knows folders.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The Content Security Policy every response is made from ([`policy`]). Views reach the outside
/// only through `postMessage` to the host (Security › Enforcement).
pub const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
img-src 'self' data: blob:; media-src 'self' blob:; font-src 'self'; connect-src 'none'; \
frame-src 'none'; object-src 'none'; worker-src 'none'; base-uri 'none'; form-action 'none'";

/// [`CSP`] for one sprout: its own origin is named beside `'self'`. A view is sandboxed, so its
/// origin is opaque, and WebKit then matches nothing on `sprout:` with `'self'` alone: no script
/// or stylesheet of the view would load. `id` has been checked by [`parse_url`].
#[must_use]
pub fn policy(id: &str) -> String {
    CSP.replace("'self'", &format!("'self' sprout://{id}"))
}

/// The host name WebView2 gives custom schemes on Windows.
pub const WINDOWS_HOST: &str = "sprout.localhost";

/// What a request URL names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The sprout id.
    pub id: String,
    /// The path inside the sprout, percent-decoded, without the leading slash.
    pub path: String,
}

/// Reads `sprout://<id>/<path>`, `sprout://localhost/<id>/<path>` (what the protocol handler
/// receives on Windows) and `http(s)://sprout.localhost/<id>/<path>` (what a `Referer` says
/// there); anything else is not a sprout request. Query and fragment are dropped. A sprout id
/// always has a dot, so `localhost` is never one.
pub fn parse_url(uri: &str) -> Option<Target> {
    let (scheme, rest) = uri.split_once("://")?;
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let (id, path) = match scheme {
        "sprout" => {
            let (host, tail) = rest.split_once('/').unwrap_or((rest, ""));
            if host.eq_ignore_ascii_case("localhost") {
                tail.split_once('/').unwrap_or((tail, ""))
            } else {
                (host, tail)
            }
        }
        "http" | "https" => {
            let (host, tail) = rest.split_once('/').unwrap_or((rest, ""));
            if !host.eq_ignore_ascii_case(WINDOWS_HOST) {
                return None;
            }
            tail.split_once('/').unwrap_or((tail, ""))
        }
        _ => return None,
    };
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return None;
    }
    Some(Target {
        id: id.to_owned(),
        path: percent_decode(path)?,
    })
}

/// Percent-decoding that refuses invalid escapes and anything that isn't UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Whether a request may be for `id`, judging by its `Referer`: on Windows every sprout shares
/// one origin, so a frame of sprout A must not read sprout B's files. A request with no `Referer`
/// (the first load of a frame) is allowed; one from the shell or from the same sprout is allowed;
/// one from another sprout's page is not.
pub fn referer_allows(id: &str, referer: Option<&str>) -> bool {
    match referer.and_then(parse_url) {
        Some(from) => from.id == id,
        None => true,
    }
}

/// One response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Served {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Served {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn with(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: vec![
                ("Content-Type", content_type.to_owned()),
                ("Content-Security-Policy", CSP.to_owned()),
                ("X-Content-Type-Options", "nosniff".to_owned()),
                ("Referrer-Policy", "no-referrer".to_owned()),
                ("Access-Control-Allow-Origin", "*".to_owned()),
                ("Cache-Control", "no-cache".to_owned()),
            ],
            body,
        }
    }

    /// A refusal. The same body for every reason, so a probe learns nothing about the folder.
    pub fn not_found() -> Self {
        Self::with(404, "text/plain; charset=utf-8", b"Not found".to_vec())
    }

    /// A request from another sprout's page.
    pub fn forbidden() -> Self {
        Self::with(403, "text/plain; charset=utf-8", b"Forbidden".to_vec())
    }
}

/// Where stream URLs live in a sprout's origin (`fs.streamUrl`, ADR-70).
pub const STREAM_PREFIX: &str = ".croft/stream/";

/// The most one ranged response carries; a player asks for the rest with the next Range.
const STREAM_CHUNK: u64 = 8 * 1024 * 1024;

/// The most a request with no `Range` header gets. The host answers with one buffer (a custom
/// scheme can't send a body in pieces), so a bigger file is refused with 413 and has to be asked
/// for with `Range`, which is what media elements do anyway (#187).
pub const STREAM_WHOLE_MAX: u64 = 64 * 1024 * 1024;

/// The token of a stream URL's path, if it is one.
#[must_use]
pub fn stream_token(path: &str) -> Option<&str> {
    path.strip_prefix(STREAM_PREFIX)
        .filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Answers a stream URL: `file` with 206 and `Content-Range` for what `range` asks (at most one
/// chunk; a player asks again for the rest), 416 for a range past the end. A request with no
/// `Range` header gets the whole file with 200: it can't know to ask again (a download, a
/// `fetch`), and cutting it short would be silent truncation; over [`STREAM_WHOLE_MAX`] it gets 413
/// instead. A refusal is the same 404 as anywhere else.
pub fn stream(id: &str, file: &Path, range: Option<&str>) -> Served {
    stream_with(id, file, range, STREAM_WHOLE_MAX)
}

/// [`stream`] with the whole-file limit given (a test lowers it).
pub fn stream_with(id: &str, file: &Path, range: Option<&str>, whole_max: u64) -> Served {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut open) = fs::File::open(file) else {
        return Served::not_found();
    };
    let Ok(size) = open.metadata().map(|m| m.len()) else {
        return Served::not_found();
    };
    let ranged = range.is_some();
    if !ranged && size > whole_max {
        let mut response = Served::with(413, "text/plain; charset=utf-8", b"Too large".to_vec());
        response.headers.push(("Accept-Ranges", "bytes".to_owned()));
        return response;
    }
    let wanted = match range.map(parse_range) {
        None => Some((0, size.saturating_sub(1))),
        Some(Some((first, last))) => resolve_range(first, last, size),
        Some(None) => None,
    };
    let Some((start, end)) = wanted.filter(|_| size > 0 || !ranged).map(|(a, b)| {
        // The chunk cap is for players, which ask again; a plain GET gets everything.
        if ranged {
            (a, b.min(a + STREAM_CHUNK - 1))
        } else {
            (a, b)
        }
    }) else {
        let mut response = Served::with(416, "text/plain; charset=utf-8", Vec::new());
        response
            .headers
            .push(("Content-Range", format!("bytes */{size}")));
        return response;
    };
    let mut body = Vec::new();
    if size > 0
        && (open.seek(SeekFrom::Start(start)).is_err()
            || open.take(end - start + 1).read_to_end(&mut body).is_err())
    {
        return Served::not_found();
    }
    let mut response = if ranged {
        Served::with(206, mime(file), body)
    } else {
        Served::with(200, mime(file), body)
    };
    response.headers.push(("Accept-Ranges", "bytes".to_owned()));
    if ranged {
        response
            .headers
            .push(("Content-Range", format!("bytes {start}-{end}/{size}")));
    }
    for (name, value) in &mut response.headers {
        if *name == "Content-Security-Policy" {
            *value = policy(id);
        }
    }
    response
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` as (first, last); `None` for anything else, including
/// several ranges.
fn parse_range(header: &str) -> Option<(Option<u64>, Option<u64>)> {
    let spec = header.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (a, b) = spec.split_once('-')?;
    let number = |t: &str| {
        if t.is_empty() {
            Some(None)
        } else {
            t.parse().ok().map(Some)
        }
    };
    let (first, last) = (number(a.trim())?, number(b.trim())?);
    (first.is_some() || last.is_some()).then_some((first, last))
}

fn resolve_range(first: Option<u64>, last: Option<u64>, size: u64) -> Option<(u64, u64)> {
    match (first, last) {
        (Some(a), Some(b)) if a <= b && a < size => Some((a, b.min(size - 1))),
        (Some(a), None) if a < size => Some((a, size - 1)),
        (None, Some(n)) if n > 0 && size > 0 => Some((size.saturating_sub(n), size - 1)),
        _ => None,
    }
}

/// Answers `GET path` from the sprout folder `root`. `if_none_match` is the request's `ETag` check.
pub fn serve(id: &str, root: &Path, path: &str, if_none_match: Option<&str>) -> Served {
    let mut response = file_response(root, path, if_none_match);
    for (name, value) in &mut response.headers {
        if *name == "Content-Security-Policy" {
            *value = policy(id);
        }
    }
    response
}

fn file_response(root: &Path, path: &str, if_none_match: Option<&str>) -> Served {
    let Some(file) = resolve(root, path) else {
        return Served::not_found();
    };
    let Ok(meta) = fs::metadata(&file) else {
        return Served::not_found();
    };
    let etag = etag(&meta);
    if if_none_match.is_some_and(|sent| sent.split(',').any(|candidate| candidate.trim() == etag)) {
        let mut response = Served::with(304, mime(&file), Vec::new());
        response.headers.push(("ETag", etag));
        return response;
    }
    let Ok(body) = fs::read(&file) else {
        return Served::not_found();
    };
    let mut response = Served::with(200, mime(&file), body);
    response.headers.push(("ETag", etag));
    response
}

/// Files the sprout itself uses but a view has no business reading.
fn hidden(first_segment: &str) -> bool {
    matches!(
        first_segment,
        "sidecar" | "sprout.toml" | "CHECKSUMS" | "SIGNATURE" | "PUBLIC_KEY"
    )
}

/// The file inside `root` the path names, or `None`. `""` and a trailing `/` mean `index.html`.
fn resolve(root: &Path, path: &str) -> Option<PathBuf> {
    if path.contains('\\') || path.contains('\0') {
        return None;
    }
    let mut relative = PathBuf::new();
    for (index, part) in Path::new(path).components().enumerate() {
        match part {
            Component::Normal(name) => {
                let name = name.to_str()?;
                // Dotfiles hide `.croft-dev`, `.git` and the like; `node_modules` isn't a view's.
                if name.starts_with('.') || name == "node_modules" || (index == 0 && hidden(name)) {
                    return None;
                }
                relative.push(name);
            }
            _ => return None,
        }
    }
    if path.is_empty() || path.ends_with('/') {
        relative.push("index.html");
    }
    let joined = root.join(&relative);
    // Following links is how a folder reaches outside itself: the real path must stay inside.
    let real = fs::canonicalize(&joined).ok()?;
    let root = fs::canonicalize(root).ok()?;
    (real.starts_with(&root) && real.is_file()).then_some(real)
}

fn etag(meta: &fs::Metadata) -> String {
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("W/\"{:x}-{:x}\"", meta.len(), modified)
}

fn mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("wasm") => "application/wasm",
        Some("txt" | "md") => "text/plain; charset=utf-8",
        Some("mp4" | "m4v") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("m4a") => "audio/mp4",
        Some("ogg" | "oga") => "audio/ogg",
        Some("wav") => "audio/wav",
        Some("flac") => "audio/flac",
        Some("mov") => "video/quicktime",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sprout() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        for (path, text) in [
            ("index.html", "<!doctype html>"),
            ("views/editor/index.html", "<p>editor</p>"),
            ("views/app.js", "export {};"),
            ("views/style.css", "body{}"),
            ("sprout.toml", "id = \"a.b\""),
            ("SIGNATURE", "sig"),
            ("sidecar/aarch64-apple-darwin/bin", "binary"),
            (".croft-dev/data", "x"),
            ("node_modules/dep/index.js", "x"),
        ] {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            fs::write(path, text).expect("write");
        }
        dir
    }

    #[test]
    fn fr25_both_url_forms_name_a_sprout_and_a_path() {
        let want = |id: &str, path: &str| {
            Some(Target {
                id: id.to_owned(),
                path: path.to_owned(),
            })
        };
        assert_eq!(
            parse_url("sprout://srctool.tend/views/a.js"),
            want("srctool.tend", "views/a.js")
        );
        assert_eq!(parse_url("sprout://srctool.tend"), want("srctool.tend", ""));
        assert_eq!(
            parse_url("sprout://srctool.tend/?x=1#y"),
            want("srctool.tend", "")
        );
        assert_eq!(
            parse_url("http://sprout.localhost/srctool.tend/views/a.js"),
            want("srctool.tend", "views/a.js")
        );
        assert_eq!(parse_url("https://SPROUT.localhost/a.b/"), want("a.b", ""));
        assert_eq!(
            parse_url("sprout://a.b/my%20file.txt"),
            want("a.b", "my file.txt")
        );
    }

    // wry turns `http://sprout.localhost/<id>/<path>` back into this before the app sees it.
    #[test]
    fn fr25_the_windows_request_form_names_the_sprout_after_localhost() {
        let want = |id: &str, path: &str| {
            Some(Target {
                id: id.to_owned(),
                path: path.to_owned(),
            })
        };
        assert_eq!(
            parse_url("sprout://localhost/srctool.tend/views/a.js?x=1"),
            want("srctool.tend", "views/a.js")
        );
        assert_eq!(parse_url("sprout://LOCALHOST/a.b"), want("a.b", ""));
        assert_eq!(parse_url("sprout://localhost/"), None);
        assert_eq!(parse_url("sprout://localhost"), None);
    }

    #[test]
    fn fr25_other_urls_and_bad_ids_are_not_sprout_requests() {
        for uri in [
            "http://example.com/a.b/x",
            "http://sprout.localhost.evil.com/a.b/x",
            "tauri://localhost/index.html",
            "sprout:///x",
            "sprout://a b/x",
            "sprout://a.b/%zz",
            "sprout://a.b/%ff",
            "not a url",
            "http://sprout.localhost/",
        ] {
            assert_eq!(parse_url(uri), None, "{uri}");
        }
    }

    #[test]
    fn fr25_a_view_is_served_with_its_type_and_the_csp() {
        let dir = sprout();
        let page = serve("acme.notes", dir.path(), "views/editor/index.html", None);
        assert_eq!(page.status, 200);
        assert_eq!(page.body, b"<p>editor</p>");
        assert_eq!(
            page.header("content-type"),
            Some("text/html; charset=utf-8")
        );
        assert_eq!(
            serve("acme.notes", dir.path(), "views/app.js", None).header("content-type"),
            Some("text/javascript; charset=utf-8")
        );
        assert_eq!(
            serve("acme.notes", dir.path(), "views/style.css", None).header("content-type"),
            Some("text/css; charset=utf-8")
        );
        // The folder's root and a trailing slash mean index.html.
        assert_eq!(
            serve("acme.notes", dir.path(), "", None).body,
            b"<!doctype html>"
        );
        assert_eq!(
            serve("acme.notes", dir.path(), "views/editor/", None).body,
            b"<p>editor</p>"
        );
    }

    #[test]
    fn fr25_every_response_carries_the_csp_and_the_security_headers() {
        let dir = sprout();
        let own = policy("acme.notes");
        for (response, expected) in [
            (
                serve("acme.notes", dir.path(), "views/app.js", None),
                own.as_str(),
            ),
            (
                serve("acme.notes", dir.path(), "nope.js", None),
                own.as_str(),
            ),
            (serve("acme.notes", dir.path(), "../x", None), own.as_str()),
            // A refusal belongs to no sprout.
            (Served::forbidden(), CSP),
        ] {
            assert_eq!(
                response.header("content-security-policy"),
                Some(expected),
                "{}",
                response.status
            );
            assert_eq!(response.header("x-content-type-options"), Some("nosniff"));
            assert_eq!(response.header("access-control-allow-origin"), Some("*"));
        }
        for needed in [
            "default-src 'none'",
            "connect-src 'none'",
            "object-src 'none'",
            "frame-src 'none'",
            "base-uri 'none'",
        ] {
            assert!(CSP.contains(needed), "{needed}");
        }
        assert!(
            !CSP.contains("unsafe-eval") && !CSP.contains("script-src 'unsafe-inline'"),
            "no eval, no inline scripts"
        );
    }

    #[test]
    fn fr25_a_path_outside_the_sprouts_folder_returns_404() {
        let dir = sprout();
        let outside = dir.path().parent().expect("parent").join("outside.txt");
        fs::write(&outside, "secret").expect("write");
        for path in [
            "../outside.txt",
            "views/../../outside.txt",
            "/etc/passwd",
            "views\\..\\..\\outside.txt",
            "views/\0",
            ".croft-dev/data",
            "node_modules/dep/index.js",
            "views",
            "views/missing.js",
        ] {
            let response = serve("acme.notes", dir.path(), path, None);
            assert_eq!(response.status, 404, "{path:?}");
            assert_eq!(response.body, b"Not found");
        }
        let _ = fs::remove_file(outside);
    }

    #[test]
    fn fr25_what_a_view_has_no_business_reading_is_a_404() {
        let dir = sprout();
        for path in [
            "sprout.toml",
            "SIGNATURE",
            "sidecar/aarch64-apple-darwin/bin",
            "sidecar/",
        ] {
            assert_eq!(
                serve("acme.notes", dir.path(), path, None).status,
                404,
                "{path}"
            );
        }
        // The same names deeper in the tree are the sprout's own files.
        let nested = dir.path().join("views/sprout.toml");
        fs::write(&nested, "x").expect("write");
        assert_eq!(
            serve("acme.notes", dir.path(), "views/sprout.toml", None).status,
            200
        );
    }

    #[cfg(unix)]
    #[test]
    fn fr25_a_link_out_of_the_folder_is_not_followed() {
        let dir = sprout();
        let outside = tempfile::tempdir().expect("outside");
        fs::write(outside.path().join("secret.txt"), "secret").expect("write");
        std::os::unix::fs::symlink(
            outside.path().join("secret.txt"),
            dir.path().join("views/link.txt"),
        )
        .expect("link");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("views/dir")).expect("link");
        assert_eq!(
            serve("acme.notes", dir.path(), "views/link.txt", None).status,
            404
        );
        assert_eq!(
            serve("acme.notes", dir.path(), "views/dir/secret.txt", None).status,
            404
        );
    }

    #[test]
    fn fr25_a_matching_etag_is_a_304_with_no_body() {
        let dir = sprout();
        let first = serve("acme.notes", dir.path(), "views/app.js", None);
        let etag = first.header("etag").expect("etag").to_owned();
        let again = serve("acme.notes", dir.path(), "views/app.js", Some(&etag));
        assert_eq!((again.status, again.body.len()), (304, 0));
        assert_eq!(again.header("etag"), Some(etag.as_str()));
        assert_eq!(
            serve(
                "acme.notes",
                dir.path(),
                "views/app.js",
                Some("W/\"other\"")
            )
            .status,
            200
        );
    }

    #[test]
    fn nfr5_on_windows_a_frame_of_one_sprout_cannot_read_another_sprouts_files() {
        // The page asking is `sprout://a.b/...` or its Windows form; the file is c.d's.
        assert!(referer_allows("a.b", Some("sprout://a.b/views/index.html")));
        assert!(referer_allows(
            "a.b",
            Some("http://sprout.localhost/a.b/views/index.html")
        ));
        assert!(!referer_allows(
            "c.d",
            Some("http://sprout.localhost/a.b/views/index.html")
        ));
        assert!(!referer_allows("c.d", Some("sprout://a.b/")));
        // The first load of a frame, and a request from the shell, carry nothing to compare.
        assert!(referer_allows("a.b", None));
        assert!(referer_allows("a.b", Some("tauri://localhost/")));
        assert!(referer_allows("a.b", Some("http://tauri.localhost/")));
    }

    #[test]
    fn nfr5_the_policy_names_only_the_sprouts_own_origin_beside_self() {
        let dir = sprout();
        let served = serve("acme.notes", dir.path(), "views/index.html", None);
        let csp = served.header("Content-Security-Policy").expect("csp");
        assert_eq!(csp, policy("acme.notes"));
        assert!(csp.contains("script-src 'self' sprout://acme.notes;"));
        assert!(csp.contains("style-src 'self' sprout://acme.notes 'unsafe-inline'"));
        assert!(csp.contains("default-src 'none'") && csp.contains("connect-src 'none'"));
        // Never the whole scheme, which would let a view load every sprout's files.
        assert!(!csp.contains("sprout: ") && !csp.contains("sprout:;"));
    }

    #[test]
    fn adr_70_a_stream_url_answers_ranges() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("clip.mp4");
        fs::write(&file, (0u8..100).collect::<Vec<_>>()).expect("write clip");
        let ask = |range: Option<&str>| stream("a.b", &file, range);

        let first = ask(Some("bytes=10-19"));
        assert_eq!(first.status, 206);
        assert_eq!(first.body, (10u8..20).collect::<Vec<_>>());
        assert_eq!(first.header("content-range"), Some("bytes 10-19/100"));
        assert_eq!(first.header("content-type"), Some("video/mp4"));
        assert_eq!(first.header("accept-ranges"), Some("bytes"));
        assert!(
            first
                .header("content-security-policy")
                .expect("csp header")
                .contains("sprout://a.b")
        );

        assert_eq!(ask(Some("bytes=95-")).body, (95u8..100).collect::<Vec<_>>());
        assert_eq!(ask(Some("bytes=-4")).body, (96u8..100).collect::<Vec<_>>());
        assert_eq!(
            ask(Some("bytes=90-999")).header("content-range"),
            Some("bytes 90-99/100")
        );
        // No Range header: the whole file, 200, no Content-Range (#185).
        let whole = ask(None);
        assert_eq!(whole.status, 200);
        assert_eq!(whole.body, (0u8..100).collect::<Vec<_>>());
        assert_eq!(whole.header("content-range"), None);
        assert_eq!(whole.header("accept-ranges"), Some("bytes"));
        for bad in [
            "bytes=100-",
            "bytes=5-2",
            "bytes=0-1,4-5",
            "items=1-2",
            "bytes=-",
        ] {
            let refused = ask(Some(bad));
            assert_eq!(refused.status, 416, "{bad}");
            assert_eq!(refused.header("content-range"), Some("bytes */100"));
        }
        assert_eq!(stream("a.b", &dir.path().join("gone"), None).status, 404);
    }

    #[test]
    fn adr_70_only_a_plain_token_is_a_stream_path() {
        assert_eq!(stream_token(".croft/stream/ab12"), Some("ab12"));
        for path in [
            ".croft/stream/",
            ".croft/stream/a/b",
            ".croft/stream/../x",
            "views/a",
            ".croft/other/ab",
        ] {
            assert_eq!(stream_token(path), None, "{path}");
        }
    }
}
