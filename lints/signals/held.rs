//! The twin of `ancestry.rs` and `pidfile.rs` (D5): a test that signals only the
//! child it holds, through `Child::kill`, which sends nothing once the child has
//! been waited on; before that, the child holds its number even after it ends, so
//! the number names nothing else. clippy passes it, and it passes.

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};

/// SIGKILL's number, as an exit status reports it.
const SIGKILL: i32 = 9;

#[test]
fn the_child_it_holds_is_killed() {
    let mut child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("cat starts");
    child.kill().expect("the child is held");
    let ended = child.wait().expect("the child is waited on");
    assert_eq!(ended.signal(), Some(SIGKILL));
}
