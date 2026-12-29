// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Where Croft keeps things on disk, per OS (Architecture › Data on disk).
//!
//! The layout is a pure function of the platform and a few environment values, so every OS's
//! layout is tested on every OS; [`Paths::detect`] reads the real environment, and
//! [`Paths::under`] puts everything below one folder for tests and portable use.

use std::path::{Path, PathBuf};

use thiserror::Error;

/// The OS family a layout follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    MacOs,
    Windows,
    Linux,
}

impl Platform {
    /// The OS this build runs on. Other Unixes follow the Linux (XDG) layout.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// The environment values a layout depends on. Empty and relative values count as unset.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub home: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_cache_home: Option<PathBuf>,
    pub xdg_state_home: Option<PathBuf>,
}

impl Env {
    /// Reads the process environment.
    #[must_use]
    pub fn from_process() -> Self {
        let get = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let home = if cfg!(windows) {
            get("USERPROFILE")
        } else {
            get("HOME")
        };
        Self {
            home,
            local_app_data: get("LOCALAPPDATA"),
            xdg_data_home: get("XDG_DATA_HOME"),
            xdg_cache_home: get("XDG_CACHE_HOME"),
            xdg_state_home: get("XDG_STATE_HOME"),
        }
    }
}

/// Errors from [`Paths`]. Codes follow `module-layer-function-type` (Conventions › Errors).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PathsError {
    /// No home folder (or `LOCALAPPDATA` on Windows) to build the layout from.
    #[error("couldn't find your home folder, so Croft doesn't know where to keep its files")]
    NoHome,
    /// An id used in a path is empty or could escape its folder.
    #[error("`{0}` isn't a valid id for a folder name")]
    BadId(String),
}

impl PathsError {
    /// The stable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NoHome => "croft-paths-detect-noHome",
            Self::BadId(_) => "croft-paths-id-badId",
        }
    }
}

/// Croft's folders. Cheap to clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    data: PathBuf,
    cache: PathBuf,
    logs: PathBuf,
}

fn absolute(path: &Option<PathBuf>) -> Option<&Path> {
    path.as_deref().filter(|p| p.is_absolute())
}

/// A field or sprout id is one folder name: letters, digits, `.`, `-`, `_`, never `..`.
///
/// # Errors
///
/// [`PathsError::BadId`] for anything else.
pub fn check_id(id: &str) -> Result<&str, PathsError> {
    let ok = !id.is_empty()
        && id != "."
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if ok {
        Ok(id)
    } else {
        Err(PathsError::BadId(id.to_string()))
    }
}

impl Paths {
    /// The layout for `platform` from `env`.
    ///
    /// # Errors
    ///
    /// [`PathsError::NoHome`] when the values it needs are missing.
    pub fn for_platform(platform: Platform, env: &Env) -> Result<Self, PathsError> {
        let home = absolute(&env.home);
        match platform {
            Platform::MacOs => {
                let home = home.ok_or(PathsError::NoHome)?;
                Ok(Self {
                    data: home.join("Library/Application Support/Croft"),
                    cache: home.join("Library/Caches/Croft"),
                    logs: home.join("Library/Logs/Croft"),
                })
            }
            Platform::Windows => {
                // Local, not roaming: installed sprouts and caches are big and machine-specific.
                let base = absolute(&env.local_app_data)
                    .map(Path::to_path_buf)
                    .or_else(|| home.map(|h| h.join("AppData/Local")))
                    .ok_or(PathsError::NoHome)?;
                let root = base.join("Croft");
                Ok(Self {
                    data: root.clone(),
                    cache: root.join("Cache"),
                    logs: root.join("Logs"),
                })
            }
            Platform::Linux => {
                let xdg =
                    |value: &Option<PathBuf>, fallback: &str| -> Result<PathBuf, PathsError> {
                        match absolute(value) {
                            Some(p) => Ok(p.to_path_buf()),
                            None => Ok(home.ok_or(PathsError::NoHome)?.join(fallback)),
                        }
                    };
                Ok(Self {
                    data: xdg(&env.xdg_data_home, ".local/share")?.join("croft"),
                    cache: xdg(&env.xdg_cache_home, ".cache")?.join("croft"),
                    logs: xdg(&env.xdg_state_home, ".local/state")?.join("croft/logs"),
                })
            }
        }
    }

    /// The layout of the OS this runs on, from the process environment.
    ///
    /// # Errors
    ///
    /// [`PathsError::NoHome`] when the environment has no home folder.
    pub fn detect() -> Result<Self, PathsError> {
        Self::for_platform(Platform::current(), &Env::from_process())
    }

    /// Where Croft keeps its files: `CROFT_HOME` puts everything under one folder (for tests and a
    /// portable setup), otherwise the OS's own folders. The app and the `croft` command both use
    /// this, so a command started with the same `CROFT_HOME` reaches the same instance and never
    /// the user's own.
    ///
    /// # Errors
    ///
    /// [`PathsError::NoHome`] when `CROFT_HOME` is not set and the environment has no home folder.
    pub fn from_env() -> Result<Self, PathsError> {
        Self::from_root_or_detect(std::env::var_os("CROFT_HOME").as_deref())
    }

    fn from_root_or_detect(root: Option<&std::ffi::OsStr>) -> Result<Self, PathsError> {
        match root {
            Some(root) if !root.is_empty() => Ok(Self::under(Path::new(root))),
            _ => Self::detect(),
        }
    }

    /// Everything below `root`: for tests and for a portable setup.
    #[must_use]
    pub fn under(root: &Path) -> Self {
        Self {
            data: root.join("data"),
            cache: root.join("cache"),
            logs: root.join("logs"),
        }
    }

    #[must_use]
    pub fn data(&self) -> &Path {
        &self.data
    }

    #[must_use]
    pub fn cache(&self) -> &Path {
        &self.cache
    }

    #[must_use]
    pub fn logs(&self) -> &Path {
        &self.logs
    }

    /// Big tools sprouts ask for, one copy per version, never shared with other apps' tools.
    #[must_use]
    pub fn tool_cache(&self) -> PathBuf {
        self.cache.join("tools")
    }

    /// A field's caches: safe to delete.
    ///
    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn field_cache_dir(&self, field: &str) -> Result<PathBuf, PathsError> {
        Ok(self.cache.join("sprouts").join(check_id(field)?))
    }

    /// The image cache (`fs.imageUrl`): one folder per project, and in it one per sprout.
    #[must_use]
    pub fn images_dir(&self) -> PathBuf {
        self.cache.join("images")
    }

    /// A sprout's cache in one field (`storage.cachePath`).
    ///
    /// # Errors
    ///
    /// As [`Paths::field_cache_dir`].
    pub fn sprout_cache_dir(&self, field: &str, sprout: &str) -> Result<PathBuf, PathsError> {
        Ok(self.field_cache_dir(field)?.join(check_id(sprout)?))
    }

    /// Croft's own settings.
    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.data.join("settings.toml")
    }

    /// Grants and pinned signing keys.
    #[must_use]
    pub fn trust_file(&self) -> PathBuf {
        self.data.join("trust.toml")
    }

    /// Where installed sprouts are unpacked, one folder per id and version.
    #[must_use]
    pub fn sprouts_dir(&self) -> PathBuf {
        self.data.join("sprouts")
    }

    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn sprout_dir(&self, sprout: &str, version: &str) -> Result<PathBuf, PathsError> {
        Ok(self
            .sprouts_dir()
            .join(check_id(sprout)?)
            .join(check_id(version)?))
    }

    #[must_use]
    pub fn fields_dir(&self) -> PathBuf {
        self.data.join("fields")
    }

    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn field_dir(&self, field: &str) -> Result<PathBuf, PathsError> {
        Ok(self.fields_dir().join(check_id(field)?))
    }

    /// Every sprout's private folders for one field.
    ///
    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn field_data_dir(&self, field: &str) -> Result<PathBuf, PathsError> {
        Ok(self.data.join("data").join(check_id(field)?))
    }

    /// A sprout's private folder (`storage`): per field and sprout.
    ///
    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn storage_dir(&self, field: &str, sprout: &str) -> Result<PathBuf, PathsError> {
        Ok(self
            .data
            .join("data")
            .join(check_id(field)?)
            .join(check_id(sprout)?))
    }

    /// Saved per-project state for a field.
    ///
    /// # Errors
    ///
    /// [`PathsError::BadId`] for an id that is not one safe folder name.
    pub fn state_dir(&self, field: &str) -> Result<PathBuf, PathsError> {
        Ok(self.data.join("state").join(check_id(field)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr_41_croft_home_puts_everything_under_one_folder_for_the_app_and_the_command() {
        let root = std::ffi::OsString::from("/tmp/croft-test-home");
        assert_eq!(
            Paths::from_root_or_detect(Some(&root)).ok(),
            Some(Paths::under(Path::new("/tmp/croft-test-home")))
        );
        // An empty value is no value: it falls back to the OS's folders, never to the current one.
        let empty = std::ffi::OsString::new();
        assert_eq!(
            Paths::from_root_or_detect(Some(&empty)).ok(),
            Paths::detect().ok()
        );
    }

    /// An absolute path on every OS (`/Users/a` is relative on Windows), so each OS's layout can
    /// be asserted on every OS.
    fn abs(rel: &str) -> PathBuf {
        std::env::temp_dir().join("croft-paths-test").join(rel)
    }

    fn env(home: &str) -> Env {
        Env {
            home: Some(abs(home)),
            ..Env::default()
        }
    }

    /// One row per OS layout (Architecture › Data on disk): expected data, cache and logs, each
    /// written as the pieces the layout joins.
    #[test]
    fn fr_11_layout_per_platform() {
        let rows: Vec<(Platform, Env, [PathBuf; 3])> = vec![
            (
                Platform::MacOs,
                env("home"),
                [
                    abs("home").join("Library/Application Support/Croft"),
                    abs("home").join("Library/Caches/Croft"),
                    abs("home").join("Library/Logs/Croft"),
                ],
            ),
            (
                Platform::Windows,
                Env {
                    local_app_data: Some(abs("local")),
                    ..env("home")
                },
                [
                    abs("local").join("Croft"),
                    abs("local").join("Croft").join("Cache"),
                    abs("local").join("Croft").join("Logs"),
                ],
            ),
            (
                Platform::Windows,
                env("home"),
                [
                    abs("home").join("AppData/Local").join("Croft"),
                    abs("home")
                        .join("AppData/Local")
                        .join("Croft")
                        .join("Cache"),
                    abs("home").join("AppData/Local").join("Croft").join("Logs"),
                ],
            ),
            (
                Platform::Linux,
                env("home"),
                [
                    abs("home").join(".local/share").join("croft"),
                    abs("home").join(".cache").join("croft"),
                    abs("home").join(".local/state").join("croft/logs"),
                ],
            ),
            (
                Platform::Linux,
                Env {
                    xdg_data_home: Some(abs("xd")),
                    xdg_cache_home: Some(abs("xc")),
                    xdg_state_home: Some(abs("xs")),
                    ..env("home")
                },
                [
                    abs("xd").join("croft"),
                    abs("xc").join("croft"),
                    abs("xs").join("croft/logs"),
                ],
            ),
        ];
        for (platform, env, [data, cache, logs]) in rows {
            let p = Paths::for_platform(platform, &env).expect("layout");
            assert_eq!(p.data(), data, "{platform:?} data");
            assert_eq!(p.cache(), cache, "{platform:?} cache");
            assert_eq!(p.logs(), logs, "{platform:?} logs");
        }
    }

    #[test]
    fn fr_11_relative_xdg_values_are_ignored() {
        let env = Env {
            xdg_data_home: Some("relative/data".into()),
            ..env("home")
        };
        let p = Paths::for_platform(Platform::Linux, &env).expect("layout");
        assert_eq!(p.data(), abs("home").join(".local/share").join("croft"));
    }

    #[test]
    fn fr_11_no_home_is_an_error_with_its_code() {
        for platform in [Platform::MacOs, Platform::Windows, Platform::Linux] {
            let err = Paths::for_platform(platform, &Env::default()).expect_err("no home");
            assert_eq!(err.code(), "croft-paths-detect-noHome");
        }
    }

    #[test]
    fn fr_11_files_live_where_the_architecture_note_says() {
        let r = abs("root");
        let p = Paths::under(&r);
        assert_eq!(p.settings_file(), r.join("data").join("settings.toml"));
        assert_eq!(p.trust_file(), r.join("data").join("trust.toml"));
        assert_eq!(p.field_dir("f1").expect("id"), r.join("data/fields/f1"));
        assert_eq!(
            p.sprout_dir("srctool.sample-notes", "0.1.0").expect("id"),
            r.join("data/sprouts/srctool.sample-notes/0.1.0")
        );
        assert_eq!(
            p.storage_dir("f1", "s.a").expect("id"),
            r.join("data/data/f1/s.a")
        );
        assert_eq!(p.state_dir("f1").expect("id"), r.join("data/state/f1"));
        assert_eq!(p.tool_cache(), r.join("cache/tools"));
    }

    #[test]
    fn nfr_5_ids_that_could_escape_a_folder_are_refused() {
        let p = Paths::under(&abs("root"));
        for bad in ["", ".", "..", "../x", "a/b", "a\\b", "a..b", "x\0y", "é"] {
            let err = p.field_dir(bad).expect_err(bad);
            assert_eq!(err.code(), "croft-paths-id-badId", "{bad:?}");
        }
    }
}
