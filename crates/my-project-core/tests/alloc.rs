//! Pillar 4's hot-path guarantee: handling an event allocates nothing, and a
//! long run does not grow. `dhat` is a safe global allocator, so counting
//! costs no `unsafe` here (pillar 6).
//!
//! One test per binary: dhat allows one profiler per process.
//!
//! The binary is its own harness (`harness = false` in Cargo.toml): dhat
//! counts every allocation in the process, and libtest's runner thread
//! allocates while a test runs (its channel, its table of running tests,
//! its timeouts), so under libtest the count depends on which thread gets
//! there first. Here the test runs on the main thread, alone. It answers the
//! part of libtest's command line nextest and cargo use: `--list --format
//! terse [--ignored]`, name filters and `--skip` (`--skip x` or `--skip=x`),
//! each a substring of the name, or the whole name with `--exact`.

use std::process::ExitCode;

use my_project_core::{Elapsed, Event, Machine, Millis, Wire};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

const NAME: &str = "handling_events_allocates_nothing_and_nothing_grows";

/// libtest's flags that take a value, so the value is not read as a filter.
const VALUED: &[&str] = &["--format", "--color", "--test-threads", "--logfile", "-Z"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    if flag("--list") {
        // No test here is ignored, so the ignored list is empty.
        if !flag("--ignored") {
            println!("{NAME}: test");
        }
        return ExitCode::SUCCESS;
    }
    let (mut filters, mut skips) = (Vec::new(), Vec::new());
    let mut words = args.iter();
    while let Some(a) = words.next() {
        if let Some(v) = a.strip_prefix("--skip=") {
            skips.push(v);
        } else if a == "--skip" {
            skips.extend(words.next().map(String::as_str));
        } else if VALUED.contains(&a.as_str()) {
            words.next();
        } else if !a.starts_with('-') {
            filters.push(a.as_str());
        }
    }
    let matches = |f: &&str| {
        if flag("--exact") {
            *f == NAME
        } else {
            NAME.contains(*f)
        }
    };
    let wanted = filters.is_empty() || filters.iter().any(matches);
    if !flag("--ignored") && wanted && !skips.iter().any(matches) {
        handling_events_allocates_nothing_and_nothing_grows();
        println!("test {NAME} ... ok");
    }
    ExitCode::SUCCESS
}

fn handling_events_allocates_nothing_and_nothing_grows() {
    let input = b"the quick brown fox\njumps over\n\tthe lazy dog\n".repeat(64);
    // Built before the profiler starts: setup may allocate, the hot path may not.
    let mut m: Box<Machine<64>> = Box::new(Machine::new(Elapsed::threshold_ms(5)));

    // A failed dhat assertion saves the heap profile; under target/, not in the
    // crate's folder where it would sit beside the source as an untracked file.
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(concat!(env!("CARGO_TARGET_TMPDIR"), "/dhat-heap.json"))
        .build();
    let before = dhat::HeapStats::get();
    for round in 0..1_000_u64 {
        m.handle(Event::Tick(Millis::from_host(round)));
        for chunk in input.chunks(7) {
            m.handle(Event::Bytes(Wire::of(chunk)));
            m.clear_effects();
        }
    }
    let after = dhat::HeapStats::get();

    dhat::assert_eq!(after.total_blocks, before.total_blocks);
    dhat::assert_eq!(after.curr_bytes, before.curr_bytes);
}
