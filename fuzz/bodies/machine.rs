//! The `machine` fuzz target's body, which the core's replay test also runs: any
//! bytes, split into reads of the length the first byte picks, give the same effects
//! and refusals as the rest of the bytes in one read (pillar 2's chunk invariance),
//! and the machine panics on none of them.

use my_project_core::{Effect, Elapsed, Event, Machine, Refusals, Wire};

/// Effects one machine can queue: at least the fuzz run's `-max_len`, so a split
/// that loses or adds an effect is not hidden by a full queue.
const CAP: usize = 4096;

/// The effects and refusals of `reads`, one `Bytes` event each, then the end.
fn run<'a>(reads: impl Iterator<Item = &'a [u8]>) -> (Vec<Effect>, Refusals) {
    let mut machine: Box<Machine<CAP>> = Box::new(Machine::new(Elapsed::threshold_ms(1)));
    for read in reads {
        machine.handle(Event::Bytes(Wire::of(read)));
    }
    machine.handle(Event::End);
    (machine.effects().to_vec(), machine.refused())
}

/// Runs `data` whole and split, and panics where the two differ. The first byte
/// picks the read length (1 to 16); an empty input checks nothing.
pub(crate) fn check(data: &[u8]) {
    let Some((&step, rest)) = data.split_first() else {
        return;
    };
    let read = usize::from(step & 0x0f).saturating_add(1);
    let whole = run(core::iter::once(rest));
    let split = run(rest.chunks(read));
    assert_eq!(split, whole, "reads of {read} bytes differ from one read");
}
