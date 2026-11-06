//! The one other read of a parent D5 allows: after `PR_SET_PDEATHSIG`, a process
//! reads its parent and compares it with `parent`, the pid its spawner gave it, since
//! a parent that ended before the request sends nothing. The expect covers that read alone, so
//! a parent read that way and then signalled is refused all the same, at the line
//! marked `// banned`. Nothing here runs; the check only builds it.

use rustix::io::Errno;
use rustix::process::{Pid, Signal, getppid, kill_process, set_parent_process_death_signal};

pub fn end_with(parent: Pid) -> rustix::io::Result<()> {
    set_parent_process_death_signal(Some(Signal::TERM))?;
    #[expect(
        clippy::disallowed_methods,
        reason = "D5: the parent is read once, after PR_SET_PDEATHSIG, and only compared"
    )]
    let now = getppid();
    if now == Some(parent) {
        Ok(())
    } else {
        Err(Errno::SRCH)
    }
}

pub fn end_with_a_signal(parent: Pid) -> rustix::io::Result<()> {
    set_parent_process_death_signal(Some(Signal::TERM))?;
    #[expect(
        clippy::disallowed_methods,
        reason = "D5: the parent is read once, after PR_SET_PDEATHSIG, and only compared"
    )]
    let now = getppid();
    match now {
        Some(now) if now == parent => kill_process(now, Signal::KILL), // banned
        _ => Err(Errno::SRCH),
    }
}
