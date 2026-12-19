// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Resources and openers (FR-43, ADR-67): which sprouts can open a resource, in what order, and
//! which one the user chose as the default. Pure rules; `api::openers` does the opening.
//!
//! An opener names what it opens with `patterns` (globs on the file name, such as `*.png`) and
//! how well with `rank` (higher first). The manifest schema lets other keys pass, so these two
//! are read here without a schema change.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::atomic;

/// One sprout's opener that matches a resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub sprout: String,
    /// The id the manifest declares; `opener` when it declares none.
    pub opener: String,
    pub view: Option<String>,
    /// The hand-off grants write as well as read.
    pub edit: bool,
    pub rank: i64,
}

/// Matches `name` against a glob of `*` and `?`, ignoring case.
#[must_use]
pub fn glob(pattern: &str, name: &str) -> bool {
    fn go(p: &[char], n: &[char]) -> bool {
        match p.split_first() {
            None => n.is_empty(),
            Some(('*', rest)) => (0..=n.len()).any(|skip| go(rest, &n[skip..])),
            Some(('?', rest)) => n.split_first().is_some_and(|(_, tail)| go(rest, tail)),
            Some((c, rest)) => n
                .split_first()
                .is_some_and(|(first, tail)| first == c && go(rest, tail)),
        }
    }
    let lower = |text: &str| text.to_lowercase().chars().collect::<Vec<_>>();
    go(&lower(pattern), &lower(name))
}

/// The openers of one sprout (its `contributes.openers`) that match `name`.
#[must_use]
pub fn matching(sprout: &str, openers: &Value, name: &str) -> Vec<Candidate> {
    openers
        .as_array()
        .into_iter()
        .flatten()
        .filter(|opener| {
            opener
                .get("patterns")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|pattern| glob(pattern, name))
        })
        .map(|opener| {
            let text = |key: &str| opener.get(key).and_then(Value::as_str).map(str::to_owned);
            Candidate {
                sprout: sprout.to_owned(),
                opener: text("id").unwrap_or_else(|| "opener".to_owned()),
                view: text("view"),
                edit: opener.get("access").and_then(Value::as_str) == Some("edit"),
                rank: opener.get("rank").and_then(Value::as_i64).unwrap_or(0),
            }
        })
        .collect()
}

/// The key a default is kept under: the file's extension with its dot, in lower case. A file
/// without one has no default.
#[must_use]
pub fn kind_of(name: &str) -> Option<String> {
    name.rsplit_once('.')
        .filter(|(stem, ext)| !stem.is_empty() && !ext.is_empty())
        .map(|(_, ext)| format!(".{}", ext.to_lowercase()))
}

/// Puts the sprout the caller prefers first, then the user's default for this kind, then the
/// better rank, then the sprout id so the order never depends on how sprouts were listed.
pub fn order(candidates: &mut [Candidate], prefer: Option<&str>, default: Option<&str>) {
    candidates.sort_by(|a, b| {
        let key = |c: &Candidate| {
            (
                prefer != Some(c.sprout.as_str()),
                default != Some(c.sprout.as_str()),
                -c.rank,
                c.sprout.clone(),
                c.opener.clone(),
            )
        };
        key(a).cmp(&key(b))
    });
}

/// Whether the first two candidates are different sprouts of the same standing, so the user
/// should say which one wins (FR-43).
#[must_use]
pub fn is_tie(candidates: &[Candidate], prefer: Option<&str>, default: Option<&str>) -> bool {
    let [first, second, ..] = candidates else {
        return false;
    };
    let standing = |c: &Candidate| {
        (
            prefer == Some(c.sprout.as_str()),
            default == Some(c.sprout.as_str()),
            c.rank,
        )
    };
    first.sprout != second.sprout && standing(first) == standing(second)
}

/// The user's chosen opener per kind of file, kept in `openers.toml` in the data folder.
pub struct Defaults {
    file: std::path::PathBuf,
}

impl Defaults {
    #[must_use]
    pub fn new(data: &Path) -> Self {
        Self {
            file: data.join("openers.toml"),
        }
    }

    fn read(&self) -> BTreeMap<String, String> {
        let Ok(text) = fs::read_to_string(&self.file) else {
            return BTreeMap::new();
        };
        text.parse::<toml_edit::DocumentMut>()
            .ok()
            .and_then(|doc| {
                doc.get("defaults")
                    .and_then(toml_edit::Item::as_table)
                    .map(|table| {
                        table
                            .iter()
                            .filter_map(|(kind, sprout)| {
                                Some((kind.to_owned(), sprout.as_str()?.to_owned()))
                            })
                            .collect()
                    })
            })
            .unwrap_or_default()
    }

    /// The sprout chosen for `kind`, per field (`field`'s own choice).
    #[must_use]
    pub fn get(&self, field: &str, kind: &str) -> Option<String> {
        self.read().remove(&format!("{field}{kind}"))
    }

    /// # Errors
    ///
    /// When the file can't be written.
    pub fn set(&self, field: &str, kind: &str, sprout: &str) -> std::io::Result<()> {
        let mut all = self.read();
        all.insert(format!("{field}{kind}"), sprout.to_owned());
        let mut doc = toml_edit::DocumentMut::new();
        let mut table = toml_edit::Table::new();
        for (key, value) in all {
            table.insert(&key, toml_edit::value(value));
        }
        doc.insert("defaults", toml_edit::Item::Table(table));
        atomic::write(&self.file, doc.to_string().as_bytes())
    }
}

/// Whether opening `name` in the OS's default app could run code (`.command`, `.app`, `.bat`,
/// `.desktop`…). The broker decides with the same list; this is for the picker's wording.
#[must_use]
pub fn runs_code(name: &str) -> bool {
    kind_of(name.trim_end_matches(['.', ' '])).is_some_and(|kind| {
        [
            ".command", ".app", ".bat", ".cmd", ".exe", ".msi", ".sh", ".ps1", ".desktop", ".jar",
            ".scr", ".com", ".lnk", ".vbs", ".js", ".py", ".pl", ".rb",
        ]
        .contains(&kind.as_str())
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn fr_43_globs_match_a_file_name_without_regard_to_case() {
        assert!(glob("*.png", "Photo.PNG"));
        assert!(glob("*.jp?g", "a.jpeg"));
        assert!(!glob("*.jp?g", "a.jpg"));
        assert!(!glob("*.png", "a.png.txt"));
        assert!(glob("readme*", "README.md"));
    }

    #[test]
    fn fr_43_an_opener_matches_by_its_patterns_and_reads_its_keys() {
        let openers = json!([
            { "part": "main", "id": "image", "view": "viewer", "access": "edit", "rank": 5, "patterns": ["*.png", "*.gif"] },
            { "part": "main", "patterns": ["*.md"] },
            { "part": "main", "id": "none" }
        ]);
        let found = matching("acme.bloom", &openers, "a.png");
        assert_eq!(
            found,
            [Candidate {
                sprout: "acme.bloom".into(),
                opener: "image".into(),
                view: Some("viewer".into()),
                edit: true,
                rank: 5
            }]
        );
        assert_eq!(matching("acme.bloom", &openers, "a.md")[0].opener, "opener");
        assert!(matching("acme.bloom", &openers, "a.txt").is_empty());
    }

    fn c(sprout: &str, rank: i64) -> Candidate {
        Candidate {
            sprout: sprout.into(),
            opener: "o".into(),
            view: None,
            edit: false,
            rank,
        }
    }

    #[test]
    fn fr_43_order_is_preference_then_default_then_rank_then_id() {
        let mut all = vec![c("b", 1), c("a", 1), c("z", 9), c("m", 1)];
        order(&mut all, None, None);
        assert_eq!(
            all.iter().map(|c| &c.sprout[..]).collect::<Vec<_>>(),
            ["z", "a", "b", "m"]
        );
        order(&mut all, None, Some("m"));
        assert_eq!(all[0].sprout, "m");
        order(&mut all, Some("b"), Some("m"));
        assert_eq!(
            all.iter().map(|c| &c.sprout[..]).collect::<Vec<_>>()[..2],
            ["b", "m"]
        );
    }

    #[test]
    fn fr_43_only_two_different_sprouts_of_the_same_standing_are_a_tie() {
        let mut all = vec![c("a", 1), c("b", 1)];
        order(&mut all, None, None);
        assert!(is_tie(&all, None, None));
        assert!(!is_tie(&all, Some("a"), None));
        assert!(!is_tie(&all, None, Some("b")));
        let mut ranked = vec![c("a", 1), c("b", 2)];
        order(&mut ranked, None, None);
        assert!(!is_tie(&ranked, None, None));
        assert!(!is_tie(&[c("a", 1)], None, None));
    }

    #[test]
    fn fr_43_a_default_is_kept_per_field_and_kind() {
        let dir = tempfile::tempdir().unwrap();
        let defaults = Defaults::new(dir.path());
        assert_eq!(defaults.get("f1", ".png"), None);
        defaults.set("f1", ".png", "acme.bloom").unwrap();
        defaults.set("f1", ".md", "acme.tend").unwrap();
        assert_eq!(defaults.get("f1", ".png").as_deref(), Some("acme.bloom"));
        assert_eq!(defaults.get("f1", ".md").as_deref(), Some("acme.tend"));
        assert_eq!(defaults.get("f2", ".png"), None);
        assert_eq!(kind_of("A.PNG").as_deref(), Some(".png"));
        assert_eq!(kind_of(".hidden"), None);
        assert_eq!(kind_of("noext"), None);
    }

    #[test]
    fn fr_43_types_that_run_code_are_known_by_name() {
        assert!(runs_code("setup.command"));
        assert!(runs_code("Evil.BAT."));
        assert!(!runs_code("photo.png"));
    }
}
