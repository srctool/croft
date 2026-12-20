// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `fs.imageUrl` and `fs.imageReady` (#175): the API half of the image cache. The cache itself,
//! and the rules for what a version is, are in [`crate::images`]; this starts the background
//! thread, answers a sprout's ask and tells it when a version it waited for is made.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::{Value, json};

use super::{Api, Notice};
use crate::images::{self, ImageSize, Lane, Priority, State, Version, Waiter, pool_size};

impl Api {
    /// Starts the workers that make the cached versions: a small pool (see [`pool_size`]), never
    /// a thread per job. The first only takes what a sprout asked for or the carousel needs next,
    /// so a visible tile never waits for the scan of the project; the others take the most urgent
    /// job there is. A job that fails is marked and the worker goes on. The host calls this once
    /// at launch; until then (or in a headless core) an ask answers `pending` and nothing is
    /// made. The workers end when the last `Arc` of the API is gone.
    pub fn start_images(self: &Arc<Self>) {
        for worker in 0..pool_size() {
            let queue = Arc::clone(&self.images);
            let api: Weak<Api> = Arc::downgrade(self);
            let lane = if worker == 0 {
                Lane::Visible
            } else {
                Lane::Any
            };
            std::thread::spawn(move || {
                loop {
                    let Some(version) = queue.next(Duration::from_secs(1), lane) else {
                        if api.strong_count() == 0 {
                            return;
                        }
                        continue;
                    };
                    let made = version.render();
                    let waiters = queue.done(&version, made.is_ok());
                    let (Ok(path), Some(api)) = (made, api.upgrade()) else {
                        continue;
                    };
                    for waiter in waiters {
                        api.image_ready(&waiter, version.size, path.clone());
                    }
                }
            });
        }
    }

    fn image_ready(&self, waiter: &Waiter, size: ImageSize, made: PathBuf) {
        let url = self.image_url_of(&waiter.sprout, made);
        self.notify(Notice::Deliver {
            field: waiter.field.clone(),
            sprout: waiter.sprout.clone(),
            method: "fs.imageReady",
            params: json!({ "uri": waiter.uri, "size": size.name(), "url": url }),
            from: None,
        });
    }

    fn image_url_of(&self, sprout: &str, made: PathBuf) -> String {
        let token = self.issue_stream_token(sprout, made);
        format!("sprout://{sprout}/.croft/stream/{token}")
    }

    /// Answers `fs.imageUrl` for `path` (inside the project, checked by the caller).
    pub(super) fn image_ask(
        &self,
        origin: &super::Origin<'_>,
        project: &crate::projects::Project,
        path: &Path,
        size: ImageSize,
        uri: &str,
    ) -> Result<Value, String> {
        let version = Version::of(&self.paths, &project.id, origin.sprout, path, size)
            .map_err(|e| e.to_string())?;
        let waiter = Waiter {
            field: origin.field.to_owned(),
            sprout: origin.sprout.to_owned(),
            uri: uri.to_owned(),
        };
        let state = self.images.ask(&version, Priority::Asked, Some(waiter));
        // The first ask of a sprout in a project starts making the grid versions of all of it.
        if self.images.first_scan(&project.id, origin.sprout) {
            self.queue_scan(&project.id, origin.sprout, &project.root);
        }
        // The one before and the one after, so the carousel is ready before the user gets there.
        if size == ImageSize::Carousel {
            for near in images::neighbours(path) {
                if let Ok(next) = Version::of(&self.paths, &project.id, origin.sprout, &near, size)
                {
                    self.images.ask(&next, Priority::Ahead, None);
                }
            }
        }
        Ok(match state {
            State::Ready(made) => {
                json!({ "state": "ready", "url": self.image_url_of(origin.sprout, made) })
            }
            State::Pending => json!({ "state": "pending" }),
            State::Failed => json!({ "state": "failed" }),
        })
    }

    /// Queues the grid versions of a project's images, in a thread of its own (the walk of a big
    /// project is not for a call to wait on).
    fn queue_scan(&self, project: &str, sprout: &str, root: &Path) {
        let (queue, paths) = (Arc::clone(&self.images), self.paths.clone());
        let (project, sprout, root) = (project.to_owned(), sprout.to_owned(), root.to_path_buf());
        std::thread::spawn(move || {
            for file in images::scan(&root) {
                if let Ok(version) = Version::of(&paths, &project, &sprout, &file, ImageSize::Grid)
                {
                    queue.ask(&version, Priority::Scan, None);
                }
            }
        });
    }

    /// A project was opened: the sprouts that made images for it before get their grid versions
    /// checked and the missing ones made, so a restart finds them ready.
    pub fn images_prewarm(&self, project: &str, root: &Path) {
        for sprout in images::sprouts_with_cache(&self.paths, project) {
            if self.images.first_scan(project, &sprout) {
                self.queue_scan(project, &sprout, root);
            }
        }
    }

    /// A project was closed: its cached images go.
    pub fn images_clear_project(&self, project: &str) {
        let dir = self.paths.images_dir().join(project);
        self.images.forget_project(project, &dir);
        images::clear_project(&self.paths, project);
    }

    /// A sprout was uninstalled: what it had queued stops. (Its files go with
    /// [`crate::sprouts::Sprouts::uninstall`].)
    pub fn images_forget_sprout(&self, sprout: &str) {
        self.images.forget_sprout(sprout);
    }
}
