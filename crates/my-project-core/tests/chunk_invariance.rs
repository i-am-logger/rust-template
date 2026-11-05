//! Pillar 2's property: the effects of an input do not depend on how the host
//! split it into reads, and they agree with an independent model.
//!
//! `accountable check arch` requires a test named `chunk_invariance_*` in every core
//! crate. The model below is written against `std`'s own line and word
//! splitting, not against the machine, so a defect shared by the machine and
//! its test cannot pass both.

use core::str;

use my_project_core::{Effect, Elapsed, Event, LineRecord, Machine, Wire};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Large enough that no generated input fills it: a dropped effect would make
/// the comparison vacuous, and `refused()` is asserted empty below.
const CAP: usize = 4096;

/// The bytes the generator draws from. `0x0b` is left out because `std`'s
/// `split_ascii_whitespace` does not treat it as a separator while the
/// machine does; that difference is tested by hand in the domain.
const ALPHABET: &[u8] = b"ab \t\r\n";

/// The machine's lines for `chunks`, fed as one read each, with nothing refused.
fn run(chunks: &[&[u8]]) -> Result<Vec<LineRecord>, TestCaseError> {
    let mut machine: Box<Machine<CAP>> = Box::new(Machine::new(Elapsed::threshold_ms(1)));
    for chunk in chunks {
        machine.handle(Event::Bytes(Wire::of(chunk)));
    }
    machine.handle(Event::End);
    let refused = machine.refused();
    prop_assert_eq!(
        (refused.bytes.get(), refused.effects.get()),
        (0, 0),
        "nothing may be refused"
    );
    machine
        .effects()
        .iter()
        .map(|effect| match effect {
            Effect::Line(line) => Ok(*line),
            Effect::Idle(_) => Err(TestCaseError::fail(
                "no tick was sent, so no idle can be owed",
            )),
        })
        .collect()
}

/// The independent model: (start, len, words) per line, from `std`.
fn model(input: &[u8]) -> Result<Vec<(u64, u32, u32)>, TestCaseError> {
    let mut out = Vec::new();
    let mut start = 0_u64;
    let mut pieces = input.split(|&byte| byte == b'\n').peekable();
    while let Some(line) = pieces.next() {
        // A final piece with no newline after it is a line only if non-empty.
        if pieces.peek().is_none() && line.is_empty() {
            break;
        }
        let text = str::from_utf8(line)?;
        let words = text.split_ascii_whitespace().count();
        out.push((start, u32::try_from(line.len())?, u32::try_from(words)?));
        start = start
            .saturating_add(u64::try_from(line.len())?)
            .saturating_add(1);
    }
    Ok(out)
}

/// Start, length and words of each record, to compare with [`model`].
fn triples(records: &[LineRecord]) -> Vec<(u64, u32, u32)> {
    records
        .iter()
        .map(|record| {
            (
                record.start().get(),
                record.length().get(),
                record.words().get(),
            )
        })
        .collect()
}

/// The inputs the properties draw: up to 511 bytes of [`ALPHABET`].
fn input() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(prop::sample::select(ALPHABET), 0..512)
}

proptest! {
    // Failures persist beside this file (`chunk_invariance.regressions`), to be
    // committed: an integration test has no lib.rs for proptest's default
    // location, and a case worth finding once is worth keeping.
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn chunk_invariance_any_split_gives_the_same_effects(
        bytes in input(),
        cuts in prop::collection::vec(any::<prop::sample::Index>(), 0..8),
    ) {
        let whole = run(&[&bytes])?;
        let mut at: Vec<usize> = cuts.iter().map(|index| index.index(bytes.len().saturating_add(1))).collect();
        at.sort_unstable();
        let mut chunks = Vec::new();
        let mut prev = 0;
        for &cut in &at {
            chunks.push(&bytes[prev..cut]);
            prev = cut;
        }
        chunks.push(&bytes[prev..]);
        prop_assert_eq!(run(&chunks)?, whole);
    }

    #[test]
    fn chunk_invariance_one_byte_reads_agree_with_the_model(bytes in input()) {
        let singles: Vec<&[u8]> = bytes.chunks(1).collect();
        prop_assert_eq!(triples(&run(&singles)?), model(&bytes)?);
    }
}
