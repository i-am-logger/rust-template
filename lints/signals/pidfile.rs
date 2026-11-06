//! A test that signals the number a pid file names (D5). After a crash the file
//! outlives its process, and the number may name any process by then: clippy's
//! `disallowed_methods` refuses the line marked `// banned`, and no other. Nothing
//! here runs; the check only builds it.

use rustix::process::{Pid, Signal, kill_process};
use std::path::Path;
use std::{fs, io};

pub fn from_a_pid_file(path: &Path) -> io::Result<()> {
    let raw: i32 = fs::read_to_string(path)?
        .trim()
        .parse()
        .map_err(io::Error::other)?;
    let pid = Pid::from_raw(raw).ok_or_else(|| io::Error::other("a pid file names 0"))?;
    kill_process(pid, Signal::TERM).map_err(io::Error::from) // banned
}
