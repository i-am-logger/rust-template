//! What this repository's check list declares, where a change to it would go
//! unseen until a commit.

use std::fs;
use std::path::Path;

/// The scans of added lines. Each builds nothing and reads only the diff from the
/// nearest commit that passed, so each runs on every edit, before a commit is made,
/// rather than only once one is.
const SCANS: [&str; 3] = ["ban-suppressions", "signal-targets", "units-collected"];

#[test]
fn each_scan_of_added_lines_runs_before_a_commit_on_the_diff_since_the_last_pass() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../releasable.toml");
    let text = fs::read_to_string(&path).expect("the check list");
    let list: toml::Table = text.parse().expect("the check list is TOML");
    let checks = list
        .get("watch")
        .and_then(|watch| watch.get("check"))
        .and_then(toml::Value::as_array)
        .expect("its checks");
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
