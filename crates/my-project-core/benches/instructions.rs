//! A fixed input through the machine, to count its instructions; the count lives in
//! `MEASUREMENTS.md`. Every event kind is here: many short streams of bytes, ticks that
//! report a quiet spell, each stream's end, and an event after it. The count sees only
//! what this input reaches.

use core::hint::black_box;

use my_project_core::{Elapsed, Event, Machine, Millis, Wire};

/// How many streams, each from a machine of its own.
const STREAMS: u64 = 2_000;

/// A stream's reads: words, white space, and lines with and without a newline.
const READS: [&[u8]; 3] = [
    b"the quick brown fox\njumps ",
    b"over\tthe  lazy\r\n\n",
    b"dog with no newline yet",
];

fn main() {
    let mut owed = 0_usize;
    for stream in 0..STREAMS {
        let mut machine: Machine<16> = Machine::new(Elapsed::threshold_ms(10));
        let mut now = stream;
        for read in READS {
            machine.handle(Event::Bytes(Wire::of(black_box(read))));
            for _ in 0..3_u8 {
                now = now.saturating_add(20);
                machine.handle(Event::Tick(Millis::from_host(now)));
            }
            owed = owed.saturating_add(machine.effects().len());
            machine.clear_effects();
        }
        machine.handle(Event::End);
        machine.handle(Event::Tick(Millis::from_host(now)));
        owed = owed.saturating_add(machine.effects().len());
        machine.clear_effects();
    }
    let _: usize = black_box(owed);
}
