// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The worktrees of the repository a project's folder belongs to (`projects.worktrees`, #275).
//!
//! A linked worktree's `.git` is a file pointing at `<main>/.git/worktrees/<name>`, outside the
//! project, so a sprout can't read it with `fs`. The host reads it here and gives back only the
//! folders, the branches and the commits: never a path inside the git directory.

use std::fs;
use std::path::{Path, PathBuf};

/// One worktree of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// The worktree's folder.
    pub root: PathBuf,
    /// The branch it has checked out, without `refs/heads/`; `None` when the head is detached.
    pub branch: Option<String>,
    /// The commit at its head; `None` on a branch with no commit yet.
    pub head: Option<String>,
    /// Whether this is the worktree the question was asked from.
    pub current: bool,
}

/// `canonicalize` without the `\\?\` prefix Windows adds: it is not a path a sprout or a
/// `file://` address can use, and the same folder must always spell the same.
fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let real = fs::canonicalize(path)?;
    let text = real.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(plain) if !plain.starts_with("UNC") => Ok(PathBuf::from(plain)),
        _ => Ok(real),
    }
}

/// The worktrees of the repository `root` is in, the main one first. Empty when `root` isn't in a
/// git repository; a folder that can't be read is left out, never an error.
#[must_use]
pub fn list(root: &Path) -> Vec<Worktree> {
    let Ok(root) = canonical(root) else {
        return Vec::new();
    };
    let Some((git_dir, common)) = directories(&root) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, PathBuf)> = Vec::new();
    // The main worktree is the folder that holds `.git`; a bare repository or a submodule has none.
    if common.file_name().is_some_and(|n| n == ".git")
        && let Some(main) = common.parent()
    {
        found.push((main.to_path_buf(), common.clone()));
    }
    if let Ok(entries) = fs::read_dir(common.join("worktrees")) {
        let mut linked: Vec<PathBuf> = entries.filter_map(|e| Some(e.ok()?.path())).collect();
        linked.sort();
        for dir in linked {
            let Ok(pointer) = fs::read_to_string(dir.join("gitdir")) else {
                continue;
            };
            let Some(folder) = Path::new(pointer.trim()).parent() else {
                continue;
            };
            // A worktree whose folder is gone is waiting to be pruned: it isn't one to switch to.
            if let Ok(folder) = canonical(folder) {
                found.push((folder, dir));
            }
        }
    }
    let mut worktrees: Vec<Worktree> = found
        .into_iter()
        .map(|(folder, dir)| head_of(&common, &dir, folder, &root))
        .collect();
    if !worktrees.iter().any(|w| w.current) {
        worktrees.push(head_of(&common, &git_dir, root.clone(), &root));
    }
    worktrees
}

/// The git directory of `root` and the one it shares with its other worktrees.
fn directories(root: &Path) -> Option<(PathBuf, PathBuf)> {
    let dot = root.join(".git");
    let git_dir = if dot.is_dir() {
        dot
    } else {
        let pointer = fs::read_to_string(&dot).ok()?;
        let target = Path::new(pointer.trim().strip_prefix("gitdir:")?.trim());
        canonical(&if target.is_absolute() {
            target.to_path_buf()
        } else {
            root.join(target)
        })
        .ok()?
    };
    let common = match fs::read_to_string(git_dir.join("commondir")) {
        Ok(text) => {
            let text = text.trim();
            let path = Path::new(text);
            canonical(&if path.is_absolute() {
                path.to_path_buf()
            } else {
                git_dir.join(path)
            })
            .ok()?
        }
        Err(_) => git_dir.clone(),
    };
    Some((git_dir, common))
}

fn head_of(common: &Path, dir: &Path, folder: PathBuf, asked: &Path) -> Worktree {
    let text = fs::read_to_string(dir.join("HEAD")).unwrap_or_default();
    let text = text.trim();
    let (branch, head) = match text.strip_prefix("ref:") {
        Some(reference) => {
            let reference = reference.trim();
            let branch = reference
                .strip_prefix("refs/heads/")
                .unwrap_or(reference)
                .to_owned();
            (Some(branch), resolve(common, dir, reference))
        }
        None => (None, (!text.is_empty()).then(|| text.to_owned())),
    };
    let current = folder == asked;
    Worktree {
        root: folder,
        branch,
        head,
        current,
    }
}

/// The commit a reference points to: a loose file, else the packed list.
fn resolve(common: &Path, dir: &Path, reference: &str) -> Option<String> {
    for base in [dir, common] {
        if let Ok(text) = fs::read_to_string(base.join(reference)) {
            let text = text.trim();
            if !text.is_empty() {
                return Some(text.to_owned());
            }
        }
    }
    let packed = fs::read_to_string(common.join("packed-refs")).ok()?;
    packed.lines().find_map(|line| {
        let (sha, name) = line.split_once(' ')?;
        (name == reference && !sha.starts_with(['#', '^'])).then(|| sha.to_owned())
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    /// A repository on `main` with a linked worktree on `feature` (and another detached).
    fn repository(base: &Path) -> (PathBuf, PathBuf, PathBuf) {
        let main = canonical(base).unwrap().join("main");
        let feature = main.parent().unwrap().join("feature");
        let loose = main.parent().unwrap().join("loose");
        let git = main.join(".git");
        fs::create_dir_all(git.join("refs/heads")).unwrap();
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(git.join("refs/heads/main"), format!("{A}\n")).unwrap();
        // `feature` is only in the packed list.
        fs::write(
            git.join("packed-refs"),
            format!("# pack-refs\n{B} refs/heads/feature\n^{A}\n"),
        )
        .unwrap();
        for (name, folder, head) in [
            ("feature", &feature, "ref: refs/heads/feature\n".to_owned()),
            ("loose", &loose, format!("{B}\n")),
        ] {
            let meta = git.join("worktrees").join(name);
            fs::create_dir_all(&meta).unwrap();
            fs::create_dir_all(folder).unwrap();
            fs::write(meta.join("HEAD"), head).unwrap();
            fs::write(meta.join("commondir"), "../..\n").unwrap();
            fs::write(
                meta.join("gitdir"),
                format!("{}\n", folder.join(".git").display()),
            )
            .unwrap();
            fs::write(folder.join(".git"), format!("gitdir: {}\n", meta.display())).unwrap();
        }
        (main, feature, loose)
    }

    #[test]
    fn fr_26_a_linked_worktree_lists_its_siblings_and_marks_itself() {
        let dir = tempfile::tempdir().unwrap();
        let (main, feature, loose) = repository(dir.path());
        let list = list(&feature);
        let roots: Vec<_> = list.iter().map(|w| w.root.clone()).collect();
        assert_eq!(roots, vec![main, feature, loose]);
        let marks: Vec<_> = list.iter().map(|w| w.current).collect();
        assert_eq!(marks, [false, true, false]);
        assert_eq!(list[0].branch.as_deref(), Some("main"));
        assert_eq!(list[0].head.as_deref(), Some(A));
        // A branch found only in the packed list.
        assert_eq!(list[1].branch.as_deref(), Some("feature"));
        assert_eq!(list[1].head.as_deref(), Some(B));
        // A detached head has a commit and no branch.
        assert_eq!(list[2].branch, None);
        assert_eq!(list[2].head.as_deref(), Some(B));
    }

    #[test]
    fn fr_26_the_main_worktree_answers_the_same_list() {
        let dir = tempfile::tempdir().unwrap();
        let (main, _, _) = repository(dir.path());
        let list = list(&main);
        assert_eq!(list.len(), 3);
        assert!(list[0].current && !list[1].current && !list[2].current);
    }

    #[test]
    fn fr_26_a_worktree_whose_folder_is_gone_is_not_listed() {
        let dir = tempfile::tempdir().unwrap();
        let (main, _, loose) = repository(dir.path());
        fs::remove_dir_all(loose).unwrap();
        assert_eq!(list(&main).len(), 2);
    }

    #[test]
    fn fr_26_a_branch_with_no_commit_has_no_head() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        let list = list(&root);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].branch.as_deref(), Some("main"));
        assert_eq!(list[0].head, None);
    }

    #[test]
    fn fr_26_a_folder_outside_a_repository_has_no_worktrees() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list(dir.path()).is_empty());
        assert!(list(&dir.path().join("missing")).is_empty());
    }
}
