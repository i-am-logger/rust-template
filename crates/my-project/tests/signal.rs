//! A test signals only what it holds (D5): through `signal_in`, a process in the
//! test's own cgroup is signalled, one that has ended is refused, and a cgroup
//! beside the test's, or above it, is not within it; through `signal_child`, its
//! own child is sent any signal until it has been waited on, and refused after,
//! even when another process has taken its number.

#[path = "support/signal.rs"]
mod signal;

use rustix::process::{Pid, Signal};
use signal::{Refused, signal_child, signal_in, within};
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::{env, fs, io};

/// Set in the copy of a test that runs in a PID namespace of its own.
const INSIDE: &str = "SIGNAL_TEST_INSIDE_ITS_OWN_PID_NAMESPACE";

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

/// Whether this is the copy of test `name` that runs in a PID namespace of its own,
/// as root of a user namespace of its own, so it may say which number the next
/// process takes. Outside, it runs that copy, asserts it passed, and says no.
fn inside_own_pid_namespace(name: &str) -> bool {
    if env::var_os(INSIDE).is_some() {
        return true;
    }
    let status = env::current_exe().and_then(|this| {
        Command::new("unshare")
            .args([
                "--user",
                "--map-root-user",
                "--pid",
                "--fork",
                "--kill-child",
            ])
            .args(["--mount", "--mount-proc"])
            .arg(this)
            .args(["--exact", name, "--nocapture", "--test-threads=1"])
            .env(INSIDE, "1")
            .status()
    });
    assert!(
        status.as_ref().is_ok_and(ExitStatus::success),
        "{name} in a PID namespace of its own: {status:?}"
    );
    false
}

#[test]
fn a_child_it_holds_is_sent_any_signal() {
    let mut child = waiting_child().expect("cat starts");
    signal_child(&mut child, Signal::TERM).expect("the child is held");
    let ended = child.wait().expect("the child is waited on");
    assert_eq!(ended.signal(), Some(Signal::TERM.as_raw()));
}

#[test]
fn a_child_waited_on_is_refused_and_the_process_that_took_its_number_lives() {
    if !inside_own_pid_namespace(
        "a_child_waited_on_is_refused_and_the_process_that_took_its_number_lives",
    ) {
        return;
    }
    let mut child = waiting_child().expect("cat starts");
    let pid = pid_of(&child).expect("a child has a pid");
    drop(child.stdin.take());
    let ended = child.wait().expect("the child is waited on");
    assert!(ended.success(), "cat ends cleanly once its stdin closes");
    let before = pid.as_raw_pid().saturating_sub(1);
    fs::write("/proc/sys/kernel/ns_last_pid", before.to_string()).expect("the next number");
    let mut other = waiting_child().expect("another cat starts");
    assert_eq!(
        pid_of(&other),
        Some(pid),
        "the other process took the number"
    );
    let refused = signal_child(&mut child, Signal::KILL);
    drop(other.stdin.take());
    let lived = other.wait().expect("the other is waited on");
    assert!(matches!(refused, Err(Refused::Gone)), "{refused:?}");
    assert!(
        lived.success(),
        "the process that took the number was signalled: {lived:?}"
    );
}
