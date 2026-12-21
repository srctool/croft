// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The image cache (#175, `fs.imageUrl` and `fs.imageReady`, FR-49): versions made in the
//! background, kept on disk, served through a stream URL, cleared with the project or the sprout.
//! Real files and the real background thread; no network.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use croft_core::api::{Api, Endpoint, MemoryVault, Notice, Origin};
use croft_core::broker::Broker;
use croft_core::fields::{FieldSpec, Fields};
use croft_core::images::{self, ImageSize, Lane, Priority, Queue, Version, pool_size};
use croft_core::paths::Paths;
use croft_core::projects::Project;
use croft_core::sprouts::{NoSecrets, Sprouts};
use serde_json::{Value, json};

struct World {
    root: tempfile::TempDir,
    paths: Paths,
    sprouts: Sprouts,
    api: Arc<Api>,
    notices: tokio::sync::broadcast::Receiver<Notice>,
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
        fs::create_dir_all(folder.join("photos")).unwrap();
        let api = Arc::new(Api::new(
            paths.clone(),
            Arc::new(Broker::new(paths.clone())),
        ));
        // No test here may reach the OS keychain (AGENTS.md section 4).
        api.set_vault(Arc::new(MemoryVault::default()));
        api.start_images();
        let notices = api.subscribe();
        Self {
            project: Project {
                id: "p1".into(),
                root: folder,
                name: "demo".into(),
                kinds: Vec::new(),
                nested: Vec::new(),
            },
            sprouts: Sprouts::new(paths.clone()),
            paths,
            api,
            notices,
            field,
            root,
        }
    }

    fn sprout(&self, name: &str, permissions: &str) -> String {
        let folder: PathBuf = self.root.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        let id = format!("test.{name}");
        fs::write(
            folder.join("sprout.toml"),
            format!(
                "id = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.7\"\n\
                 license = \"Apache-2.0\"\n\n[[parts]]\nid = \"main\"\nrequired = true\n{permissions}\n"
            ),
        )
        .unwrap();
        self.sprouts.add_dev(&folder).unwrap();
        self.sprouts.enable(&self.field, &id).unwrap();
        id
    }

    fn call(&self, sprout: &str, method: &str, params: &Value) -> Result<Value, i32> {
        self.api
            .call(
                &Origin {
                    field: &self.field,
                    sprout,
                    endpoint: Endpoint::View,
                    project: Some(&self.project),
                    open: std::slice::from_ref(&self.project),
                },
                method,
                params,
            )
            .map_err(|e| e.code)
    }

    fn photo(&self, name: &str, width: u32, height: u32) -> PathBuf {
        let path = self.project.root.join("photos").join(name);
        let img = image::RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([(x % 251) as u8, (y % 241) as u8, 90])
        });
        img.save(&path).unwrap();
        path
    }

    fn image_url(&self, sprout: &str, name: &str, size: &str) -> Result<Value, i32> {
        self.call(
            sprout,
            "fs.imageUrl",
            &json!({ "uri": format!("croft://local/p1/photos/{name}"), "size": size }),
        )
    }

    /// The `fs.imageReady` notices so far, as `(sprout, params)`.
    fn ready(&mut self) -> Vec<(String, Value)> {
        let mut found = Vec::new();
        while let Ok(notice) = self.notices.try_recv() {
            if let Notice::Deliver {
                sprout,
                method: "fs.imageReady",
                params,
                ..
            } = notice
            {
                found.push((sprout, params));
            }
        }
        found
    }

    fn cache_dir(&self, sprout: &str) -> PathBuf {
        self.paths.images_dir().join("p1").join(sprout)
    }
}

const READ: &str = r#"permissions = { fs = { read = ["project"] } }"#;

fn dimensions(path: &Path) -> (u32, u32) {
    image::image_dimensions(path).unwrap()
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "timed out: {what}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn cached(dir: &Path, size: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.contains(&format!("_{size}_")))
        })
        .collect();
    found.sort();
    found
}

#[test]
fn fr_49_a_version_is_shrunk_to_its_long_edge_and_never_enlarged() {
    let w = World::new();
    let big = w.photo("big.png", 2400, 1200);
    let small = w.photo("small.png", 200, 100);
    let paths = &w.paths;
    let make = |src: &Path, size| {
        images::Version::of(paths, "p1", "test.x", src, size)
            .unwrap()
            .render()
            .unwrap()
    };
    assert_eq!(dimensions(&make(&big, ImageSize::Grid)), (320, 160));
    assert_eq!(dimensions(&make(&big, ImageSize::Carousel)), (1600, 800));
    assert_eq!(dimensions(&make(&small, ImageSize::Grid)), (200, 100));
    assert_eq!(dimensions(&make(&small, ImageSize::Carousel)), (200, 100));
    // No alpha, so a JPEG; the original is untouched.
    assert_eq!(
        make(&big, ImageSize::Grid)
            .extension()
            .and_then(|e| e.to_str()),
        Some("jpg")
    );
    assert_eq!(dimensions(&big), (2400, 1200));
}

#[test]
fn fr_49_a_picture_with_alpha_stays_a_png_and_a_file_that_isnt_an_image_fails() {
    let w = World::new();
    let path = w.project.root.join("photos/logo.png");
    image::RgbaImage::from_pixel(64, 64, image::Rgba([1, 2, 3, 100]))
        .save(&path)
        .unwrap();
    let made = images::Version::of(&w.paths, "p1", "test.x", &path, ImageSize::Grid)
        .unwrap()
        .render()
        .unwrap();
    assert_eq!(made.extension().and_then(|e| e.to_str()), Some("png"));

    let bad = w.project.root.join("photos/notes.png");
    fs::write(&bad, "this is not a png").unwrap();
    assert!(
        images::Version::of(&w.paths, "p1", "test.x", &bad, ImageSize::Grid)
            .unwrap()
            .render()
            .is_err()
    );
}

#[test]
fn fr_49_a_changed_file_is_a_new_version_and_the_old_one_is_removed() {
    let w = World::new();
    let path = w.photo("a.png", 800, 600);
    let first = images::Version::of(&w.paths, "p1", "test.x", &path, ImageSize::Grid).unwrap();
    let old = first.render().unwrap();
    assert_eq!(
        first.made(),
        Some(old.clone()),
        "found again without making it"
    );

    std::thread::sleep(Duration::from_millis(20));
    w.photo("a.png", 900, 600);
    let second = images::Version::of(&w.paths, "p1", "test.x", &path, ImageSize::Grid).unwrap();
    assert_eq!(
        second.made(),
        None,
        "the changed file is not the cached one"
    );
    let new = second.render().unwrap();
    assert_ne!(new, old);
    assert!(!old.exists(), "the stale version is gone");
    assert_eq!(dimensions(&new), (320, 213));
}

#[test]
fn fr_49_an_ask_is_pending_then_ready_and_the_sprout_is_told() {
    let mut w = World::new();
    let id = w.sprout("bloom", READ);
    w.photo("a.png", 1000, 500);
    let first = w.image_url(&id, "a.png", "grid").unwrap();
    assert_eq!(first["state"], "pending");

    until("the fs.imageReady", || {
        let found = w.ready();
        found.iter().any(|(sprout, params)| {
            sprout == &id
                && params["size"] == "grid"
                && params["uri"] == "croft://local/p1/photos/a.png"
                && params["url"]
                    .as_str()
                    .is_some_and(|u| u.starts_with(&format!("sprout://{id}/.croft/stream/")))
        })
    });
    let ready = w.image_url(&id, "a.png", "grid").unwrap();
    assert_eq!(ready["state"], "ready");
    // The URL opens the cached file, for this sprout only.
    let url = ready["url"].as_str().unwrap();
    let token = url.rsplit('/').next().unwrap();
    let file = w.api.stream_file(&id, token).unwrap();
    assert_eq!(dimensions(&file), (320, 160));
    assert!(file.starts_with(w.paths.images_dir()));
    assert_eq!(w.api.stream_file("test.other", token), None);
}

#[test]
fn fr_49_the_first_ask_makes_the_grid_of_the_whole_project() {
    let w = World::new();
    let id = w.sprout("bloom", READ);
    for name in ["a.png", "b.png", "c.png"] {
        w.photo(name, 640, 480);
    }
    fs::create_dir_all(w.project.root.join("node_modules/x")).unwrap();
    image::RgbImage::new(10, 10)
        .save(w.project.root.join("node_modules/x/skip.png"))
        .unwrap();
    w.image_url(&id, "a.png", "grid").unwrap();
    let dir = w.cache_dir(&id);
    until("three grid versions", || cached(&dir, "grid").len() == 3);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(cached(&dir, "grid").len(), 3, "node_modules is left out");
}

#[test]
fn fr_49_a_carousel_ask_makes_the_next_and_the_previous_ahead() {
    let w = World::new();
    let id = w.sprout("bloom", READ);
    for name in ["a.png", "b.png", "c.png", "d.png"] {
        w.photo(name, 2000, 1000);
    }
    w.image_url(&id, "b.png", "carousel").unwrap();
    let dir = w.cache_dir(&id);
    until("b and its neighbours", || {
        cached(&dir, "carousel").len() == 3
    });
    std::thread::sleep(Duration::from_millis(300));
    // a, b and c: not d, which is two away.
    assert_eq!(cached(&dir, "carousel").len(), 3);
    assert_eq!(
        w.image_url(&id, "a.png", "carousel").unwrap()["state"],
        "ready"
    );
    assert_eq!(
        w.image_url(&id, "c.png", "carousel").unwrap()["state"],
        "ready"
    );
}

#[test]
fn fr_49_an_unreadable_image_is_failed_and_a_bad_ask_is_invalid() {
    let w = World::new();
    let id = w.sprout("bloom", READ);
    fs::write(w.project.root.join("photos/bad.png"), "not a png").unwrap();
    assert_eq!(
        w.image_url(&id, "bad.png", "grid").unwrap()["state"],
        "pending"
    );
    until("the failure", || {
        w.image_url(&id, "bad.png", "grid").unwrap()["state"] == "failed"
    });
    w.photo("a.png", 10, 10);
    assert_eq!(w.image_url(&id, "a.png", "huge"), Err(-32602));
    assert_eq!(
        w.call(
            &id,
            "fs.imageUrl",
            &json!({ "uri": "croft://local/p1/photos", "size": "grid" })
        ),
        Err(-32602),
        "a folder is not an image"
    );
}

#[test]
fn fr_41_an_image_ask_needs_fs_read_and_stays_in_the_project() {
    let w = World::new();
    let nothing = w.sprout("nothing", "");
    let reader = w.sprout("reader", READ);
    w.photo("a.png", 10, 10);
    assert_eq!(w.image_url(&nothing, "a.png", "grid"), Err(-32000));
    assert_eq!(
        w.call(
            &reader,
            "fs.imageUrl",
            &json!({ "uri": "croft://local/p1/../outside.png", "size": "grid" })
        ),
        Err(-32000)
    );
    assert_eq!(
        w.call(
            &reader,
            "fs.imageUrl",
            &json!({ "uri": "croft://local/other/a.png", "size": "grid" })
        ),
        Err(-32000)
    );
}

#[test]
fn fr_49_closing_a_project_and_uninstalling_a_sprout_remove_their_images() {
    let w = World::new();
    let (bloom, other) = (w.sprout("bloom", READ), w.sprout("other", READ));
    w.photo("a.png", 640, 480);
    for id in [&bloom, &other] {
        w.image_url(id, "a.png", "grid").unwrap();
        until("made", || {
            w.image_url(id, "a.png", "grid").unwrap()["state"] == "ready"
        });
    }
    assert!(w.cache_dir(&bloom).is_dir() && w.cache_dir(&other).is_dir());

    // Uninstalling one sprout removes only its folder.
    w.sprouts.uninstall(&bloom, &NoSecrets).unwrap();
    w.api.images_forget_sprout(&bloom);
    assert!(!w.cache_dir(&bloom).exists());
    assert!(w.cache_dir(&other).is_dir());

    // Closing the project removes the rest, and a later ask starts again.
    w.api.images_clear_project("p1");
    assert!(!w.paths.images_dir().join("p1").exists());
    assert_eq!(
        w.image_url(&other, "a.png", "grid").unwrap()["state"],
        "pending"
    );
}

#[test]
fn fr_49_opening_a_project_again_makes_what_is_missing_for_the_sprouts_that_asked() {
    let w = World::new();
    let id = w.sprout("bloom", READ);
    w.photo("a.png", 640, 480);
    w.image_url(&id, "a.png", "grid").unwrap();
    until("made", || {
        w.image_url(&id, "a.png", "grid").unwrap()["state"] == "ready"
    });
    // A restart: a new Api over the same cache, and a photo that came in meanwhile.
    w.photo("b.png", 640, 480);
    let again = Arc::new(Api::new(
        w.paths.clone(),
        Arc::new(Broker::new(w.paths.clone())),
    ));
    again.set_vault(Arc::new(MemoryVault::default()));
    again.start_images();
    again.images_prewarm("p1", &w.project.root);
    let dir = w.cache_dir(&id);
    until("b made on open", || cached(&dir, "grid").len() == 2);
    // And the old one is still there, ready at once.
    assert!(
        images::Version::of(
            &w.paths,
            "p1",
            &id,
            &w.project.root.join("photos/a.png"),
            ImageSize::Grid
        )
        .unwrap()
        .made()
        .is_some()
    );
}

/// Versions of `count` small pictures in a temp project, for the queue tests.
fn versions(w: &World, count: u32) -> Vec<Version> {
    (0..count)
        .map(|n| {
            let path = w.photo(&format!("q{n:03}.png"), 64, 48);
            Version::of(&w.paths, "p1", "test.bloom", &path, ImageSize::Grid).unwrap()
        })
        .collect()
}

#[test]
fn fr_49_a_job_that_arrives_during_a_long_scan_is_made_before_the_rest_of_it() {
    let w = World::new();
    let all = versions(&w, 6);
    let queue = Queue::default();
    for scan in &all[..5] {
        queue.ask(scan, Priority::Scan, None);
    }
    // A worker is busy with the first scan job when a tile comes into view.
    let running = queue.next(Duration::from_millis(50), Lane::Any).unwrap();
    assert_eq!(running, all[0]);
    queue.ask(&all[5], Priority::Asked, None);
    let order: Vec<Version> = (0..5)
        .map(|_| queue.next(Duration::from_millis(50), Lane::Any).unwrap())
        .collect();
    assert_eq!(
        order[0], all[5],
        "the asked tile goes before what is left of the scan"
    );
    assert_eq!(order[1..], all[1..5], "then the scan goes on, in order");
}

#[test]
fn fr_49_asked_goes_before_ahead_and_both_before_the_scan() {
    let w = World::new();
    let all = versions(&w, 3);
    let queue = Queue::default();
    queue.ask(&all[0], Priority::Scan, None);
    queue.ask(&all[1], Priority::Ahead, None);
    queue.ask(&all[2], Priority::Asked, None);
    let order: Vec<Version> = (0..3)
        .map(|_| queue.next(Duration::from_millis(50), Lane::Any).unwrap())
        .collect();
    assert_eq!(order, [all[2].clone(), all[1].clone(), all[0].clone()]);
}

#[test]
fn fr_49_one_worker_never_takes_the_scan_so_a_visible_tile_always_has_one() {
    let w = World::new();
    let all = versions(&w, 3);
    let queue = Queue::default();
    for scan in &all {
        queue.ask(scan, Priority::Scan, None);
    }
    assert!(
        queue
            .next(Duration::from_millis(50), Lane::Visible)
            .is_none(),
        "the visible lane is left to Asked and Ahead"
    );
    queue.ask(&all[1], Priority::Ahead, None);
    assert_eq!(
        queue
            .next(Duration::from_millis(50), Lane::Visible)
            .unwrap(),
        all[1],
        "an Ahead job moved up from the scan is theirs"
    );
}

#[test]
fn fr_49_the_pool_is_small_and_bounded_however_many_images_wait() {
    assert!((2..=8).contains(&pool_size()), "{}", pool_size());
}

#[test]
fn fr_49_a_tile_asked_while_the_scan_runs_is_ready_before_the_scan_is_done() {
    let mut w = World::new();
    let id = w.sprout("bloom", READ);
    for n in 0..60 {
        w.photo(&format!("s{n:03}.png"), 800, 600);
    }
    w.photo("zz-visible.png", 800, 600);
    // The first ask starts the scan of all 61, and makes its own tile.
    w.image_url(&id, "s000.png", "grid").unwrap();
    let dir = w.cache_dir(&id);
    until("the scan to have started", || {
        !cached(&dir, "grid").is_empty()
    });
    assert_eq!(
        w.image_url(&id, "zz-visible.png", "grid").unwrap()["state"],
        "pending"
    );
    let mut told = false;
    until("the visible tile", || {
        told = told
            || w.ready().iter().any(|(_, p)| {
                p["uri"]
                    .as_str()
                    .is_some_and(|u| u.ends_with("zz-visible.png"))
            });
        told
    });
    assert!(
        cached(&dir, "grid").len() < 61,
        "the scan is still going when the visible tile is told"
    );
    until("the scan to finish", || cached(&dir, "grid").len() == 61);
}
