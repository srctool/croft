// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Start Croft at login (srctool/croft#217, Farmhand M2-8): the setting, and what asks the
//! operating system to register or remove the login item. The OS sits behind `LoginItem`, so
//! these tests use a fake and never touch a real login item or the registry.

#![allow(clippy::unwrap_used)]

use std::sync::Mutex;

use croft_core::login::{KEY, LoginError, LoginItem, is_on, set_start_at_login};
use croft_core::paths::Paths;
use croft_core::settings::{Scope, SettingValue, Settings};

/// What the operating system holds, and what was asked of it.
#[derive(Default)]
struct Fake {
    registered: Mutex<bool>,
    calls: Mutex<Vec<bool>>,
    fail: bool,
}

impl LoginItem for Fake {
    fn set(&self, on: bool) -> Result<(), LoginError> {
        self.calls.lock().unwrap().push(on);
        if self.fail {
            return Err(LoginError::new("the system said no"));
        }
        *self.registered.lock().unwrap() = on;
        Ok(())
    }

    fn is_registered(&self) -> Result<bool, LoginError> {
        Ok(*self.registered.lock().unwrap())
    }
}

fn settings() -> (Settings, tempfile::TempDir) {
    let root = tempfile::tempdir().unwrap();
    (
        Settings::new(Paths::under(&root.path().join("croft"))),
        root,
    )
}

#[test]
fn fr_32_a_fresh_install_has_it_off_and_registers_nothing() {
    let (settings, _root) = settings();
    let fake = Fake::default();
    assert!(!is_on(&settings).unwrap());
    assert!(
        fake.calls.lock().unwrap().is_empty(),
        "nothing asked of the OS"
    );
    assert!(!fake.is_registered().unwrap());
}

struct Row {
    what: &'static str,
    /// The setting before; the OS holds what it says.
    before: Option<bool>,
    asked: bool,
    os_fails: bool,
    setting_after: bool,
    registered_after: bool,
}

const fn row(
    what: &'static str,
    before: Option<bool>,
    asked: bool,
    os_fails: bool,
    setting_after: bool,
    registered_after: bool,
) -> Row {
    Row {
        what,
        before,
        asked,
        os_fails,
        setting_after,
        registered_after,
    }
}

/// One row per case.
#[test]
fn fr_32_turning_it_on_registers_and_off_removes_and_a_refusal_changes_nothing() {
    let rows = [
        row("on from nothing", None, true, false, true, true),
        row("on from off", Some(false), true, false, true, true),
        row("off from on", Some(true), false, false, false, false),
        row("off from nothing", None, false, false, false, false),
        row("on again", Some(true), true, false, true, true),
        row("the OS refuses on", Some(false), true, true, false, false),
        row("the OS refuses off", Some(true), false, true, true, true),
    ];
    for r in rows {
        let (settings, _root) = settings();
        if let Some(value) = r.before {
            settings
                .set(&Scope::Croft, KEY, SettingValue::Bool(value))
                .unwrap();
        }
        let fake = Fake {
            registered: Mutex::new(r.before.unwrap_or(false)),
            fail: r.os_fails,
            ..Fake::default()
        };
        let outcome = set_start_at_login(&settings, &fake, r.asked);
        assert_eq!(outcome.is_err(), r.os_fails, "{}", r.what);
        assert_eq!(
            is_on(&settings).unwrap(),
            r.setting_after,
            "{}: setting",
            r.what
        );
        assert_eq!(
            *fake.registered.lock().unwrap(),
            r.registered_after,
            "{}: registered",
            r.what
        );
    }
}

#[test]
fn fr_32_a_setting_of_the_wrong_type_counts_as_off() {
    let (settings, _root) = settings();
    settings
        .set(&Scope::Croft, KEY, SettingValue::String("yes".into()))
        .unwrap();
    assert!(!is_on(&settings).unwrap());
}
