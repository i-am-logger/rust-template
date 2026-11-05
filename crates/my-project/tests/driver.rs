//! The driver as a person runs it: stdin in, lines on stdout, marks and warnings
//! on stderr. The decisions are the core's, tested there; these hold what only the
//! running program does.

use std::io::{self, Write as _};
use std::process::{Command, Output, Stdio};

/// Runs the driver on `input` with `env` set, and waits for it to end.
fn run(input: &[u8], env: &[(&str, &str)]) -> io::Result<Output> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_my-project"))
        .env_remove("MY_PROJECT_STARTUP")
        .env_remove("RUST_LOG")
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("its stdin is piped"))?
        .write_all(input)?;
    child.wait_with_output()
}

/// What the driver wrote to stderr.
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn each_line_comes_out_as_its_start_length_and_words() {
    let output = run(b"one two\nthree\n", &[]).expect("the driver runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0\t7\t2\n8\t5\t1\n"
    );
}

#[test]
fn the_marks_print_only_when_asked_for() {
    let marks = |env| stderr(&run(b"x\n", env).expect("the driver runs"));
    let on = marks(&[("MY_PROJECT_STARTUP", "1")]);
    for stage in ["args", "ready", "first read", "end of input"] {
        assert!(
            on.lines()
                .any(|line| line.starts_with("startup ") && line.ends_with(stage)),
            "no mark of {stage} in: {on}"
        );
    }
    assert_eq!(marks(&[]), "");
    assert_eq!(marks(&[("MY_PROJECT_STARTUP", "0")]), "");
}

#[test]
fn a_run_that_refused_nothing_warns_of_nothing() {
    let output = run(b"x\n", &[("RUST_LOG", "warn")]).expect("the driver runs");
    assert_eq!(stderr(&output), "");
}
