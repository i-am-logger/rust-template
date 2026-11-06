//! The one way a test signals a process other than through `Child::kill` (D5): a
//! process inside the test's own cgroup, or its own `Child` not yet waited on, with
//! any signal. The process is held by a pidfd from the first step, and the signal
//! goes through it, so a number reused meanwhile cannot be hit, and a process outside
//! the test, its parent included, is refused before anything is sent. Every other way
//! to signal a process by its number is refused by clippy.

use core::{error, fmt};
use rustix::io::Errno;
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use std::os::fd::OwnedFd;
use std::process::Child;
use std::{fs, io};

/// Why a signal was not sent.
#[derive(Debug)]
pub(crate) enum Refused {
    /// The process has ended, or never was: its number may name another by now.
    Gone,
    /// The process runs outside the test's own cgroup.
    Outside {
        /// The process's cgroup.
        its: String,
        /// The test's own cgroup.
        ours: String,
    },
    /// A cgroup, or the process, could not be read.
    Unread(io::Error),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gone => f.write_str("the process has ended"),
            Self::Outside { its, ours } => {
                write!(
                    f,
                    "the process runs in {its}, outside the test's cgroup {ours}"
                )
            }
            Self::Unread(error) => write!(f, "a cgroup could not be read: {error}"),
        }
    }
}

impl error::Error for Refused {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        if let Self::Unread(error) = self {
            Some(error)
        } else {
            None
        }
    }
}

/// Sends `signal` to `pid` once the process is confirmed inside the test's own
/// cgroup, or under it.
///
/// # Errors
///
/// [`Refused::Gone`] when the process has ended, [`Refused::Outside`] when it runs
/// outside the test's cgroup, and [`Refused::Unread`] when a cgroup cannot be read.
pub(crate) fn signal_in(pid: Pid, signal: Signal) -> Result<(), Refused> {
    let held = pidfd_open(pid, PidfdFlags::empty()).map_err(refused)?;
    let its = cgroup_of(&format!("/proc/{}/cgroup", pid.as_raw_pid()))?;
    let ours = cgroup_of("/proc/self/cgroup")?;
    // While the held process lives its number names it, so the cgroup read above is
    // its own. If it ended before the read, the number may name another process by
    // then, and the read can only refuse wrongly: the signal goes through the pidfd,
    // which still names the ended process, and reaches nothing. That holds only
    // because nothing read here outlives the send. Whatever keeps a read for later
    // (a cgroup, a start time) must first show the process alive after the read: a
    // pidfd that is not yet readable, as it turns readable when its process ends.
    if !within(&its, &ours) {
        return Err(Refused::Outside { its, ours });
    }
    send(&held, signal)
}

/// Sends `signal` to `child`, the test's own, while it has not been waited on.
///
/// Until then its number is its own, even once it has ended, as only its owner
/// reaps it. A process that sets `SIGCHLD` to `SIG_IGN` or `SA_NOCLDWAIT`, or that
/// waits for any child, reaps it behind std's back, and then neither this guard nor
/// `Child::kill`'s holds: a process holding a test's children does neither.
///
/// # Errors
///
/// [`Refused::Gone`] when the child has been waited on, or has ended, and
/// [`Refused::Unread`] when its status, or a pidfd on it, cannot be had.
pub(crate) fn signal_child(child: &mut Child, signal: Signal) -> Result<(), Refused> {
    #[expect(
        clippy::disallowed_methods,
        reason = "D5: one read of whether the child has been waited on, not a poll; once it has, std answers from the status it kept, with no system call"
    )]
    let status = child.try_wait();
    if status.map_err(Refused::Unread)?.is_some() {
        return Err(Refused::Gone);
    }
    let pid = i32::try_from(child.id())
        .ok()
        .and_then(Pid::from_raw)
        .ok_or(Refused::Gone)?;
    let held = pidfd_open(pid, PidfdFlags::empty()).map_err(refused)?;
    send(&held, signal)
}

/// Sends `signal` through the pidfd `held`: what it names, or nothing once that
/// has ended.
fn send(held: &OwnedFd, signal: Signal) -> Result<(), Refused> {
    #[expect(
        clippy::disallowed_methods,
        reason = "D5: the one signal through a pidfd, sent once its process is confirmed the test's own"
    )]
    let sent = pidfd_send_signal(held, signal);
    sent.map_err(refused)
}

/// Whether the cgroup `its` is `ours`, or one under it.
pub(crate) fn within(its: &str, ours: &str) -> bool {
    its.strip_prefix(ours)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/') || ours.ends_with('/'))
}

/// The cgroup v2 path in a `/proc/<pid>/cgroup` file.
fn cgroup_of(path: &str) -> Result<String, Refused> {
    let read = fs::read_to_string(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Refused::Gone
        } else {
            Refused::Unread(error)
        }
    })?;
    read.lines()
        .find_map(|line| line.strip_prefix("0::"))
        .map(str::to_owned)
        .ok_or_else(|| Refused::Unread(io::Error::other(format!("{path} names no cgroup v2 path"))))
}

fn refused(error: Errno) -> Refused {
    if error == Errno::SRCH {
        Refused::Gone
    } else {
        Refused::Unread(error.into())
    }
}
