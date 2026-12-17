// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The L1 stand-in for the plugin API's project files (plan L1, R-7; NFR-5).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::Sprouts;
use croft_core::standin::Caller;
use serde_json::{Value, json};

struct World {
    root: tempfile::TempDir,
    sprouts: Sprouts,
    broker: Broker,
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
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            broker: Broker::new(paths.clone()),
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
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.2\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n"
            ),
        )
        .unwrap();
        self.sprouts.add_dev(&folder).unwrap();
        self.sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn call(&self, sprout: &str, method: &str, params: Value) -> Result<Value, i32> {
        Caller {
            sprouts: &self.sprouts,
            field: &self.field,
            sprout,
            project: Some(&self.project),
            broker: &self.broker,
        }
        .call(method, &params)
        .map_err(|e| e.code)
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
        (&reader, "fs.delete", uri("notes/a.md"), Err(-32601)),
        (&reader, "secrets.get", json!({ "name": "t" }), Err(-32601)),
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
        json!([{ "name": "a.md", "uri": "croft://local/p1/notes/a.md", "kind": "file" }])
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
    let answer = |method: &str, params: Value| {
        let caller = Caller {
            sprouts: &world.sprouts,
            field: &world.field,
            sprout: &sprout,
            project: Some(&world.project),
            broker: &world.broker,
        };
        match caller.call(method, &params) {
            Ok(value) => value.to_string(),
            Err(error) => error.message,
        }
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
