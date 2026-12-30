// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The permission broker (FR-41, FR-42): one table row per rule of Security and Permissions.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use croft_core::broker::{Access, Answer, Broker, Check, Context, Reason, Request, Target};
use croft_core::paths::Paths;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Expect {
    Allow,
    Deny(Reason),
    Ask,
}
use Expect::{Allow, Ask, Deny};

/// Makes `/opt/data` absolute: Windows needs a drive for that.
const DRIVE: &str = if cfg!(windows) { "C:" } else { "" };

fn everything() -> Value {
    json!({
        "fs": { "read": ["project", "storage", format!("{DRIVE}/opt/data")], "write": ["storage"], "direct": ["project"] },
        "system": { "open": true },
        "process": ["git", "bash", "storage"],
        "network": ["api.github.com"],
        "secrets": ["github-token"],
        "clipboard": ["read"],
        "terminal": true
    })
}

fn context<'a>(permissions: &'a [Value], project: Option<&'a str>) -> Context<'a> {
    Context {
        sprout: "test.sprout",
        field: "home",
        project,
        permissions,
    }
}

fn outcome(broker: &Broker, context: &Context<'_>, request: &Request) -> Expect {
    match broker.check(context, request) {
        Check::Allowed => Allow,
        Check::Denied(denial) => Deny(denial.reason),
        Check::Waiting { .. } => Ask,
    }
}

fn read(target: Target) -> Request {
    Request::Fs(Access::Read, target)
}
fn write(target: Target) -> Request {
    Request::Fs(Access::Write, target)
}
fn path(text: &str) -> Target {
    Target::Path(PathBuf::from(format!("{DRIVE}{text}")))
}
fn run(program: &str) -> Request {
    Request::Process(program.into())
}
fn net(host: &str) -> Request {
    Request::Network(host.into())
}
fn open(name: &str, executable: bool) -> Request {
    Request::SystemOpen {
        name: name.into(),
        executable,
    }
}

#[test]
fn fr_41_every_permission_has_a_row() {
    let declared = [everything()];
    let none: [Value; 0] = [];
    let user_approved = [json!({ "network": ["user-approved"] })];
    let only_git = [json!({ "process": ["git"] })];
    let any_host = [json!({ "network": ["*"] })];
    let undeclared = Deny(Reason::Undeclared);
    let untrusted = Deny(Reason::Untrusted);
    // (what is declared, project trusted, request, expected)
    let rows: Vec<(&[Value], bool, Request, Expect)> = vec![
        (&declared, false, read(Target::Project), Allow),
        (&none, true, read(Target::Project), undeclared),
        (&declared, true, write(Target::Project), undeclared),
        (&declared, false, read(Target::Storage), Allow),
        (&declared, false, write(Target::Storage), Allow),
        (&declared, false, read(path("/opt/data/a.txt")), Allow),
        (&declared, false, read(path("/opt/other/a.txt")), undeclared),
        (
            &declared,
            false,
            read(path("/opt/data/../secret")),
            undeclared,
        ),
        (&declared, false, write(path("/opt/data/a.txt")), undeclared),
        (&declared, false, Request::FsDirect, Allow),
        (&none, true, Request::FsDirect, undeclared),
        (&declared, true, Request::ProcessStorage, Allow),
        (&declared, false, Request::ProcessStorage, untrusted),
        (&none, true, Request::ProcessStorage, undeclared),
        (&only_git, true, Request::ProcessStorage, undeclared),
        (&declared, true, run("git"), Allow),
        (&declared, false, run("git"), untrusted),
        (&declared, true, run("cargo"), Ask),
        (&declared, true, run("bash"), Allow),
        (&declared, true, run("python3"), undeclared),
        (&declared, true, run("/tmp/git"), Ask),
        (&none, true, run("git"), undeclared),
        (&declared, true, Request::Terminal, Allow),
        (&declared, false, Request::Terminal, untrusted),
        (&none, true, Request::Terminal, undeclared),
        (&declared, false, net("api.github.com"), Allow),
        (&declared, false, net("API.GitHub.com"), Allow),
        (&declared, false, net("evil.example"), undeclared),
        (&declared, false, net("localhost"), undeclared),
        (&user_approved, false, net("api.example.com"), Ask),
        (&user_approved, false, net("localhost"), Allow),
        (&user_approved, false, net("127.0.0.1"), Allow),
        (&any_host, false, net("anything.example"), Allow),
        (&none, true, net("api.github.com"), undeclared),
        (
            &declared,
            false,
            Request::Secret("github-token".into()),
            Allow,
        ),
        (
            &declared,
            false,
            Request::Secret("other".into()),
            undeclared,
        ),
        (&declared, false, Request::ClipboardRead, Allow),
        (&declared, false, Request::ClipboardWrite, undeclared),
        (&declared, true, open("clip.mp4", false), Ask),
        (&declared, true, open("run.command", false), Ask),
        (&none, true, open("clip.mp4", false), undeclared),
    ];
    for (row, (permissions, trusted, request, expected)) in rows.into_iter().enumerate() {
        let temp = tempfile::tempdir().unwrap();
        let broker = Broker::new(Paths::under(temp.path()));
        broker.set_trusted("p1", trusted).unwrap();
        let got = outcome(&broker, &context(permissions, Some("p1")), &request);
        assert_eq!(got, expected, "row {row}: {request:?}");
    }
}

#[test]
fn fr_42_a_project_is_untrusted_until_trusted_and_none_is_never_trusted() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::under(temp.path());
    let broker = Broker::new(paths.clone());
    let declared = [everything()];
    assert!(!broker.is_trusted("p1"));
    broker.set_trusted("p1", true).unwrap();
    assert!(Broker::new(paths).is_trusted("p1"));
    assert_eq!(
        outcome(&broker, &context(&declared, None), &run("git")),
        Deny(Reason::Untrusted)
    );
    broker.set_trusted("p1", false).unwrap();
    assert!(!broker.is_trusted("p1"));
}

/// Asks, answers, and returns whether the waiting call went through.
fn answer(broker: &Broker, context: &Context<'_>, request: &Request, with: Answer) -> bool {
    match broker.check(context, request) {
        Check::Waiting { prompt, mut reply } => {
            assert!(broker.answer(prompt.id, with).unwrap());
            reply.try_recv().unwrap().is_ok()
        }
        other => panic!("expected a prompt, got {other:?}"),
    }
}

#[test]
fn fr_42_once_session_always_and_no() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::under(temp.path());
    let declared = [json!({ "network": ["user-approved"] })];
    let broker = Broker::new(paths.clone());
    let p1 = context(&declared, Some("p1"));
    let p2 = context(&declared, Some("p2"));

    assert!(!answer(&broker, &p1, &net("a.example"), Answer::No));
    assert!(answer(&broker, &p1, &net("a.example"), Answer::Once));
    assert_eq!(outcome(&broker, &p1, &net("a.example")), Ask);

    assert!(answer(&broker, &p1, &net("b.example"), Answer::Session));
    assert_eq!(outcome(&broker, &p1, &net("b.example")), Allow);

    assert!(answer(&broker, &p1, &net("c.example"), Answer::Always));
    assert_eq!(outcome(&broker, &p1, &net("c.example")), Allow);
    // Per host per project.
    assert_eq!(outcome(&broker, &p2, &net("c.example")), Ask);

    // After a restart only "always" is left.
    let again = Broker::new(paths);
    assert_eq!(outcome(&again, &p1, &net("b.example")), Ask);
    assert_eq!(outcome(&again, &p1, &net("c.example")), Allow);
}

#[test]
fn fr_42_executable_types_ask_again_even_after_always() {
    let temp = tempfile::tempdir().unwrap();
    let broker = Broker::new(Paths::under(temp.path()));
    let declared = [everything()];
    let p1 = context(&declared, Some("p1"));
    assert!(answer(&broker, &p1, &open("a.mp4", false), Answer::Always));
    assert_eq!(outcome(&broker, &p1, &open("b.mp4", false)), Allow);
    for risky in [
        open("x.command", false),
        open("X.BAT", false),
        open("tool", true),
    ] {
        assert!(answer(&broker, &p1, &risky, Answer::Always));
        assert_eq!(outcome(&broker, &p1, &risky), Ask, "{risky:?}");
    }
}

#[test]
fn fr_42_a_grant_can_be_revoked_and_uninstall_forgets_it() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::under(temp.path());
    fs::create_dir_all(paths.data()).unwrap();
    fs::write(paths.trust_file(), "[pinned_keys]\n\"a.b\" = \"KEY\"\n").unwrap();
    let broker = Broker::new(paths.clone());
    let declared = [json!({ "network": ["user-approved"] })];
    let p1 = context(&declared, Some("p1"));
    assert!(answer(&broker, &p1, &net("a.example"), Answer::Always));
    assert!(answer(&broker, &p1, &net("b.example"), Answer::Always));
    assert_eq!(broker.grants().unwrap().len(), 2);

    broker
        .revoke("test.sprout", "p1", "network:a.example")
        .unwrap();
    assert_eq!(outcome(&broker, &p1, &net("a.example")), Ask);
    broker.forget_sprout("test.sprout").unwrap();
    assert!(broker.grants().unwrap().is_empty());
    assert_eq!(outcome(&broker, &p1, &net("b.example")), Ask);
    // The pinned signing keys in the same file are untouched.
    let text = fs::read_to_string(paths.trust_file()).unwrap();
    assert!(text.contains("\"a.b\" = \"KEY\""), "{text}");
}

#[test]
fn fr_41_a_denied_call_is_logged_without_its_content() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::under(temp.path());
    let broker = Broker::new(paths.clone());
    let none: [Value; 0] = [];
    let p1 = context(&none, Some("p1"));
    let Check::Denied(denial) = broker.check(&p1, &read(path("/home/me/diary.txt"))) else {
        panic!("expected a denial");
    };
    assert_eq!(denial.code(), -32000);
    broker.check(&p1, &open("payroll.xlsx", false));
    broker.check(&p1, &net("api.github.com"));
    let log = fs::read_to_string(paths.logs().join("audit.log")).unwrap();
    assert_eq!(log.lines().count(), 3, "{log}");
    let first: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    assert_eq!(first["sprout"], "test.sprout");
    assert_eq!(first["permission"], "fs.read");
    assert_eq!(first["outcome"], "denied-undeclared");
    assert!(log.contains("api.github.com"));
    assert!(!log.contains("diary") && !log.contains("payroll"), "{log}");
}

#[test]
fn fr_42_an_unanswered_prompt_that_is_cancelled_denies_the_call() {
    let temp = tempfile::tempdir().unwrap();
    let broker = Broker::new(Paths::under(temp.path()));
    let declared = [json!({ "network": ["user-approved"] })];
    let Check::Waiting { prompt, mut reply } =
        broker.check(&context(&declared, Some("p1")), &net("a.example"))
    else {
        panic!("expected a prompt");
    };
    broker.cancel(prompt.id);
    assert!(reply.try_recv().is_err());
    assert!(!broker.answer(prompt.id, Answer::Always).unwrap());
    assert!(broker.grants().unwrap().is_empty());
}

#[test]
fn fr_41_whole_computer_access_needs_the_declaration_and_the_users_yes_and_can_be_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    let broker = Broker::new(paths);
    let reads = [json!({ "fs": { "read": ["computer"] } })];
    let nothing: [Value; 0] = [];
    let folder = || Request::ProjectsOpen(PathBuf::from(format!("{DRIVE}/Volumes/Music")));
    let ctx = |p| context(p, None);
    // Declared but not yet accepted: a folder asks, and no file call goes through.
    assert_eq!(outcome(&broker, &ctx(&reads), &folder()), Ask);
    assert_eq!(
        outcome(&broker, &ctx(&reads), &read(Target::Project)),
        Deny(Reason::Undeclared)
    );
    // Accepted at install: any folder opens with no question, and the files read; nothing writes.
    broker.allow_computer("test.sprout").unwrap();
    assert_eq!(outcome(&broker, &ctx(&reads), &folder()), Allow);
    assert_eq!(
        outcome(&broker, &ctx(&reads), &read(Target::Project)),
        Allow
    );
    assert_eq!(
        outcome(&broker, &ctx(&reads), &write(Target::Project)),
        Deny(Reason::Undeclared)
    );
    // Accepted but not declared (an older version, or another manifest): nothing changes.
    assert_eq!(outcome(&broker, &ctx(&nothing), &folder()), Ask);
    // Another sprout never gets it.
    let other = Context {
        sprout: "test.other",
        ..ctx(&reads)
    };
    assert_eq!(outcome(&broker, &other, &folder()), Ask);
    // Settings takes it back: the question returns.
    broker
        .revoke("test.sprout", "", croft_core::broker::COMPUTER)
        .unwrap();
    assert_eq!(outcome(&broker, &ctx(&reads), &folder()), Ask);
    assert_eq!(
        outcome(&broker, &ctx(&reads), &read(Target::Project)),
        Deny(Reason::Undeclared)
    );
}

#[test]
fn fr_41_whole_computer_write_lets_a_sprout_change_files_it_opened() {
    let dir = tempfile::tempdir().unwrap();
    let broker = Broker::new(Paths::under(dir.path()));
    let both = [json!({ "fs": { "read": ["computer"], "write": ["computer"] } })];
    assert_eq!(
        outcome(&broker, &context(&both, None), &write(Target::Project)),
        Deny(Reason::Undeclared)
    );
    broker.allow_computer("test.sprout").unwrap();
    assert_eq!(
        outcome(&broker, &context(&both, None), &write(Target::Project)),
        Allow
    );
}
