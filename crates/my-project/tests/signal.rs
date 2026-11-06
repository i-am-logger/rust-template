//! A test signals only what it holds (D5): through `signal_in`, a process in the
//! test's own cgroup is signalled, one that has ended is refused, and a cgroup
//! beside the test's, or above it, is not within it.

#[path = "support/signal.rs"]
mod signal;

use rustix::process::{Pid, Signal};
use signal::{Refused, signal_in, within};
use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Child, Command, Stdio};

/// A child that waits for its stdin to close, so it ends with the test however
/// the test ends, and only a signal ends it sooner.
fn waiting_child() -> io::Result<Child> {
    Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
}

/// The child's pid, which is neither 0 nor past an `i32`.
fn pid_of(child: &Child) -> Option<Pid> {
    i32::try_from(child.id()).ok().and_then(Pid::from_raw)
}

#[test]
fn a_process_in_the_tests_cgroup_is_signalled() {
    let mut child = waiting_child().expect("cat starts");
    let pid = pid_of(&child).expect("a child has a pid");
    signal_in(pid, Signal::TERM).expect("the child runs in the test's cgroup");
    let ended = child.wait().expect("the child is waited on");
    assert_eq!(ended.signal(), Some(Signal::TERM.as_raw()));
}

#[test]
fn a_process_that_has_ended_is_refused() {
    let mut child = waiting_child().expect("cat starts");
    let pid = pid_of(&child).expect("a child has a pid");
    drop(child.stdin.take());
    let ended = child.wait().expect("the child is waited on");
    assert!(ended.success(), "cat ends cleanly once its stdin closes");
    assert!(matches!(signal_in(pid, Signal::TERM), Err(Refused::Gone)));
}

#[test]
fn only_the_cgroup_itself_and_those_under_it_are_within() {
    assert!(within("/runs.slice/test.scope", "/runs.slice/test.scope"));
    assert!(within(
        "/runs.slice/test.scope/child",
        "/runs.slice/test.scope"
    ));
    assert!(within("/runs.slice", "/"));
    assert!(!within("/runs.slice/test.scope2", "/runs.slice/test.scope"));
    assert!(!within("/runs.slice", "/runs.slice/test.scope"));
    assert!(!within(
        "/user.slice/user@1000.service/init.scope",
        "/runs.slice/test.scope"
    ));
}
