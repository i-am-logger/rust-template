//! No test can sign with a key of this machine: `.cargo/config.toml` keeps a machine's
//! git settings from reaching what cargo runs, and names a signer that always refuses. So
//! a home directory or a repository that asks for a signature fails loudly, and the only
//! way to a signer is a test's own `git -c gpg.program=...`, in its own line. Every signer
//! here is a stand-in that records being asked.

use core::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{self, Command};

const COMMIT: [&str; 7] = [
    "-c",
    "user.name=test",
    "-c",
    "user.email=test@invalid",
    "commit",
    "--quiet",
    "--allow-empty",
];

/// A folder for one test, with a repository, a stand-in signer and a `gpg` of the same
/// kind, first on the `PATH` it gives to git.
struct Bench {
    root: PathBuf,
    repo: PathBuf,
    signer: PathBuf,
    path: String,
}

impl Bench {
    fn new(name: &str) -> Result<Self, Box<dyn Error>> {
        let root = std::env::temp_dir().join(format!("signing-{name}-{}", process::id()));
        let repo = root.join("repo");
        let bin = root.join("bin");
        fs::create_dir_all(&repo)?;
        fs::create_dir_all(&bin)?;
        let signer = root.join("signer");
        let script = format!(
            "#!/bin/sh\necho asked >> '{}'\nexit 1\n",
            root.join("asked").display()
        );
        for place in [signer.clone(), bin.join("gpg")] {
            fs::write(&place, &script)?;
            fs::set_permissions(&place, fs::Permissions::from_mode(0o755))?;
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH")?);
        let bench = Self {
            root,
            repo,
            signer,
            path,
        };
        if !bench.git(&["init", "--quiet"])? {
            return Err("git init failed".into());
        }
        Ok(bench)
    }

    fn git(&self, args: &[&str]) -> Result<bool, Box<dyn Error>> {
        Ok(Command::new("git")
            .current_dir(&self.repo)
            .env("HOME", &self.root)
            .env("PATH", &self.path)
            .env_remove("XDG_CONFIG_HOME")
            .args(args)
            .output()?
            .status
            .success())
    }

    fn commit(&self, extra: &[&str]) -> Result<bool, Box<dyn Error>> {
        let mut args = COMMIT.to_vec();
        args.extend_from_slice(extra);
        args.extend_from_slice(&["--message", "a commit"]);
        self.git(&args)
    }

    fn asked(&self) -> bool {
        self.root.join("asked").exists()
    }

    fn signer(&self) -> String {
        self.signer.display().to_string()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _: Option<()> = fs::remove_dir_all(&self.root).ok();
    }
}

#[test]
fn a_home_that_asks_for_a_signature_asks_nobody() {
    let bench = Bench::new("home").expect("a bench");
    fs::write(
        bench.root.join(".gitconfig"),
        format!(
            "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = {}\n",
            bench.signer()
        ),
    )
    .expect("a home's config");
    assert!(bench.commit(&[]).expect("git runs"), "the commit failed");
    assert!(!bench.asked(), "the signer was asked");
}

#[test]
fn a_repository_that_asks_for_a_signature_fails_and_asks_nobody() {
    let bench = Bench::new("repo").expect("a bench");
    let signer = bench.signer();
    let set = [
        ["config", "commit.gpgsign", "true"],
        ["config", "gpg.program", signer.as_str()],
    ];
    for args in &set {
        assert!(bench.git(args).expect("git runs"), "git config");
    }
    assert!(!bench.commit(&[]).expect("git runs"), "the commit passed");
    assert!(!bench.asked(), "the signer was asked");
}

#[test]
fn a_commit_that_asks_for_a_signature_fails_and_asks_nobody() {
    let bench = Bench::new("flag").expect("a bench");
    assert!(
        !bench.commit(&["-S"]).expect("git runs"),
        "the commit passed"
    );
    assert!(!bench.asked(), "the signer was asked");
}

#[test]
fn a_test_reaches_a_signer_only_by_naming_it_in_its_own_line() {
    let bench = Bench::new("named").expect("a bench");
    let program = format!("gpg.program={}", bench.signer());
    let mut args = vec!["-c", program.as_str()];
    args.extend_from_slice(&COMMIT);
    args.extend_from_slice(&["-S", "--message", "a commit"]);
    assert!(!bench.git(&args).expect("git runs"), "the stand-in refuses");
    assert!(bench.asked(), "the signer named in the line was not asked");
}
