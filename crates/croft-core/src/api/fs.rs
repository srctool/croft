// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `fs` namespace (L2-4c, FR-40): files by address, every call through the broker.
//!
//! A call stays inside the project the host names, on this device, and can't write, delete or
//! move where a program would later run it (`.git`) or where Croft keeps a project's settings
//! (`.croft`). Links are followed and must still lead inside the project. A sprout sees only
//! addresses; the OS path leaves the core in one place, `fs.localPath`, for a sidecar that
//! declares `fs.direct` (ADR-64).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use notify::{EventKind, RecursiveMode, Watcher};
use serde_json::{Value, json};
use tokio::sync::broadcast;

use super::{Api, CallError, Endpoint, Notice, Origin, b64, denied, fail, invalid, missing};
use crate::address::{Address, LOCAL};
use crate::broker::{Access, Check, Request, Target};
use crate::projects::Project;

/// The most one `fs.read` returns, and one `fs.write` takes. A bigger file is read in pieces.
const FILE_LIMIT: u64 = 4 * 1024 * 1024;
/// How long a stream URL works.
const TOKEN_LIFE: Duration = Duration::from_secs(15 * 60);
/// Changes within this long of each other arrive as one `fs.changed`.
const DEBOUNCE: Duration = Duration::from_millis(150);
/// Watches one sprout may hold.
const WATCHES_PER_SPROUT: usize = 64;

pub(crate) const DENIED: &str = "croft-fs-call-denied";

/// A stream URL's token and what it opens.
pub(crate) struct StreamToken {
    pub sprout: String,
    pub path: PathBuf,
    expires: Instant,
}

impl StreamToken {
    pub(crate) fn is(&self, sprout: &str) -> bool {
        self.sprout == sprout
    }
}

/// A running `fs.watch`. Dropping it stops the watcher and, with it, the thread.
pub(crate) struct Watch {
    field: String,
    sprout: String,
    _watcher: notify::RecommendedWatcher,
}

impl Watch {
    pub(crate) fn is(&self, field: &str, sprout: &str) -> bool {
        self.field == field && self.sprout == sprout
    }
}

pub(super) fn io_error(error: &io::Error) -> CallError {
    match error.kind() {
        io::ErrorKind::NotFound => missing("croft-fs-call-notFound", "No such file."),
        _ => fail(-32603, "croft-fs-call-io", error.kind().to_string()),
    }
}

fn guarded(path: &Path) -> bool {
    path.components().any(|part| {
        part.as_os_str().to_str().is_some_and(|name| {
            name.eq_ignore_ascii_case(".git") || name.eq_ignore_ascii_case(".croft")
        })
    })
}

fn encoding(params: &Value) -> Result<bool, CallError> {
    match params.get("encoding").and_then(Value::as_str) {
        None | Some("utf8") => Ok(false),
        Some("base64") => Ok(true),
        Some(_) => Err(invalid(
            "croft-fs-call-invalid",
            "`encoding` is utf8 or base64.",
        )),
    }
}

fn number(params: &Value, key: &str) -> Result<Option<u64>, CallError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or_else(|| {
            invalid(
                "croft-fs-call-invalid",
                format!("`{key}` must be a whole number."),
            )
        }),
    }
}

impl Api {
    /// Whether the sprout may read the project's files: the permission `projects.worktrees` rests
    /// on, since it tells a sprout things about the project's repository that `fs` could read.
    pub(super) fn require_fs_read(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
    ) -> Result<(), CallError> {
        Files {
            api: self,
            origin,
            permissions,
        }
        .declared(Access::Read)
    }
}

/// What one call works with.
struct Files<'a> {
    api: &'a Api,
    origin: &'a Origin<'a>,
    permissions: &'a [Value],
}

impl Files<'_> {
    fn project(&self) -> Result<&Project, CallError> {
        self.origin
            .project
            .ok_or_else(|| missing("croft-fs-call-noProject", "No project is open."))
    }

    fn root(&self) -> Result<PathBuf, CallError> {
        fs::canonicalize(&self.project()?.root).map_err(|e| io_error(&e))
    }

    /// Asks the broker; file calls never ask the user, so a prompt is cancelled and refused.
    fn may(&self, request: &Request) -> Result<(), CallError> {
        let context = self.api.context(self.origin, self.permissions);
        match self.api.broker.check(&context, request) {
            Check::Allowed => Ok(()),
            Check::Denied(denial) => Err(fail(denial.code(), denial.detail(), denial.message)),
            Check::Waiting { prompt, .. } => {
                self.api.broker.cancel(prompt.id);
                Err(denied(DENIED, "A sprout can't do that."))
            }
        }
    }

    fn declared(&self, access: Access) -> Result<(), CallError> {
        self.may(&Request::Fs(access, Target::Project))
    }

    /// What the manifest declares, or else a hand-off: an opener that was handed exactly these
    /// addresses may read them, and write them when its opener edits (ADR-67).
    fn access(&self, access: Access, params: &Value) -> Result<(), CallError> {
        let Err(refused) = self.declared(access) else {
            return Ok(());
        };
        if self
            .api
            .handed(self.origin, params, access == Access::Write)
        {
            return Ok(());
        }
        Err(refused)
    }

    /// The address a call names (under `key`), and its path relative to the project. It must be
    /// in this project, on this device, with nothing that could leave it.
    fn address(&self, params: &Value, key: &str) -> Result<(Address, PathBuf), CallError> {
        let project = self.project()?;
        let outside = || denied(DENIED, "That address is outside this project.");
        let address: Address = params
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("croft-fs-call-invalid", format!("`{key}` is missing.")))?
            .parse()
            .map_err(|_| outside())?;
        // A query names no file of its own: only an opener is handed one (`openers.open`).
        if !address.is_local() || address.project() != project.id || address.query().is_some() {
            return Err(outside());
        }
        let mut relative = PathBuf::new();
        for part in Path::new(address.path()).components() {
            match part {
                Component::Normal(name) => relative.push(name),
                _ => return Err(outside()),
            }
        }
        Ok((address, relative))
    }

    /// The real path, following links, which must still be inside the project. What doesn't
    /// exist yet is checked from its nearest existing folder.
    fn resolve(&self, relative: &Path) -> Result<PathBuf, CallError> {
        Self::resolve_in(&self.root()?, relative)
    }

    /// [`Self::resolve`] in the project whose canonical root is `root`.
    fn resolve_in(root: &Path, relative: &Path) -> Result<PathBuf, CallError> {
        let wanted = root.join(relative);
        let mut existing = wanted.as_path();
        // `symlink_metadata`, so a link that points nowhere counts as there and is followed.
        while fs::symlink_metadata(existing).is_err() {
            existing = existing
                .parent()
                .ok_or_else(|| denied(DENIED, "Outside the project."))?;
        }
        let leads_out = || denied(DENIED, "That address leads outside this project.");
        let real = fs::canonicalize(existing).map_err(|_| leads_out())?;
        if !real.starts_with(root) {
            return Err(leads_out());
        }
        let rest = wanted
            .strip_prefix(existing)
            .map_err(|_| denied(DENIED, "Outside the project."))?;
        Ok(if rest.as_os_str().is_empty() {
            real
        } else {
            real.join(rest)
        })
    }

    /// Like [`Self::resolve`], for a call that changes something: not the project itself, and
    /// not `.git` or `.croft`, by address or by where a link leads.
    fn resolve_for_change(&self, relative: &Path) -> Result<PathBuf, CallError> {
        let path = self.resolve(relative)?;
        let root = self.root()?;
        if relative.as_os_str().is_empty()
            || guarded(relative)
            || path.strip_prefix(&root).is_ok_and(guarded)
        {
            return Err(denied(DENIED, "A sprout can't change that."));
        }
        Ok(path)
    }

    fn list(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let (address, relative) = self.address(params, "uri")?;
        let dir = self.resolve(&relative)?;
        let base = address.to_string();
        let base = base.trim_end_matches('/');
        let mut entries = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| io_error(&e))? {
            let entry = entry.map_err(|e| io_error(&e))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let kind = entry.file_type().map_err(|e| io_error(&e))?;
            let mut item = json!({
                "name": name,
                "uri": format!("{base}/{name}"),
                "kind": if kind.is_symlink() { "symlink" } else if kind.is_dir() { "dir" } else { "file" },
            });
            if kind.is_file()
                && let Ok(meta) = entry.metadata()
            {
                item["size"] = json!(meta.len());
            }
            entries.push((name, item));
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(json!({ "entries": entries.into_iter().map(|(_, e)| e).collect::<Vec<_>>() }))
    }

    fn read(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let base64 = encoding(params)?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        let mut file = File::open(&path).map_err(|e| io_error(&e))?;
        let size = file.metadata().map_err(|e| io_error(&e))?.len();
        let start = number(params, "offset")?.unwrap_or(0).min(size);
        let want = number(params, "length")?.map_or(size - start, |n| n.min(size - start));
        if want > FILE_LIMIT {
            return Err(invalid(
                "croft-fs-call-tooLarge",
                "The file is too large to read at once; read it in pieces with `offset` and `length`.",
            ));
        }
        file.seek(SeekFrom::Start(start))
            .map_err(|e| io_error(&e))?;
        let mut bytes = Vec::new();
        file.take(want)
            .read_to_end(&mut bytes)
            .map_err(|e| io_error(&e))?;
        let content = if base64 {
            b64::encode(&bytes)
        } else {
            String::from_utf8(bytes)
                .map_err(|_| invalid("croft-fs-call-notText", "The file isn't text."))?
        };
        Ok(
            json!({ "content": content, "encoding": if base64 { "base64" } else { "utf8" }, "size": size }),
        )
    }

    fn write(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Write, params)?;
        let base64 = encoding(params)?;
        let (_, relative) = self.address(params, "uri")?;
        let content = params
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("croft-fs-call-invalid", "`content` is missing."))?;
        let bytes = if base64 {
            b64::decode(content)
                .ok_or_else(|| invalid("croft-fs-call-invalid", "`content` isn't base64."))?
        } else {
            content.as_bytes().to_vec()
        };
        if bytes.len() as u64 > FILE_LIMIT {
            return Err(invalid(
                "croft-fs-call-tooLarge",
                "The file is too large to write at once.",
            ));
        }
        let path = self.resolve_for_change(&relative)?;
        let parents = params.get("createParents").and_then(Value::as_bool) == Some(true);
        if !parents && !path.parent().is_some_and(Path::is_dir) {
            return Err(missing(
                "croft-fs-call-notFound",
                "The folder doesn't exist.",
            ));
        }
        crate::atomic::write(&path, &bytes).map_err(|e| io_error(&e))?;
        Ok(Value::Null)
    }

    fn stat(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let (_, relative) = self.address(params, "uri")?;
        let real = self.resolve(&relative)?;
        let linked =
            fs::symlink_metadata(self.root()?.join(&relative)).map_err(|e| io_error(&e))?;
        let meta = fs::metadata(&real).map_err(|e| io_error(&e))?;
        let kind = if linked.is_symlink() {
            "symlink"
        } else if meta.is_dir() {
            "dir"
        } else {
            "file"
        };
        let mut out = json!({
            "kind": kind,
            "size": if meta.is_file() { meta.len() } else { 0 },
            "readonly": meta.permissions().readonly(),
        });
        if let Ok(modified) = meta.modified()
            && let Ok(since) = modified.duration_since(UNIX_EPOCH)
        {
            out["modifiedMs"] = json!(i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
        }
        Ok(out)
    }

    fn delete(&self, params: &Value) -> Result<Value, CallError> {
        self.declared(Access::Write)?;
        let (_, relative) = self.address(params, "uri")?;
        self.resolve_for_change(&relative)?;
        // The link itself goes, never what it points at.
        let target = self.root()?.join(&relative);
        fs::symlink_metadata(&target).map_err(|e| io_error(&e))?;
        self.api
            .desktop()
            .trash(&target)
            .map_err(|e| io_error(&e))?;
        Ok(Value::Null)
    }

    fn rename(&self, params: &Value) -> Result<Value, CallError> {
        self.declared(Access::Write)?;
        let (_, from) = self.address(params, "from")?;
        let (_, to) = self.address(params, "to")?;
        let from = self.resolve_for_change(&from)?;
        let to = self.resolve_for_change(&to)?;
        fs::symlink_metadata(&from).map_err(|e| io_error(&e))?;
        let overwrite = params.get("overwrite").and_then(Value::as_bool) == Some(true);
        if fs::symlink_metadata(&to).is_ok() && !overwrite {
            return Err(fail(
                -32003,
                "croft-fs-call-exists",
                "Something is already there.",
            ));
        }
        if !to.parent().is_some_and(Path::is_dir) {
            return Err(missing(
                "croft-fs-call-notFound",
                "The folder doesn't exist.",
            ));
        }
        fs::rename(&from, &to).map_err(|e| io_error(&e))?;
        // Assets that moved with it keep their place in the project's lock, whether or not the
        // sprout that made them is running (ADR-63).
        if let Ok(root) = self.root()
            && let (Ok((_, before)), Ok((_, after))) =
                (self.address(params, "from"), self.address(params, "to"))
        {
            let _ = crate::assets::followed_rename(&root, &before, &after);
        }
        Ok(Value::Null)
    }

    /// `fs.copyTo`: a file of this project into another project of the field. The sprout gets no
    /// write access there: the user confirms this one destination, every time.
    fn copy_to(&self, params: &Value) -> Result<Value, CallError> {
        self.declared(Access::Read)?;
        let (_, from) = self.address(params, "uri")?;
        let source = self.resolve(&from)?;
        let meta = fs::metadata(&source).map_err(|e| io_error(&e))?;
        if !meta.is_file() {
            return Err(invalid(
                "croft-fs-copyTo-invalid",
                "Only a file can be copied.",
            ));
        }
        if meta.len() > FILE_LIMIT {
            return Err(invalid(
                "croft-fs-call-tooLarge",
                "The file is too large to copy at once.",
            ));
        }
        let to: Address = params
            .get("to")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("croft-fs-call-invalid", "`to` is missing."))?
            .parse()
            .map_err(|_| denied(DENIED, "That address isn't a project of this field."))?;
        // Only a project this field has open: never an arbitrary folder.
        let target = self
            .origin
            .open
            .iter()
            .find(|p| p.id == to.project() && to.is_local() && to.query().is_none())
            .ok_or_else(|| denied(DENIED, "That address isn't a project of this field."))?;
        let mut relative = PathBuf::new();
        for part in Path::new(to.path()).components() {
            match part {
                Component::Normal(name) => relative.push(name),
                _ => return Err(denied(DENIED, "That address is outside its project.")),
            }
        }
        let root = fs::canonicalize(&target.root).map_err(|e| io_error(&e))?;
        let path = Self::resolve_in(&root, &relative)?;
        if relative.as_os_str().is_empty()
            || guarded(&relative)
            || path.strip_prefix(&root).is_ok_and(guarded)
        {
            return Err(denied(DENIED, "A sprout can't change that."));
        }
        if fs::symlink_metadata(&path).is_ok() {
            return Err(fail(
                -32003,
                "croft-fs-call-exists",
                "Something is already there.",
            ));
        }
        if !path.parent().is_some_and(Path::is_dir) {
            return Err(missing(
                "croft-fs-call-notFound",
                "The folder doesn't exist.",
            ));
        }
        // The user sees the destination (the real path) and answers; "always" never covers it.
        self.api.allow(
            self.origin,
            self.permissions,
            &Request::FsCopy(path.clone()),
        )?;
        let bytes = fs::read(&source).map_err(|e| io_error(&e))?;
        crate::atomic::write(&path, &bytes).map_err(|e| io_error(&e))?;
        Ok(Value::Null)
    }

    fn local_path(&self, params: &Value) -> Result<Value, CallError> {
        if self.origin.endpoint != Endpoint::Sidecar {
            return Err(denied(
                "croft-fs-call-viewsCannot",
                "Only a sprout's helper can ask for a path; a view uses fs and streams.",
            ));
        }
        if let Some(text) = params.get("uri").and_then(Value::as_str)
            && text.parse::<Address>().is_ok_and(|a| !a.is_local())
        {
            return Err(fail(
                -32004,
                "croft-fs-localPath-notLocal",
                "That address is on another device.",
            ));
        }
        self.may(&Request::FsDirect)?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        let path = path
            .to_str()
            .ok_or_else(|| fail(-32603, "croft-fs-call-io", "The path isn't text."))?;
        Ok(json!({ "path": path }))
    }

    fn reveal(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        fs::symlink_metadata(&path).map_err(|e| io_error(&e))?;
        self.api.desktop().reveal(&path).map_err(|e| io_error(&e))?;
        Ok(Value::Null)
    }

    fn stream_url(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        if !fs::metadata(&path).map_err(|e| io_error(&e))?.is_file() {
            return Err(invalid("croft-fs-call-invalid", "That isn't a file."));
        }
        // WebKitGTK can't play a media URL on a custom scheme (ADR-70); the SDK's helper pulls.
        if cfg!(target_os = "linux") {
            return Err(fail(
                -32004,
                "croft-fs-streamUrl-notAvailable",
                "This webview can't play a stream URL; pull the file with streams instead.",
            ));
        }
        let token = self.api.issue_stream_token(self.origin.sprout, path);
        Ok(json!({ "url": format!("sprout://{}/.croft/stream/{token}", self.origin.sprout) }))
    }

    fn image_url(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let size = params
            .get("size")
            .and_then(Value::as_str)
            .and_then(crate::images::ImageSize::parse)
            .ok_or_else(|| invalid("croft-fs-call-invalid", "`size` is `grid` or `carousel`."))?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        if !fs::metadata(&path).map_err(|e| io_error(&e))?.is_file() {
            return Err(invalid("croft-fs-call-invalid", "That isn't a file."));
        }
        let uri = params
            .get("uri")
            .and_then(Value::as_str)
            .unwrap_or_default();
        self.api
            .image_ask(self.origin, self.project()?, &path, size, uri)
            .map_err(|e| fail(-32603, "croft-fs-imageUrl-io", &e))
    }

    /// Opens a file for `streams.open`, at an offset.
    fn open_file(&self, params: &Value) -> Result<File, CallError> {
        self.access(Access::Read, params)?;
        let path = self.resolve(&self.address(params, "uri")?.1)?;
        // Check the kind before opening: Windows refuses to open a directory
        // for reading, which would report an I/O error instead of "not a file".
        if !fs::metadata(&path).map_err(|e| io_error(&e))?.is_file() {
            return Err(invalid("croft-fs-call-invalid", "That isn't a file."));
        }
        let mut file = File::open(&path).map_err(|e| io_error(&e))?;
        let offset = number(params, "offset")?.unwrap_or(0);
        file.seek(SeekFrom::Start(offset))
            .map_err(|e| io_error(&e))?;
        Ok(file)
    }

    fn watch(&self, params: &Value) -> Result<Value, CallError> {
        self.access(Access::Read, params)?;
        let (address, relative) = self.address(params, "uri")?;
        let path = self.resolve(&relative)?;
        fs::metadata(&path).map_err(|e| io_error(&e))?;
        let recursive = params.get("recursive").and_then(Value::as_bool) == Some(true);
        let root = self.root()?;
        let project = self.project()?.id.clone();
        let (field, sprout) = (self.origin.field.to_owned(), self.origin.sprout.to_owned());

        let mut state = self.api.lock();
        if state
            .watches
            .values()
            .filter(|w| w.field == field && w.sprout == sprout)
            .count()
            >= WATCHES_PER_SPROUT
        {
            return Err(fail(
                -32003,
                "croft-fs-watch-tooMany",
                "This sprout watches too many places; unwatch some.",
            ));
        }
        state.next_watch += 1;
        let watch_id = format!("w{}", state.next_watch);

        let (sender, receiver) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(sender).map_err(|_| {
            fail(
                -32603,
                "croft-fs-watch-failed",
                "Croft can't watch files here.",
            )
        })?;
        watcher
            .watch(
                &path,
                if recursive {
                    RecursiveMode::Recursive
                } else {
                    RecursiveMode::NonRecursive
                },
            )
            .map_err(|_| fail(-32603, "croft-fs-watch-failed", "Croft can't watch that."))?;
        let job = Reporter {
            notices: self.api.notices.clone(),
            field: field.clone(),
            sprout: sprout.clone(),
            watch_id: watch_id.clone(),
            root_address: address.to_string(),
            project,
            root,
        };
        std::thread::spawn(move || job.run(&receiver));
        state.watches.insert(
            watch_id.clone(),
            Watch {
                field,
                sprout,
                _watcher: watcher,
            },
        );
        Ok(json!({ "watchId": watch_id }))
    }

    fn unwatch(&self, params: &Value) -> Result<Value, CallError> {
        let id = super::text(params, "watchId")?;
        let mut state = self.api.lock();
        let mine = state
            .watches
            .get(id)
            .is_some_and(|w| w.field == self.origin.field && w.sprout == self.origin.sprout);
        if !mine {
            return Err(missing("croft-fs-watch-notFound", "No such watch."));
        }
        state.watches.remove(id);
        Ok(Value::Null)
    }
}

/// Turns what the OS reports into `fs.changed` and `fs.rescan`, a burst at a time.
struct Reporter {
    notices: broadcast::Sender<Notice>,
    field: String,
    sprout: String,
    watch_id: String,
    root_address: String,
    project: String,
    root: PathBuf,
}

impl Reporter {
    fn run(&self, events: &mpsc::Receiver<notify::Result<notify::Event>>) {
        let mut batch: BTreeMap<&'static str, BTreeSet<PathBuf>> = BTreeMap::new();
        let mut rescan = false;
        loop {
            match events.recv_timeout(DEBOUNCE) {
                Ok(Ok(event)) => {
                    if event.need_rescan() {
                        rescan = true;
                    }
                    let kind = match event.kind {
                        EventKind::Create(_) => "created",
                        EventKind::Remove(_) => "removed",
                        EventKind::Modify(notify::event::ModifyKind::Name(_)) => "renamed",
                        EventKind::Modify(_) | EventKind::Any => "modified",
                        EventKind::Access(_) | EventKind::Other => continue,
                    };
                    batch.entry(kind).or_default().extend(event.paths);
                }
                Ok(Err(_)) => rescan = true,
                Err(mpsc::RecvTimeoutError::Timeout) => self.flush(&mut batch, &mut rescan),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn flush(&self, batch: &mut BTreeMap<&'static str, BTreeSet<PathBuf>>, rescan: &mut bool) {
        if *rescan {
            *rescan = false;
            batch.clear();
            let _ = self.notices.send(Notice::Deliver {
                field: self.field.clone(),
                sprout: self.sprout.clone(),
                method: "fs.rescan",
                params: json!({ "watchId": self.watch_id, "root": self.root_address }),
                from: None,
            });
            return;
        }
        for (kind, paths) in std::mem::take(batch) {
            let uris: Vec<String> = paths.iter().filter_map(|p| self.address_of(p)).collect();
            if uris.is_empty() {
                continue;
            }
            let _ = self.notices.send(Notice::Deliver {
                field: self.field.clone(),
                sprout: self.sprout.clone(),
                method: "fs.changed",
                params: json!({
                    "watchId": self.watch_id,
                    "root": self.root_address,
                    "paths": uris,
                    "kind": kind,
                }),
                from: None,
            });
        }
    }

    /// The address of a path in the project, or `None` for what a sprout never sees.
    fn address_of(&self, path: &Path) -> Option<String> {
        let relative = path.strip_prefix(&self.root).ok()?;
        if guarded(relative) {
            return None;
        }
        let parts: Vec<&str> = relative
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .collect();
        Some(format!(
            "croft://{LOCAL}/{}/{}",
            self.project,
            parts.join("/")
        ))
    }
}

impl Api {
    pub(crate) fn desktop(&self) -> std::sync::Arc<dyn super::Desktop> {
        self.desktop
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// A token a stream URL carries: unguessable, for this sprout and this one file.
    pub(crate) fn issue_stream_token(&self, sprout: &str, path: PathBuf) -> String {
        let mut bytes = [0u8; 16];
        // Nothing but the OS's randomness makes a token unguessable; without it no URL is made.
        let token = if getrandom::fill(&mut bytes).is_ok() {
            bytes.iter().map(|b| format!("{b:02x}")).collect()
        } else {
            String::new()
        };
        let mut state = self.lock();
        let now = Instant::now();
        state.tokens.retain(|_, t| t.expires > now);
        if !token.is_empty() {
            state.tokens.insert(
                token.clone(),
                StreamToken {
                    sprout: sprout.to_owned(),
                    path,
                    expires: now + TOKEN_LIFE,
                },
            );
        }
        token
    }

    /// The file a stream URL opens, for the sprout it was issued to; `None` when the token is
    /// unknown, expired or another sprout's.
    #[must_use]
    pub fn stream_file(&self, sprout: &str, token: &str) -> Option<PathBuf> {
        let mut state = self.lock();
        let now = Instant::now();
        state.tokens.retain(|_, t| t.expires > now);
        state
            .tokens
            .get(token)
            .filter(|t| t.sprout == sprout)
            .map(|t| t.path.clone())
    }

    pub(super) fn fs(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let files = Files {
            api: self,
            origin,
            permissions,
        };
        let result = match method {
            "fs.list" => files.list(params),
            "fs.read" => files.read(params),
            "fs.write" => files.write(params),
            "fs.stat" => files.stat(params),
            "fs.delete" => files.delete(params),
            "fs.rename" => files.rename(params),
            "fs.copyTo" => files.copy_to(params),
            "fs.watch" => files.watch(params),
            "fs.unwatch" => files.unwatch(params),
            "fs.streamUrl" => files.stream_url(params),
            "fs.imageUrl" => files.image_url(params),
            "fs.localPath" => files.local_path(params),
            "fs.reveal" => files.reveal(params),
            _ => Err(super::not_served(method)),
        };
        // The broker logs its own refusals; this logs the ones about an address (FR-41).
        if result
            .as_ref()
            .is_err_and(|e| e.detail.starts_with("croft-fs-") && e.code == -32000)
        {
            self.broker
                .record_refusal(&self.context(origin, permissions), method);
        }
        result
    }

    /// Opens a file for a stream.
    pub(super) fn open_file(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        params: &Value,
    ) -> Result<File, CallError> {
        Files {
            api: self,
            origin,
            permissions,
        }
        .open_file(params)
    }
}

impl Api {
    /// The real path of an address in the origin's project, for what the host does on a click.
    pub(super) fn menu_path(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        uri: &str,
    ) -> Result<PathBuf, CallError> {
        let files = Files {
            api: self,
            origin,
            permissions,
        };
        let params = json!({ "uri": uri });
        let path = files.resolve(&files.address(&params, "uri")?.1)?;
        fs::symlink_metadata(&path).map_err(|e| io_error(&e))?;
        Ok(path)
    }
}
