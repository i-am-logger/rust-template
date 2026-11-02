//! `cargo xtask docs`: documents are claims about the tree, so they are
//! checked against it.
//!
//! * every relative Markdown link resolves;
//! * every repository path named in backticks exists;
//!
//!   both against the files git tracks or would add (tracked, and untracked
//!   but not ignored), so a checkout's verdict is a clean clone's: an
//!   ignored file, such as a release worktree under `.claude/`, is absent;
//! * every `compile_fail` case under `tests/ui/fail` has its passing twin
//!   under `tests/ui/pass` and its pinned `.stderr`, and every twin its case;
//! * CLAUDE.md is exactly at its byte budget: it is loaded into every agent
//!   session whole, so it may only shrink, and a raise is its own commit.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::report::Report;
use crate::workspace::{Workspace, files_under, read_toml};

const GATE: &str = "docs";

/// Top-level names a backticked path must start with to be checked as one.
const PATH_ROOTS: &[&str] = &[
    "crates/", "xtask/", "docs/", "nix/", ".github/", ".cargo/", ".claude/", "tests/",
];
const ROOT_FILES: &[&str] = &[
    "Cargo.toml",
    "layers.toml",
    "budgets.toml",
    "clippy.toml",
    "devenv.nix",
    "CLAUDE.md",
    "README.md",
    "CONTRIBUTING.md",
    "MEASUREMENTS.md",
    "release-plz.toml",
];

#[derive(Debug, Deserialize)]
struct DocBudgets {
    docs: Docs,
}

#[derive(Debug, Deserialize)]
struct Docs {
    claude_md_bytes: usize,
}

/// Relative link targets in Markdown text: `](target)` that is not a URL or
/// an in-page anchor. Returns each target with its anchor stripped.
fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        rest = &rest[i + 2..];
        let Some(end) = rest.find(')') else { break };
        let target = rest[..end].split_whitespace().next().unwrap_or("");
        let is_external =
            target.contains("://") || target.starts_with("mailto:") || target.starts_with('#');
        let path = target.split('#').next().unwrap_or("");
        if !is_external && !path.is_empty() {
            out.push(path.to_string());
        }
    }
    out
}

/// Repository paths named in backticks.
fn named_paths(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(|s| s.split(':').next().unwrap_or(s).trim_end_matches('/'))
        .filter(|s| !s.contains(['<', '*', '{', ' ', '$']))
        .filter(|s| {
            PATH_ROOTS
                .iter()
                .any(|r| s.starts_with(r.trim_end_matches('/')) && s.contains('/'))
                || ROOT_FILES.contains(s)
        })
        .map(str::to_string)
        .collect()
}

pub(crate) fn run(ws: &Workspace, r: &mut Report) -> Result<()> {
    control()?;
    let docs = ws.files(&["md"])?;
    // Pinned third-party sources are quoted, not ours: their links point
    // into their own repositories.
    let pinned = ws.root.join("docs/research/sources");
    let present = present(&ws.root)?;
    let holds = |p: &Path| {
        p.strip_prefix(&ws.root)
            .ok()
            .and_then(lexical)
            .is_some_and(|p| present.contains(&p))
    };
    for doc in docs.iter().filter(|d| !d.starts_with(&pinned)) {
        let text = fs::read_to_string(doc)?;
        let dir = doc.parent().unwrap_or(&ws.root);
        for t in link_targets(&text) {
            if !holds(&dir.join(&t)) {
                r.fail(
                    GATE,
                    ws.rel(doc).to_string(),
                    format!("links to `{t}`, which does not exist"),
                );
            }
        }
        for p in named_paths(&text) {
            if !holds(&ws.root.join(&p)) {
                r.fail(
                    GATE,
                    ws.rel(doc).to_string(),
                    format!("names `{p}`, which does not exist"),
                );
            }
        }
    }
    let cases = twins(ws, r)?;
    claude_md(ws, r)?;
    r.checked(
        GATE,
        format!("{} documents, {cases} compile_fail cases", docs.len()),
    );
    Ok(())
}

/// Every file and folder a clean clone would hold, with the files git would
/// add: `git ls-files` of the cached and the untracked, not ignored, files,
/// less those deleted from the working tree, and every folder above one.
fn present(root: &Path) -> Result<BTreeSet<PathBuf>> {
    let list = |extra: &[&str]| -> Result<Vec<PathBuf>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["ls-files", "-z"])
            .args(extra)
            .output()
            .context("running git ls-files")?;
        ensure!(
            out.status.success(),
            "git ls-files in {}: {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
        out.stdout
            .split(|b| *b == 0)
            .filter(|f| !f.is_empty())
            .map(|f| {
                std::str::from_utf8(f)
                    .map(PathBuf::from)
                    .context("a path git lists is not UTF-8")
            })
            .collect()
    };
    let deleted: BTreeSet<PathBuf> = list(&["--deleted"])?.into_iter().collect();
    let mut present = BTreeSet::new();
    for file in list(&["--cached", "--others", "--exclude-standard"])? {
        if deleted.contains(&file) {
            continue;
        }
        for p in file.ancestors().filter(|p| !p.as_os_str().is_empty()) {
            present.insert(p.to_path_buf());
        }
    }
    Ok(present)
}

/// `p` with `.` and `..` resolved without touching the filesystem, or `None`
/// where `..` climbs out of the root.
fn lexical(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            Component::Normal(s) => out.push(s),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

fn twins(ws: &Workspace, r: &mut Report) -> Result<usize> {
    let mut cases = 0;
    for m in &ws.members {
        let ui = m.dir().join("tests/ui");
        let fail: Vec<PathBuf> = files_under(&ui.join("fail"), &["rs"]).unwrap_or_default();
        let pass: Vec<PathBuf> = files_under(&ui.join("pass"), &["rs"]).unwrap_or_default();
        for f in &fail {
            cases += 1;
            let twin = ui.join("pass").join(f.file_name().unwrap_or_default());
            if !twin.exists() {
                r.fail(GATE, ws.rel(f).to_string(), "has no passing twin in tests/ui/pass: it could be failing for an unrelated reason");
            }
            if !f.with_extension("stderr").exists() {
                r.fail(
                    GATE,
                    ws.rel(f).to_string(),
                    "has no pinned .stderr: the error it must fail with is not stated",
                );
            }
        }
        for p in &pass {
            if !ui
                .join("fail")
                .join(p.file_name().unwrap_or_default())
                .exists()
            {
                r.fail(
                    GATE,
                    ws.rel(p).to_string(),
                    "is a twin with no compile_fail case",
                );
            }
        }
    }
    Ok(cases)
}

fn claude_md(ws: &Workspace, r: &mut Report) -> Result<()> {
    let path = ws.root.join("CLAUDE.md");
    let Ok(text) = fs::read(&path) else {
        return Ok(());
    };
    let budget = read_toml::<DocBudgets>(&ws.root.join("budgets.toml"))
        .context("budgets.toml needs [docs] claude_md_bytes")?
        .docs
        .claude_md_bytes;
    let got = text.len();
    if got > budget {
        r.fail(GATE, "CLAUDE.md", format!(
            "is {got} bytes, over its budget of {budget}: it is loaded into every session whole -- move records to docs/, or raise the budget in a commit of its own that says why"
        ));
    } else if got < budget {
        r.fail(
            GATE,
            "CLAUDE.md",
            format!("shrank to {got} bytes: lower [docs] claude_md_bytes from {budget} to {got}"),
        );
    }
    Ok(())
}

/// The positive control: a broken link and a missing named path must be seen.
fn control() -> Result<()> {
    let text = "see [x](no/such/file.md) and `crates/no-such-crate/src/lib.rs`.";
    anyhow::ensure!(
        link_targets(text) == ["no/such/file.md"],
        "positive control failed: link scanner"
    );
    anyhow::ensure!(
        named_paths(text) == ["crates/no-such-crate/src/lib.rs"],
        "positive control failed: path scanner"
    );
    anyhow::ensure!(
        !Path::new("crates/no-such-crate/src/lib.rs").exists(),
        "positive control fixture exists"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_skip_urls_and_anchors() {
        assert_eq!(
            link_targets("[a](https://x.y) [b](#top) [c](d.md#sec)"),
            ["d.md"]
        );
    }

    #[test]
    fn named_paths_skip_placeholders_and_code() {
        assert_eq!(
            named_paths("`crates/<name>/src` `cargo xtask` `layers.toml` `docs/a.md:12`"),
            ["layers.toml", "docs/a.md"]
        );
    }

    #[test]
    fn lexical_resolves_dots_and_refuses_to_leave_the_root() {
        assert_eq!(
            lexical(Path::new("docs/./x/../a.md")),
            Some(PathBuf::from("docs/a.md"))
        );
        assert_eq!(lexical(Path::new("../outside.md")), None);
    }

    #[test]
    fn present_is_what_a_clean_clone_holds_with_what_git_would_add() {
        let root = std::env::temp_dir().join(format!("xtask-present-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs")).unwrap();
        let git = |args: &[&str]| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .output()
                .unwrap()
                .status
                .success();
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q"]);
        fs::write(root.join(".gitignore"), "ignored.md\n").unwrap();
        fs::write(root.join("docs/tracked.md"), "").unwrap();
        fs::write(root.join("docs/gone.md"), "").unwrap();
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "t"]);
        fs::remove_file(root.join("docs/gone.md")).unwrap();
        fs::write(root.join("untracked.md"), "").unwrap();
        fs::write(root.join("ignored.md"), "").unwrap();
        let p = present(&root);
        fs::remove_dir_all(&root).unwrap();
        let p = p.unwrap();
        let has = |s: &str| p.contains(Path::new(s));
        assert_eq!(
            [
                has("docs/tracked.md"),
                has("docs"),
                has("untracked.md"),
                has("ignored.md"),
                has("docs/gone.md")
            ],
            [true, true, true, false, false]
        );
    }
}
