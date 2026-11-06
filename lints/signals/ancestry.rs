//! A test that signals a process it does not hold (D5), in the shape that ended every
//! user service of a session: it names its parent and sends it SIGKILL. Beside it,
//! every other way to name a process by ancestry, or to signal one by its number:
//! clippy's `disallowed_methods` refuses each line marked `// banned`, and no other.
//! Nothing here runs; the check only builds it.

use rustix::io::Errno;
use rustix::process::{
    Pid, PidfdFlags, Signal, getppid, kill_current_process_group, kill_process, kill_process_group,
    pidfd_open, pidfd_send_signal,
};

pub fn the_incident() -> rustix::io::Result<()> {
    let parent = std::os::unix::process::parent_id(); // banned
    let raw = i32::try_from(parent).map_err(|_| Errno::SRCH)?;
    let pid = Pid::from_raw(raw).ok_or(Errno::SRCH)?;
    kill_process(pid, Signal::KILL) // banned
}

pub fn by_number(pid: Pid) -> rustix::io::Result<()> {
    let _parent = getppid(); // banned
    kill_process_group(pid, Signal::KILL)?; // banned
    kill_current_process_group(Signal::KILL)?; // banned
    let held = pidfd_open(pid, PidfdFlags::empty())?;
    pidfd_send_signal(&held, Signal::KILL) // banned
}
