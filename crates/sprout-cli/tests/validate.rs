// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! FR-60: `sprout validate`. The command is run as a program, so exit codes and output are
//! what an author sees.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn sprout(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sprout"))
        .args(args)
        .output()
        .expect("runs sprout")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn write(root: &Path, path: &str, content: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, content).expect("write");
}

const MANIFEST: &str = "id = \"acme.hello\"\nname = \"Hello\"\nversion = \"0.1.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\nicon = \"icon.svg\"\n\n[[contributes.views]]\nid = \"hello\"\npart = \"main\"\nentry = \"views/index.html\"\n";

#[test]
fn fr60_the_samples_in_the_repository_pass_sprout_validate() {
    for sample in ["sprouts/sample-notes", "sprouts/sample-clock"] {
        let dir = repo().join(sample);
        let output = sprout(&["validate", dir.to_str().expect("utf8")]);
        let (out, err) = (text(&output.stdout), text(&output.stderr));
        // sample-clock has no views yet (L1-17); the manifest itself is valid either way.
        if sample.ends_with("sample-notes") {
            assert!(output.status.success(), "{sample}:\n{out}\n{err}");
            assert!(
                out.starts_with("ok: srctool.sample-notes 0.0.0 is a valid sprout (0 warnings)"),
                "{out}"
            );
        } else {
            assert!(output.status.success(), "{sample}:\n{out}\n{err}");
        }
    }
}

#[test]
fn fr60_a_valid_sprout_prints_ok_and_exits_0() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "sprout.toml", MANIFEST);
    write(dir.path(), "icon.svg", "<svg/>");
    write(dir.path(), "views/index.html", "<!doctype html>");
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "ok: acme.hello 0.1.0 is a valid sprout (0 warnings)\n"
    );
    assert_eq!(text(&output.stderr), "");
}

#[test]
fn fr60_missing_files_are_errors_that_name_the_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "sprout.toml", MANIFEST);
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert_eq!(output.status.code(), Some(1));
    let err = text(&output.stderr);
    assert!(
        err.contains("error: contributes.views[0].entry: `views/index.html` doesn't exist"),
        "{err}"
    );
    assert!(
        err.contains("error: icon: `icon.svg` doesn't exist"),
        "{err}"
    );
    assert_eq!(text(&output.stdout), "invalid: 2 errors, 0 warnings\n");
}

#[test]
fn fr60_a_missing_icon_art_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let manifest = MANIFEST
        .replace("^0.7", "^0.9")
        .replace("icon = \"icon.svg\"", "icon_art = \"icon-art.svg\"");
    write(dir.path(), "sprout.toml", &manifest);
    write(dir.path(), "views/index.html", "<html></html>");
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert_eq!(output.status.code(), Some(1));
    let err = text(&output.stderr);
    assert!(
        err.contains("error: icon_art: `icon-art.svg` doesn't exist"),
        "{err}"
    );
}

#[test]
fn fr60_paths_that_climb_out_of_the_sprout_are_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "sprout.toml",
        &MANIFEST
            .replace("views/index.html", "../outside.html")
            .replace("icon.svg", "/etc/passwd"),
    );
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    let err = text(&output.stderr);
    assert!(
        err.contains("`../outside.html` must be a path inside the sprout's folder"),
        "{err}"
    );
    assert!(
        err.contains("`/etc/passwd` must be a path inside the sprout's folder"),
        "{err}"
    );
}

#[test]
fn fr60_manifest_errors_are_printed_with_their_paths_and_a_sidecar_not_built_is_a_warning() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "sprout.toml",
        "id = \"acme.hello\"\nname = \"Hello\"\nversion = \"0.1.0\"\napi = \"^0.7\"\nlicence = \"MIT\"\n[sidecar]\ncommand = \"bin/side\"\n",
    );
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert_eq!(output.status.code(), Some(1));
    let err = text(&output.stderr);
    assert!(
        err.contains("error: licence: unknown key `licence`. Did you mean `license`?"),
        "{err}"
    );
    assert!(
        err.contains("error: manifest: missing required key `license`"),
        "{err}"
    );
    assert_eq!(text(&output.stdout), "invalid: 2 errors, 0 warnings\n");

    write(
        dir.path(),
        "sprout.toml",
        "id = \"acme.hello\"\nname = \"Hello\"\nversion = \"0.1.0\"\napi = \"^0.7\"\nlicense = \"MIT\"\n[sidecar]\ncommand = \"bin/side\"\n",
    );
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert!(output.status.success());
    assert!(
        text(&output.stderr).contains("warning: sidecar.command: `bin/side` doesn't exist yet")
    );
    assert!(text(&output.stdout).contains("(1 warning)"));
}

#[test]
fn fr60_a_folder_without_a_manifest_says_so() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = sprout(&["validate", dir.path().to_str().expect("utf8")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains("couldn't read"),
        "{}",
        text(&output.stderr)
    );
}
