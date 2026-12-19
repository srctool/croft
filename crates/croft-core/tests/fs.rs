// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `fs` namespace on the real host: scope, permissions and files (L2-4c, FR-40, NFR-5).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use croft_core::api::{Api, Desktop, Endpoint, Notice, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use serde_json::{Value, json};

/// A desktop that records what it was asked and moves nothing to a real trash.
#[derive(Default)]
struct FakeDesktop {
    trashed: Mutex<Vec<PathBuf>>,
    revealed: Mutex<Vec<PathBuf>>,
}

impl Desktop for FakeDesktop {
    fn trash(&self, path: &Path) -> io::Result<()> {
        self.trashed.lock().unwrap().push(path.to_owned());
        if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }

    fn reveal(&self, path: &Path) -> io::Result<()> {
        self.revealed.lock().unwrap().push(path.to_owned());
        Ok(())
    }
}

struct World {
    root: tempfile::TempDir,
    sprouts: Sprouts,
    api: Api,
    desktop: Arc<FakeDesktop>,
    field: String,
    project: Project,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(&root.path().join("croft"));
        let field = Fields::new(paths.clone())
            .create(FieldSpec::blank())
            .unwrap()
            .id;
        let folder = root.path().join("project");
        fs::create_dir_all(folder.join("notes")).unwrap();
        fs::write(folder.join("notes/a.md"), "# a").unwrap();
        fs::write(root.path().join("outside.txt"), "not yours").unwrap();
        let api = Api::new(paths.clone(), Arc::new(Broker::new(paths.clone())));
        let desktop = Arc::new(FakeDesktop::default());
        api.set_desktop(desktop.clone());
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            api,
            desktop,
            sprouts: Sprouts::new(paths),
            field,
            root,
        }
    }

    /// A dev sprout on in the field, with these permissions on its one part.
    fn sprout(&self, name: &str, permissions: &str) -> String {
        let folder: PathBuf = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.3\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n"
            ),
        )
        .unwrap();
        self.sprouts.add_dev(&folder).unwrap();
        self.sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn call(&self, sprout: &str, method: &str, params: Value) -> Result<Value, i32> {
        self.call_as(sprout, Endpoint::View, method, params)
    }

    fn call_as(
        &self,
        sprout: &str,
        endpoint: Endpoint,
        method: &str,
        params: Value,
    ) -> Result<Value, i32> {
        self.answer(sprout, endpoint, method, params)
            .map_err(|e| e.code)
    }

    fn answer(
        &self,
        sprout: &str,
        endpoint: Endpoint,
        method: &str,
        params: Value,
    ) -> Result<Value, croft_core::api::CallError> {
        self.api.call(
            &Origin {
                field: &self.field,
                sprout,
                endpoint,
                project: Some(&self.project),
                open: std::slice::from_ref(&self.project),
            },
            method,
            &params,
        )
    }
}

const BOTH: &str = r#"permissions = { fs = { read = ["project"], write = ["project"] } }"#;
fn uri(path: &str) -> Value {
    json!({ "uri": format!("croft://local/p1/{path}") })
}

fn write(path: &str) -> Value {
    json!({ "uri": format!("croft://local/p1/{path}"), "content": "x", "createParents": true })
}

#[test]
fn nfr5_a_call_needs_the_permission_its_part_declares() {
    let world = World::new();
    let none = world.sprout("none", "");
    let reader = world.sprout("reader", r#"permissions = { fs = { read = ["project"] } }"#);
    let cases = [
        (&none, "fs.read", uri("notes/a.md"), Err(-32000)),
        (&none, "fs.list", uri("notes"), Err(-32000)),
        (&none, "fs.write", write("notes/b.md"), Err(-32000)),
        (&reader, "fs.write", write("notes/b.md"), Err(-32000)),
        (&reader, "fs.delete", uri("notes/a.md"), Err(-32000)),
        // secrets is a real namespace since L2-4d: a view without the permission is refused.
        (&reader, "secrets.get", json!({ "name": "t" }), Err(-32000)),
    ];
    for (sprout, method, params, expected) in cases {
        assert_eq!(
            world.call(sprout, method, params),
            expected,
            "{sprout} {method}"
        );
    }
    assert_eq!(
        world.call(&reader, "fs.read", uri("notes/a.md")).unwrap()["content"],
        "# a"
    );
    assert!(!world.project.root.join("notes/b.md").exists());
}

#[test]
fn fr_41_a_refused_call_is_in_the_audit_log_without_its_address() {
    let world = World::new();
    let none = world.sprout("none", "");
    let notes = world.sprout("notes", BOTH);
    world.call(&none, "fs.read", uri("notes/a.md")).unwrap_err();
    world
        .call(&notes, "fs.read", uri("../outside.txt"))
        .unwrap_err();
    let log = fs::read_to_string(world.root.path().join("croft/logs/audit.log")).unwrap();
    assert_eq!(log.lines().count(), 2, "{log}");
    assert!(log.contains("denied-undeclared") && log.contains("denied-address"));
    assert!(!log.contains("outside") && !log.contains("a.md"), "{log}");
}

#[test]
fn nfr5_no_address_leaves_the_project() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    for path in [
        "croft://local/p1/../outside.txt",
        "croft://local/p1/notes/../../outside.txt",
        "croft://local/p2/notes/a.md",
        "croft://local/p10/notes/a.md",
        "croft://other/p1/notes/a.md",
        "file:///etc/hosts",
    ] {
        let read = world.call(&id, "fs.read", json!({ "uri": path }));
        assert_eq!(read, Err(-32000), "{path}");
    }
}

#[cfg(unix)]
#[test]
fn nfr5_a_link_out_of_the_project_is_not_followed() {
    use std::os::unix::fs::symlink;
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let root = &world.project.root;
    symlink(world.root.path(), root.join("away")).unwrap();
    symlink(world.root.path().join("not-yet.txt"), root.join("dangling")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    symlink(root.join(".git"), root.join("innocent")).unwrap();

    assert_eq!(
        world.call(&id, "fs.read", uri("away/outside.txt")),
        Err(-32000)
    );
    assert_eq!(
        world.call(&id, "fs.write", write("away/new.txt")),
        Err(-32000)
    );
    assert_eq!(world.call(&id, "fs.write", write("dangling")), Err(-32000));
    assert_eq!(
        world.call(&id, "fs.write", write("innocent/config")),
        Err(-32000)
    );
    assert!(!world.root.path().join("new.txt").exists());
    assert!(!world.root.path().join("not-yet.txt").exists());
}

#[test]
fn nfr5_a_sprout_cannot_write_where_programs_or_croft_would_read_it() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    for path in [
        ".git/hooks/pre-commit",
        "sub/.GIT/config",
        ".croft/settings.toml",
        "",
    ] {
        assert_eq!(
            world.call(&id, "fs.write", write(path)),
            Err(-32000),
            "{path}"
        );
    }
}

#[test]
fn roadmap_l1_notes_are_saved_in_the_project() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    assert_eq!(
        world.call(&id, "projects.roots", json!({ "projectId": "p1" })),
        Ok(json!({ "roots": ["croft://local/p1/"] }))
    );
    world.call(&id, "fs.write", write("fresh/b.md")).unwrap();
    assert_eq!(
        fs::read_to_string(world.project.root.join("fresh/b.md")).unwrap(),
        "x"
    );
    let listed = world.call(&id, "fs.list", uri("notes")).unwrap();
    assert_eq!(
        listed["entries"],
        json!([{ "name": "a.md", "uri": "croft://local/p1/notes/a.md", "kind": "file", "size": 3 }])
    );
    assert_eq!(world.call(&id, "fs.list", uri("nowhere")), Err(-32002));
    let no_parents = json!({ "uri": "croft://local/p1/missing/c.md", "content": "x" });
    assert_eq!(world.call(&id, "fs.write", no_parents), Err(-32002));
}

#[test]
fn fr_80_no_view_facing_result_carries_an_os_path() {
    let world = World::new();
    let sprout = world.sprout("both", BOTH);
    let real = fs::canonicalize(world.root.path()).unwrap();
    let os = [
        world.root.path().to_string_lossy().into_owned(),
        real.to_string_lossy().into_owned(),
    ];
    let answer =
        |method: &str, params: Value| match world.answer(&sprout, Endpoint::View, method, params) {
            Ok(value) => value.to_string(),
            Err(error) => error.message,
        };
    let check = |method: &str, params: Value| {
        let text = answer(method, params);
        for path in &os {
            assert!(
                !text.contains(path.as_str()),
                "{method} told the view: {text}"
            );
        }
    };

    check("projects.active", json!({}));
    check("projects.roots", json!({ "projectId": "p1" }));
    check("fs.list", uri("notes"));
    check("fs.read", uri("notes/a.md"));
    check("fs.read", uri("missing.md"));
    check("fs.read", uri("notes"));
    check("fs.write", write("notes/new.md"));
    check(
        "fs.write",
        json!({ "uri": "croft://local/p1/no/such.md", "content": "x" }),
    );

    // The core's own errors name files; the view must not get those words.
    let field = Paths::under(&world.root.path().join("croft"))
        .field_dir(&world.field)
        .unwrap();
    fs::write(field.join("sprouts.toml"), "not toml [").unwrap();
    check("fs.read", uri("notes/a.md"));
}

const DIRECT: &str =
    r#"permissions = { fs = { read = ["project"], write = ["project"], direct = ["project"] } }"#;

fn text_of(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap().to_owned()
}

#[test]
fn fr_40_read_takes_a_slice_and_either_encoding() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    fs::write(world.project.root.join("bin.dat"), [0u8, 1, 2, 3, 4, 5]).unwrap();
    let slice = world
        .call(
            &id,
            "fs.read",
            json!({ "uri": "croft://local/p1/bin.dat", "encoding": "base64", "offset": 2, "length": 3 }),
        )
        .unwrap();
    assert_eq!(
        slice,
        json!({ "content": "AgME", "encoding": "base64", "size": 6 })
    );
    // Past the end is empty, not an error.
    let past = world
        .call(
            &id,
            "fs.read",
            json!({ "uri": "croft://local/p1/bin.dat", "encoding": "base64", "offset": 99 }),
        )
        .unwrap();
    assert_eq!(past["content"], "");
    // Bytes that aren't UTF-8 are not text.
    fs::write(world.project.root.join("raw.dat"), [0xff_u8, 0xfe]).unwrap();
    let not_text = world.call(&id, "fs.read", uri("raw.dat"));
    assert_eq!(not_text.unwrap_err(), -32602);
    // A file over the limit is read in pieces.
    fs::write(
        world.project.root.join("big.dat"),
        vec![7u8; 5 * 1024 * 1024],
    )
    .unwrap();
    let whole = json!({ "uri": "croft://local/p1/big.dat", "encoding": "base64" });
    assert_eq!(world.call(&id, "fs.read", whole), Err(-32602));
    let piece = json!({ "uri": "croft://local/p1/big.dat", "encoding": "base64", "offset": 4_194_304, "length": 16 });
    assert_eq!(
        world.call(&id, "fs.read", piece).unwrap()["size"],
        5 * 1024 * 1024
    );
}

#[test]
fn fr_40_write_takes_base64_and_stat_says_what_is_there() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let put = json!({ "uri": "croft://local/p1/img/p.bin", "content": "AAEC", "encoding": "base64", "createParents": true });
    world.call(&id, "fs.write", put).unwrap();
    assert_eq!(
        fs::read(world.project.root.join("img/p.bin")).unwrap(),
        [0, 1, 2]
    );
    let bad = json!({ "uri": "croft://local/p1/x", "content": "***", "encoding": "base64" });
    assert_eq!(world.call(&id, "fs.write", bad), Err(-32602));

    let file = world.call(&id, "fs.stat", uri("img/p.bin")).unwrap();
    assert_eq!(
        (file["kind"].as_str(), file["size"].as_u64()),
        (Some("file"), Some(3))
    );
    assert!(file["modifiedMs"].as_i64().unwrap() > 0);
    let dir = world.call(&id, "fs.stat", uri("img")).unwrap();
    assert_eq!(dir["kind"], "dir");
    assert_eq!(world.call(&id, "fs.stat", uri("nope")), Err(-32002));
}

#[test]
fn fr_40_delete_moves_to_the_trash_and_rename_keeps_what_is_there() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    world.call(&id, "fs.delete", uri("notes/a.md")).unwrap();
    assert!(!world.project.root.join("notes/a.md").exists());
    assert_eq!(world.desktop.trashed.lock().unwrap().len(), 1);
    assert_eq!(world.call(&id, "fs.delete", uri("notes/a.md")), Err(-32002));
    // Neither the project, nor .git or .croft, can be deleted.
    fs::create_dir_all(world.project.root.join(".git")).unwrap();
    for path in ["", ".git", ".croft/settings.toml"] {
        assert_eq!(
            world.call(&id, "fs.delete", uri(path)),
            Err(-32000),
            "{path:?}"
        );
    }

    fs::write(world.project.root.join("one.txt"), "1").unwrap();
    fs::write(world.project.root.join("two.txt"), "2").unwrap();
    let rename = |from: &str, to: &str, overwrite: bool| {
        world.call(
            &id,
            "fs.rename",
            json!({ "from": format!("croft://local/p1/{from}"), "to": format!("croft://local/p1/{to}"), "overwrite": overwrite }),
        )
    };
    assert_eq!(rename("one.txt", "two.txt", false), Err(-32003));
    assert_eq!(
        fs::read_to_string(world.project.root.join("two.txt")).unwrap(),
        "2"
    );
    rename("one.txt", "two.txt", true).unwrap();
    assert_eq!(
        fs::read_to_string(world.project.root.join("two.txt")).unwrap(),
        "1"
    );
    assert_eq!(rename("two.txt", ".git/two.txt", false), Err(-32000));
    assert_eq!(rename("two.txt", "../out.txt", false), Err(-32000));
    assert_eq!(rename("missing.txt", "x.txt", false), Err(-32002));
}

#[test]
fn fr_40_a_read_only_sprout_cannot_delete_or_rename() {
    let world = World::new();
    let reader = world.sprout("reader", r#"permissions = { fs = { read = ["project"] } }"#);
    let rename =
        json!({ "from": "croft://local/p1/notes/a.md", "to": "croft://local/p1/notes/b.md" });
    assert_eq!(world.call(&reader, "fs.rename", rename), Err(-32000));
    assert_eq!(
        world.call(&reader, "fs.delete", uri("notes/a.md")),
        Err(-32000)
    );
    assert!(world.project.root.join("notes/a.md").exists());
}

#[test]
fn adr_64_local_path_is_for_a_sidecar_that_declares_fs_direct() {
    let world = World::new();
    let direct = world.sprout("direct", DIRECT);
    let plain = world.sprout("plain", BOTH);
    let ask = |sprout: &str, endpoint: Endpoint, params: Value| {
        world.call_as(sprout, endpoint, "fs.localPath", params)
    };
    // A view is refused, even with the permission.
    assert_eq!(ask(&direct, Endpoint::View, uri("notes/a.md")), Err(-32000));
    // A sidecar without `fs.direct` is refused.
    assert_eq!(
        ask(&plain, Endpoint::Sidecar, uri("notes/a.md")),
        Err(-32000)
    );
    let answer = world
        .answer(
            &direct,
            Endpoint::Sidecar,
            "fs.localPath",
            uri("notes/a.md"),
        )
        .unwrap();
    let real = fs::canonicalize(world.project.root.join("notes/a.md")).unwrap();
    assert_eq!(text_of(&answer, "path"), real.to_string_lossy());
    // Another device's address is not available; an address outside the project is refused.
    let remote = json!({ "uri": "croft://vps-1/p1/notes/a.md" });
    assert_eq!(ask(&direct, Endpoint::Sidecar, remote), Err(-32004));
    assert_eq!(
        ask(&direct, Endpoint::Sidecar, uri("../outside.txt")),
        Err(-32000)
    );
}

#[test]
fn adr_67_reveal_shows_a_file_the_sprout_may_read() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let none = world.sprout("none", "");
    world.call(&id, "fs.reveal", uri("notes/a.md")).unwrap();
    assert_eq!(world.desktop.revealed.lock().unwrap().len(), 1);
    assert_eq!(world.call(&id, "fs.reveal", uri("nope")), Err(-32002));
    assert_eq!(
        world.call(&none, "fs.reveal", uri("notes/a.md")),
        Err(-32000)
    );
}

#[test]
fn adr_70_a_stream_url_is_for_one_sprout_and_one_file() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let other = world.sprout("other", BOTH);
    let asked = world.call(&id, "fs.streamUrl", uri("notes/a.md"));
    if cfg!(target_os = "linux") {
        // WebKitGTK can't play it; the SDK's helper pulls instead.
        assert_eq!(asked, Err(-32004));
        return;
    }
    let url = text_of(&asked.unwrap(), "url");
    let token = url
        .strip_prefix("sprout://test.notes/.croft/stream/")
        .unwrap();
    assert!(token.len() >= 32, "{token}");
    let file = fs::canonicalize(world.project.root.join("notes/a.md")).unwrap();
    assert_eq!(world.api.stream_file("test.notes", token), Some(file));
    assert_eq!(world.api.stream_file(&other, token), None);
    assert_eq!(world.api.stream_file("test.notes", "nope"), None);
    // A token dies with the sprout's state.
    world.api.forget(&world.field, "test.notes");
    assert_eq!(world.api.stream_file("test.notes", token), None);
    // A folder has no stream.
    assert_eq!(world.call(&id, "fs.streamUrl", uri("notes")), Err(-32602));
}

#[test]
fn fr_40_watch_reports_changes_as_addresses_and_stops_on_unwatch() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let mut notices = world.api.subscribe();
    let watch = world
        .call(
            &id,
            "fs.watch",
            json!({ "uri": "croft://local/p1/notes/", "recursive": true }),
        )
        .unwrap();
    let watch_id = text_of(&watch, "watchId");
    assert_eq!(world.call(&id, "fs.watch", uri("nope")), Err(-32002));
    // Another sprout can't stop it.
    let other = world.sprout("other", BOTH);
    assert_eq!(
        world.call(&other, "fs.unwatch", json!({ "watchId": watch_id })),
        Err(-32002)
    );

    std::thread::sleep(Duration::from_millis(200));
    fs::write(world.project.root.join("notes/new.md"), "n").unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut seen = Vec::new();
    while Instant::now() < deadline && !seen.iter().any(|u: &String| u.ends_with("notes/new.md")) {
        while let Ok(notice) = notices.try_recv() {
            if let Notice::Deliver {
                method: "fs.changed",
                params,
                sprout,
                ..
            } = notice
            {
                assert_eq!(sprout, "test.notes");
                assert_eq!(params["watchId"], watch_id);
                assert_eq!(params["root"], "croft://local/p1/notes");
                for path in params["paths"].as_array().unwrap() {
                    seen.push(path.as_str().unwrap().to_owned());
                }
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        seen.contains(&"croft://local/p1/notes/new.md".to_owned()),
        "{seen:?}"
    );
    assert!(
        seen.iter().all(|u| u.starts_with("croft://local/p1/")),
        "{seen:?}"
    );

    world
        .call(&id, "fs.unwatch", json!({ "watchId": watch_id }))
        .unwrap();
    assert_eq!(
        world.call(&id, "fs.unwatch", json!({ "watchId": watch_id })),
        Err(-32002)
    );
}

#[test]
fn fr_49_a_stream_carries_a_sidecars_bytes_to_a_view() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let open = world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "streams.open",
            json!({ "kind": "thumbnail" }),
        )
        .unwrap();
    let stream = text_of(&open, "streamId");
    let write = |data: &str| {
        world.call_as(
            &id,
            Endpoint::Sidecar,
            "streams.write",
            json!({ "streamId": stream, "data": data }),
        )
    };
    write("AAEC").unwrap();
    // A view can't write; the sidecar's chunk waits in the buffer.
    let view_write = world.call(
        &id,
        "streams.write",
        json!({ "streamId": stream, "data": "AA==" }),
    );
    assert_eq!(view_write, Err(-32000));
    let read = |max: Option<u64>| {
        let mut params = json!({ "streamId": stream });
        if let Some(n) = max {
            params["maxBytes"] = json!(n);
        }
        world.call(&id, "streams.read", params).unwrap()
    };
    assert_eq!(read(Some(2)), json!({ "data": "AAE=", "done": false }));
    assert_eq!(read(None), json!({ "data": "Ag==", "done": false }));
    world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "streams.close",
            json!({ "streamId": stream }),
        )
        .unwrap();
    assert_eq!(read(None), json!({ "data": "", "done": true }));
    // Done and drained: the stream is gone.
    assert_eq!(
        world.call(&id, "streams.read", json!({ "streamId": stream })),
        Err(-32602)
    );
    assert_eq!(write("AA=="), Err(-32602));
}

#[test]
fn fr_49_one_sprout_cannot_read_anothers_stream() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let other = world.sprout("other", BOTH);
    let open = world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "streams.open",
            json!({ "kind": "x" }),
        )
        .unwrap();
    let params = json!({ "streamId": text_of(&open, "streamId") });
    assert_eq!(
        world.call(&other, "streams.read", params.clone()),
        Err(-32602)
    );
    assert_eq!(
        world.call_as(&other, Endpoint::Sidecar, "streams.close", params),
        Err(-32602)
    );
}

#[test]
fn fr_49_a_read_waits_for_data_and_a_write_waits_for_room() {
    let world = Arc::new(World::new());
    let id = world.sprout("notes", BOTH);
    let open = world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "streams.open",
            json!({ "kind": "video" }),
        )
        .unwrap();
    let stream = text_of(&open, "streamId");

    // A read that finds nothing waits, and gets what a write brings in the meantime.
    let writer = {
        let (world, id, stream) = (world.clone(), id.clone(), stream.clone());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            world
                .call_as(
                    &id,
                    Endpoint::Sidecar,
                    "streams.write",
                    json!({ "streamId": stream, "data": "AAEC" }),
                )
                .unwrap();
        })
    };
    let started = Instant::now();
    let got = world
        .call(&id, "streams.read", json!({ "streamId": stream }))
        .unwrap();
    assert_eq!(got["data"], "AAEC");
    assert!(started.elapsed() >= Duration::from_millis(150));
    writer.join().unwrap();

    // The buffer holds a megabyte: a write that doesn't fit waits for the view to read.
    let big = croft_core_b64(&vec![1u8; 1024 * 1024]);
    world
        .call_as(
            &id,
            Endpoint::Sidecar,
            "streams.write",
            json!({ "streamId": stream, "data": big }),
        )
        .unwrap();
    let blocked = {
        let (world, id, stream) = (world.clone(), id.clone(), stream.clone());
        std::thread::spawn(move || {
            let started = Instant::now();
            world
                .call_as(
                    &id,
                    Endpoint::Sidecar,
                    "streams.write",
                    json!({ "streamId": stream, "data": "AQID" }),
                )
                .unwrap();
            started.elapsed()
        })
    };
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !blocked.is_finished(),
        "the write should wait while the buffer is full"
    );
    let chunk = world
        .call(
            &id,
            "streams.read",
            json!({ "streamId": stream, "maxBytes": 1024 * 1024 }),
        )
        .unwrap();
    assert!(!chunk["data"].as_str().unwrap().is_empty());
    assert!(blocked.join().unwrap() >= Duration::from_millis(250));
}

/// Standard base64, for the one test that needs a big chunk.
fn croft_core_b64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= c.len() {
                char::from(A[((n >> shift) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

#[test]
fn fr_49_a_stream_on_a_file_is_read_from_the_offset_and_needs_fs_read() {
    let world = World::new();
    let id = world.sprout("notes", BOTH);
    let none = world.sprout("none", "");
    fs::write(world.project.root.join("clip.bin"), [0u8, 1, 2, 3, 4, 5]).unwrap();
    let open = |sprout: &str, uri: &str| {
        world.call(
            sprout,
            "streams.open",
            json!({ "kind": "video", "uri": uri, "offset": 2 }),
        )
    };
    assert_eq!(open(&none, "croft://local/p1/clip.bin"), Err(-32000));
    assert_eq!(open(&id, "croft://local/p1/../outside.txt"), Err(-32000));
    assert_eq!(open(&id, "croft://local/p1/nope.bin"), Err(-32002));
    assert_eq!(open(&id, "croft://local/p1/notes"), Err(-32602));

    let stream = text_of(&open(&id, "croft://local/p1/clip.bin").unwrap(), "streamId");
    let read = |max: u64| {
        world
            .call(
                &id,
                "streams.read",
                json!({ "streamId": stream, "maxBytes": max }),
            )
            .unwrap()
    };
    assert_eq!(read(2), json!({ "data": "AgM=", "done": false }));
    assert_eq!(read(10), json!({ "data": "BAU=", "done": false }));
    assert_eq!(read(10), json!({ "data": "", "done": true }));
    // A stream on a file can't be written to, and closing it frees it.
    let again = text_of(&open(&id, "croft://local/p1/clip.bin").unwrap(), "streamId");
    let write = json!({ "streamId": again, "data": "AA==" });
    assert_eq!(
        world.call_as(&id, Endpoint::Sidecar, "streams.write", write),
        Err(-32602)
    );
    world
        .call(&id, "streams.close", json!({ "streamId": again }))
        .unwrap();
    assert_eq!(
        world.call(&id, "streams.read", json!({ "streamId": again })),
        Err(-32602)
    );
}

/// #185: a stream URL fetched with no `Range` header (a download, a `fetch`) gets the whole file;
/// only a ranged request is cut to the 8 MiB chunk a player asks again from.
#[test]
fn fr_49_a_stream_url_with_no_range_gets_the_whole_file_and_a_range_gets_a_chunk() {
    const NINE_MIB: u64 = 9 * 1024 * 1024;
    const CHUNK: usize = 8 * 1024 * 1024;
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("big.mp4");
    let bytes: Vec<u8> = (0..NINE_MIB).map(|i| (i % 251) as u8).collect();
    std::fs::write(&file, &bytes).expect("write file");

    let whole = croft_core::serve::stream("acme.notes", &file, None);
    assert_eq!(whole.status, 200);
    assert_eq!(whole.body.len() as u64, NINE_MIB, "not cut to the chunk");
    assert!(whole.body == bytes, "the same bytes");
    assert_eq!(whole.header("content-range"), None);
    assert_eq!(whole.header("accept-ranges"), Some("bytes"));

    let ranged = croft_core::serve::stream("acme.notes", &file, Some("bytes=0-"));
    assert_eq!(ranged.status, 206);
    assert_eq!(ranged.body.len(), CHUNK, "a ranged request keeps the chunk");
    assert_eq!(
        ranged.header("content-range"),
        Some(format!("bytes 0-{}/{NINE_MIB}", CHUNK - 1).as_str())
    );
    let rest = croft_core::serve::stream("acme.notes", &file, Some(&format!("bytes={CHUNK}-")));
    assert_eq!(rest.status, 206);
    assert_eq!(rest.body.len() as u64, NINE_MIB - CHUNK as u64);
}

/// #187: the host answers with one buffer, so a plain GET of a file over the limit is refused
/// with 413 (and says ranges work), while a ranged GET of the same file still gets its chunk.
#[test]
fn fr_49_a_stream_url_with_no_range_over_the_limit_is_413_and_a_range_still_works() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("big.mp4");
    std::fs::write(&file, vec![7u8; 1000]).expect("write file");
    let ask = |range: Option<&str>, limit: u64| {
        croft_core::serve::stream_with("acme.notes", &file, range, limit)
    };

    // At the limit: the whole file. One byte over: 413.
    let whole = ask(None, 1000);
    assert_eq!((whole.status, whole.body.len()), (200, 1000));
    let refused = ask(None, 999);
    assert_eq!(refused.status, 413);
    assert!(
        refused.body.len() < 100,
        "the refusal doesn't carry the file"
    );
    assert_eq!(refused.header("accept-ranges"), Some("bytes"));
    assert_eq!(refused.header("content-range"), None);

    // The same file with a Range header, under the same low limit: unchanged.
    let ranged = ask(Some("bytes=0-99"), 999);
    assert_eq!(ranged.status, 206);
    assert_eq!(ranged.body.len(), 100);
    assert_eq!(ranged.header("content-range"), Some("bytes 0-99/1000"));

    // The real limit is 64 MiB.
    assert_eq!(croft_core::serve::STREAM_WHOLE_MAX, 64 * 1024 * 1024);
}
