//! No test can sign with a key of this machine: `.cargo/config.toml` keeps a machine's
//! git settings from reaching what cargo runs. Here a home directory asks for a signature
//! and names a stand-in signer, and the signer must never be asked.

use core::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{self, Command};

fn git(repo: &Path, home: &Path, args: &[&str]) -> Result<bool, Box<dyn Error>> {
    Ok(Command::new("git")
        .current_dir(repo)
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .args(args)
        .output()?
        .status
        .success())
}

fn commit_in_a_home_that_asks_for_signing(root: &Path) -> Result<(bool, bool), Box<dyn Error>> {
    let repo = root.join("repo");
    fs::create_dir_all(&repo)?;
    let asked = root.join("asked");
    let signer = root.join("signer");
    fs::write(
        &signer,
        format!("#!/bin/sh\necho asked >> '{}'\nexit 1\n", asked.display()),
    )?;
    fs::set_permissions(&signer, fs::Permissions::from_mode(0o755))?;
    fs::write(
        root.join(".gitconfig"),
        format!(
            "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = {}\n",
            signer.display()
        ),
    )?;
    if !git(&repo, root, &["init", "--quiet"])? {
        return Err("git init failed".into());
    }
    let committed = git(
        &repo,
        root,
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@invalid",
            "commit",
            "--quiet",
            "--allow-empty",
            "--message",
            "a commit",
        ],
    )?;
    Ok((committed, asked.exists()))
}

#[test]
fn a_test_never_asks_for_a_signature() {
    let root = std::env::temp_dir().join(format!("signing-{}", process::id()));
    fs::create_dir_all(&root).expect("a temporary folder");
    let outcome = commit_in_a_home_that_asks_for_signing(&root).expect("git runs");
    fs::remove_dir_all(&root).expect("the folder goes");
    let (committed, asked) = outcome;
    assert!(!asked, "the signer was asked");
    assert!(committed, "the commit failed");
}
