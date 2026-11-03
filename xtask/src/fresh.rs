//! `cargo xtask fresh-tests`: the workspace's tests in a copy of exactly the
//! files git tracks or would add, built in a target folder of their own.
//!
//! cargo-mutants tests each mutant in such a copy against the whole workspace
//! (`test_workspace` in .cargo/mutants.toml), while its baseline run tests only
//! the mutated crates. A test that fails in the copy for a reason outside the
//! code -- an artifact another command builds, a git-ignored file -- then fails
//! with every mutant, and each counts as caught. Run before cargo-mutants,
//! this makes such a failure red instead.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, ensure};

use crate::workspace::{Workspace, exclusive, git_files};

pub(crate) fn run() -> Result<ExitCode> {
    let ws = Workspace::load()?;
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .map_or_else(|| ws.root.join("target"), |t| ws.root.join(t));
    let base = target.join("fresh-tests");
    let _lock = exclusive(&base, "cargo xtask fresh-tests")?;
    let work = base.join("work");

    let files = git_files(&ws.root)?;
    // Positive control: a listing without the workspace manifest would copy a
    // tree no test can run in, and its failure would say nothing.
    ensure!(
        files.iter().any(|f| f == Path::new("Cargo.toml")),
        "git lists no Cargo.toml under {}: nothing to copy",
        ws.root.display()
    );
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    for f in &files {
        let to = work.join(f);
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::copy(ws.root.join(f), &to).with_context(|| format!("copying {}", f.display()))?;
    }

    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["nextest", "run", "--workspace"])
        .current_dir(&work)
        .env("CARGO_TARGET_DIR", base.join("target"))
        .env("PROPTEST_CASES", "256")
        .env("PROPTEST_RNG_SEED", "1")
        .status()
        .context("running cargo nextest in the copy")?;
    if status.success() {
        eprintln!(
            "ok    the workspace's tests pass in a fresh copy of {} files",
            files.len()
        );
        Ok(ExitCode::SUCCESS)
    } else {
        eprintln!(
            "xtask fresh-tests: the workspace's tests fail in a fresh copy of the tracked tree, \
             where cargo-mutants tests every mutant: a mutant's failure there would prove nothing"
        );
        Ok(ExitCode::FAILURE)
    }
}
