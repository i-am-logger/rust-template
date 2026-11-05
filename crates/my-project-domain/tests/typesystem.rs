//! Pillar 1, held by the compiler: each illegal program in `ui/fail` must fail
//! to compile with the error pinned in its `.stderr`, and each has a twin in
//! `ui/pass` that differs only in the illegal line and must compile. Without
//! the twin a `compile_fail` case can fail for an unrelated reason -- a typo,
//! a missing import -- and still read as a pass; `accountable check docs` checks
//! every case has its twin.
//!
//! One test, not one per kind: trybuild builds every case in one shared project
//! folder, and its lock between processes is best-effort (a lock file another
//! process breaks once it looks stale). Under nextest, which runs each test in a
//! process of its own, two such tests can build in that folder at once, and a
//! pass twin then compiles its illegal twin's source.

#[test]
fn illegal_programs_do_not_compile_and_their_twins_do() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/fail/*.rs");
    cases.pass("tests/ui/pass/*.rs");
}
