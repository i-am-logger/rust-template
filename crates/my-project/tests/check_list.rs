//! What this repository's check list declares, where a change to it would go
//! unseen until a commit.

use std::fs;
use std::path::Path;

/// The scans of added lines. Each builds nothing and reads only the diff from the
/// nearest commit that passed, so each runs on every edit, before a commit is made,
/// rather than only once one is.
const SCANS: [&str; 3] = ["ban-suppressions", "signal-targets", "units-collected"];

/// The repository's root, from this crate's folder.
fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The checks of releasable.toml's `[watch]`, or why they cannot be read.
fn checks() -> Result<Vec<toml::Value>, String> {
    let text = fs::read_to_string(root().join("releasable.toml"))
        .map_err(|error| format!("releasable.toml: {error}"))?;
    let mut list: toml::Table = text
        .parse()
        .map_err(|error| format!("releasable.toml is not TOML: {error}"))?;
    match list
        .remove("watch")
        .and_then(|watch| watch.get("check").cloned())
    {
        Some(toml::Value::Array(checks)) => Ok(checks),
        _ => Err("releasable.toml has no [[watch.check]]".to_owned()),
    }
}

/// What starts a project's tests.
const TEST_RUNS: [&str; 2] = ["cargo test", "cargo nextest run"];

/// The runner every test binary of a test run goes through: `accountable contain test`
/// makes each one a run of its own, in its memory bound and signal scope.
const CONTAINED: &str = "accountable contain test -- ";

/// Each line of `script` that starts a test run other than through `accountable contain
/// test`, or a mutation run other than through `accountable contain mutants`, leaving out
/// a line `echo` prints.
fn uncontained(script: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in script.lines() {
        if line.trim_start().starts_with("echo ") {
            continue;
        }
        for run in TEST_RUNS {
            for (at, _) in line.match_indices(run) {
                let ends = line
                    .get(at..)
                    .and_then(|from| from.strip_prefix(run))
                    .is_some_and(|after| after.is_empty() || after.starts_with([' ', '"']));
                let contained = line
                    .get(..at)
                    .is_some_and(|before| before.ends_with(CONTAINED));
                if ends && !contained {
                    found.push(line.trim().to_owned());
                }
            }
        }
        for (at, _) in line.match_indices("cargo mutants") {
            let listed = line
                .get(at..)
                .is_some_and(|from| from.starts_with("cargo mutants --list"));
            if !listed {
                found.push(line.trim().to_owned());
            }
        }
        if line.contains(".cargo/contained-mutants") {
            found.push(line.trim().to_owned());
        }
    }
    found
}

/// Each path a check names in `paths` that names nothing in the repository: releasable
/// refuses the whole check list for one, and the watch then judges no commit.
#[test]
fn every_path_a_check_reads_is_in_the_repository() {
    let mut missing = Vec::new();
    for check in checks().expect("the check list") {
        let name = check
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        let paths = check.get("paths").and_then(toml::Value::as_array);
        for path in paths.into_iter().flatten().filter_map(toml::Value::as_str) {
            if !root().join(path).exists() {
                missing.push(format!("{name}: {path}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "a check reads a path that matches no file:\n{}",
        missing.join("\n")
    );
}

#[test]
fn every_test_run_and_mutation_run_goes_through_the_runners_accountable_ships() {
    let mut found = Vec::new();
    for check in checks().expect("the check list") {
        let name = check
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        let command = check
            .get("command")
            .and_then(toml::Value::as_str)
            .unwrap_or("");
        found.extend(
            uncontained(command)
                .into_iter()
                .map(|line| format!("{name}: {line}")),
        );
    }
    let properties =
        fs::read_to_string(root().join(".cargo/properties")).expect(".cargo/properties");
    found.extend(
        uncontained(&properties)
            .into_iter()
            .map(|line| format!(".cargo/properties: {line}")),
    );
    assert!(
        found.is_empty(),
        "a test run outside `{CONTAINED}<command>`, or a mutation run outside `accountable contain mutants`:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_test_run_outside_the_runner_is_found_and_one_through_it_is_not() {
    for line in [
        "cargo test --doc",
        "PROPTEST_CASES=1 cargo nextest run --workspace",
        "(cd \"$c\" && .cargo/contain-test --all cargo test --quiet)",
        "cargo mutants --workspace --in-diff d",
        "PROPTEST_CASES=1 .cargo/contained-mutants --workspace",
    ] {
        assert_eq!(uncontained(line).len(), 1, "{line}");
    }
    for line in [
        "PROPTEST_CASES=1 accountable contain test -- cargo nextest run --workspace",
        "(cd \"$c\" && X=1 accountable contain test -- cargo test --quiet)",
        "accountable contain mutants --workspace --in-diff d",
        "mutants=$(cargo mutants --list --workspace)",
        "echo \"reproduce: cargo nextest run --workspace\" >&2",
        "cargo testing-tool",
    ] {
        assert_eq!(uncontained(line), Vec::<String>::new(), "{line}");
    }
}

#[test]
fn each_scan_of_added_lines_runs_before_a_commit_on_the_diff_since_the_last_pass() {
    let checks = checks().expect("the check list");
    for name in SCANS {
        let check = checks
            .iter()
            .find(|check| check.get("name").and_then(toml::Value::as_str) == Some(name))
            .unwrap_or_else(|| panic!("no check {name}"));
        assert_eq!(
            check.get("tier"),
            None,
            "{name} runs only once a commit is made"
        );
        assert_eq!(
            check.get("base").and_then(toml::Value::as_str),
            Some("passed"),
            "{name} reads the diff since the nearest commit that passed"
        );
    }
}
