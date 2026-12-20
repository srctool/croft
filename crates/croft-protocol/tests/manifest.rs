// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! FR-60: manifests validate with clear messages. Valid fixtures and the repository's sample
//! sprouts pass; each invalid fixture states, in `# expect-error:` and `# expect-warning:`
//! lines, the diagnostics it must produce, as `path | part of the message`.

use std::path::PathBuf;

use croft_protocol::manifest::{Report, Severity, validate_toml};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures(kind: &str) -> Vec<(String, String)> {
    let dir = repo().join("tests/fixtures/manifests").join(kind);
    let mut out: Vec<_> = std::fs::read_dir(&dir)
        .expect("fixtures folder")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .map(|path| {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            (name, std::fs::read_to_string(&path).expect("read"))
        })
        .collect();
    out.sort();
    out
}

/// `(severity, path, fragment)` for every `# expect-…` line.
fn expectations(text: &str) -> Vec<(Severity, String, String)> {
    text.lines()
        .filter_map(|line| {
            let (severity, rest) = if let Some(rest) = line.strip_prefix("# expect-error: ") {
                (Severity::Error, rest)
            } else {
                (Severity::Warning, line.strip_prefix("# expect-warning: ")?)
            };
            let (path, fragment) = rest.split_once(" | ")?;
            Some((severity, path.trim().to_owned(), fragment.trim().to_owned()))
        })
        .collect()
}

fn show(report: &Report) -> String {
    report
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn fr60_valid_fixtures_have_no_errors() {
    let valid = fixtures("valid");
    assert!(valid.len() >= 3);
    for (name, text) in valid {
        let (report, value) = validate_toml(&text);
        assert!(
            report.is_valid(),
            "{name} should validate:\n{}",
            show(&report)
        );
        assert!(value.is_some(), "{name}");
        // A valid fixture only has the warnings it announces.
        let expected = expectations(&text);
        assert_eq!(
            report.warnings().count(),
            expected
                .iter()
                .filter(|(severity, ..)| *severity == Severity::Warning)
                .count(),
            "{name}:\n{}",
            show(&report)
        );
    }
}

#[test]
fn fr60_the_samples_in_the_repository_validate() {
    let sprouts = repo().join("sprouts");
    let mut checked = 0;
    for entry in std::fs::read_dir(&sprouts)
        .expect("sprouts folder")
        .filter_map(Result::ok)
    {
        let manifest = entry.path().join("sprout.toml");
        if !manifest.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&manifest).expect("read");
        let (report, _) = validate_toml(&text);
        assert!(
            report.is_valid(),
            "{}:\n{}",
            manifest.display(),
            show(&report)
        );
        assert_eq!(
            report.warnings().count(),
            0,
            "{}:\n{}",
            manifest.display(),
            show(&report)
        );
        checked += 1;
    }
    assert!(checked >= 2, "expected the sample sprouts, found {checked}");
}

#[test]
fn fr60_every_invalid_fixture_fails_with_the_messages_it_expects() {
    let invalid = fixtures("invalid");
    assert!(invalid.len() >= 15, "{} invalid fixtures", invalid.len());
    for (name, text) in invalid {
        let (report, _) = validate_toml(&text);
        assert!(!report.is_valid(), "{name} should be invalid");
        let expected = expectations(&text);
        assert!(!expected.is_empty(), "{name} states no expectations");
        for (severity, path, fragment) in &expected {
            assert!(
                report.diagnostics.iter().any(|d| d.severity == *severity
                    && &d.path == path
                    && d.message.contains(fragment.as_str())),
                "{name}: no {severity:?} at `{path}` containing {fragment:?}. Got:\n{}",
                show(&report)
            );
        }
        // Nothing else is reported: every error is one the fixture means to show.
        let unexpected: Vec<_> = report
            .errors()
            .filter(|d| {
                !expected.iter().any(|(_, path, fragment)| {
                    &d.path == path && d.message.contains(fragment.as_str())
                })
            })
            .collect();
        assert!(
            unexpected.is_empty(),
            "{name}: unexpected errors {unexpected:?}"
        );
    }
}

#[test]
fn fr60_messages_say_where_and_what_to_change() {
    let text = "id = \"acme.bad\"\nname = \"Bad\"\nversion = \"0.1.0\"\napi = \"^0.6\"\nlicence = \"MIT\"\n";
    let (report, _) = validate_toml(text);
    let rendered = show(&report);
    assert!(
        rendered.contains("error: licence: unknown key `licence`. Did you mean `license`?"),
        "{rendered}"
    );
    assert!(
        rendered.contains("error: manifest: missing required key `license`"),
        "{rendered}"
    );
}

#[test]
fn fr60_output_is_stable_and_errors_come_before_warnings() {
    let (first, _) = validate_toml(
        &std::fs::read_to_string(
            repo().join("tests/fixtures/manifests/valid/wide-permissions.toml"),
        )
        .expect("read"),
    );
    let (second, _) = validate_toml(
        &std::fs::read_to_string(
            repo().join("tests/fixtures/manifests/valid/wide-permissions.toml"),
        )
        .expect("read"),
    );
    assert_eq!(first, second);
    let (report, _) = validate_toml(
        &std::fs::read_to_string(repo().join("tests/fixtures/manifests/invalid/needs-cycle.toml"))
            .expect("read"),
    );
    let severities: Vec<_> = report.diagnostics.iter().map(|d| d.severity).collect();
    let mut sorted = severities.clone();
    sorted.sort();
    assert_eq!(severities, sorted);
}

#[test]
fn fr60_a_sprout_without_parts_has_the_implicit_part_main() {
    let text = "id = \"acme.ok\"\nname = \"Ok\"\nversion = \"0.1.0\"\napi = \"^0.6\"\nlicense = \"MIT\"\n[[contributes.commands]]\nid = \"ok.run\"\npart = \"other\"\ntitle = \"Run\"\n";
    let (report, _) = validate_toml(text);
    let rendered = show(&report);
    assert!(
        rendered
            .contains("contributes.commands[0].part: there is no part `other`. Declared: `main`"),
        "{rendered}"
    );
}

#[test]
fn fr60_system_open_is_flagged_as_wide_and_direct_access_is_known() {
    let text = "id = \"acme.ok\"\nname = \"Ok\"\nversion = \"0.1.0\"\napi = \"^0.6\"\nlicense = \"MIT\"\n[[parts]]\nid = \"main\"\npermissions = { fs = { read = [\"project\"], direct = [\"project\"] }, system = { open = true } }\n";
    let (report, _) = validate_toml(text);
    let rendered = show(&report);
    assert!(
        rendered.contains("parts[0].permissions.system.open: opens files"),
        "{rendered}"
    );
    assert!(!rendered.contains("error"), "{rendered}");
}

#[test]
fn fr28_an_extension_names_the_interface_it_extends_and_a_sprout_cannot() {
    let head = "id = \"acme.flutter\"\nname = \"Flutter\"\nversion = \"0.1.0\"\napi = \"^0.6\"\nlicense = \"MIT\"\n";
    let (ok, _) = validate_toml(&format!(
        "{head}kind = \"extension\"\nextends = \"srctool.tend/language@1\"\n"
    ));
    assert!(ok.is_valid(), "{}", show(&ok));
    let (missing, _) = validate_toml(&format!("{head}kind = \"extension\"\n"));
    assert!(show(&missing).contains("extends: an extension says which interface"));
    let (wrong, _) = validate_toml(&format!("{head}extends = \"srctool.tend/language@1\"\n"));
    assert!(show(&wrong).contains("only `kind = \"extension\"` can extend"));
}

/// One row per rule of the 0.6.0 additions: `(what, permissions or settings TOML, error path)`;
/// an empty path means the manifest must be accepted.
#[test]
fn fr60_process_storage_and_settings_buttons_accept_and_reject_each_rule() {
    let rows: &[(&str, &str, &str)] = &[
        (
            "process storage next to a named program",
            "permissions = { process = [\"storage\", \"git\"] }",
            "",
        ),
        (
            "process storage alone",
            "permissions = { process = [\"storage\"] }",
            "",
        ),
        (
            "process must be a list of names",
            "permissions = { process = \"storage\" }",
            "parts[0].permissions.process",
        ),
        (
            "a button with its keys and a status",
            "[[contributes.commands]]\nid = \"t.run\"\npart = \"main\"\ntitle = \"Run\"\n\
             [[contributes.settings]]\nkind = \"button\"\nid = \"b\"\npart = \"main\"\nlabel = \"Go\"\ncommand = \"t.run\"\nstatus = \"s\"",
            "",
        ),
        (
            "a button without a label",
            "[[contributes.commands]]\nid = \"t.run\"\npart = \"main\"\ntitle = \"Run\"\n\
             [[contributes.settings]]\nkind = \"button\"\nid = \"b\"\npart = \"main\"\ncommand = \"t.run\"",
            "contributes.settings[0]",
        ),
        (
            "a button naming no declared command",
            "[[contributes.settings]]\nkind = \"button\"\nid = \"b\"\npart = \"main\"\nlabel = \"Go\"\ncommand = \"t.run\"",
            "contributes.settings[0].command",
        ),
        (
            "a button whose status isn't text",
            "[[contributes.commands]]\nid = \"t.run\"\npart = \"main\"\ntitle = \"Run\"\n\
             [[contributes.settings]]\nkind = \"button\"\nid = \"b\"\npart = \"main\"\nlabel = \"Go\"\ncommand = \"t.run\"\nstatus = 3",
            "contributes.settings[0].status",
        ),
        (
            "another kind needs no button keys",
            "[[contributes.settings]]\nkind = \"toggle\"\nid = \"b\"\npart = \"main\"",
            "",
        ),
    ];
    for (what, extra, error_at) in rows {
        // `permissions` belongs on the part; tables go after it.
        let (part_line, tables) = if extra.starts_with("permissions") {
            (*extra, "")
        } else {
            ("", *extra)
        };
        let text = format!(
            "id = \"acme.t\"\nname = \"T\"\nversion = \"0.1.0\"\napi = \"^0.6\"\nlicense = \"MIT\"\n\
             [[parts]]\nid = \"main\"\n{part_line}\n{tables}\n"
        );
        let (report, _) = validate_toml(&text);
        if error_at.is_empty() {
            assert!(report.is_valid(), "{what}:\n{}", show(&report));
        } else {
            assert!(
                report
                    .diagnostics
                    .iter()
                    .any(|d| d.severity == Severity::Error && d.path.starts_with(error_at)),
                "{what}: no error at {error_at}:\n{}",
                show(&report)
            );
        }
    }
}
