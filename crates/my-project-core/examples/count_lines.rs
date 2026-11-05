//! The machine over a fixed input, as a host drives it: hand it the bytes, end
//! the input, and print each line it owes as start, length and words.
//!
//! `cargo run -p my-project-core --example count_lines`. Declared with
//! `test = true` in Cargo.toml, so the unit check runs its test with the rest.

use my_project_core::{Effect, Elapsed, Event, Machine, Wire};

/// Three lines, the last without a newline.
const INPUT: &[u8] = b"the quick brown fox\njumps over\nthe lazy dog";

/// Start, length and words of each line the machine owes for `input`.
fn lines(input: &[u8]) -> Vec<(u64, u32, u32)> {
    let mut machine: Machine<16> = Machine::new(Elapsed::threshold_ms(1_000));
    machine.handle(Event::Bytes(Wire::of(input)));
    machine.handle(Event::End);
    let out = machine
        .effects()
        .iter()
        .filter_map(|effect| match effect {
            Effect::Line(line) => {
                Some((line.start().get(), line.length().get(), line.words().get()))
            }
            Effect::Idle(_) => None,
        })
        .collect();
    machine.clear_effects();
    out
}

/// Prints the lines of [`INPUT`].
fn main() {
    for (start, len, words) in lines(INPUT) {
        println!("{start}\t{len}\t{words}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_counts_its_three_lines() {
        assert_eq!(lines(INPUT), [(0, 19, 4), (20, 10, 2), (31, 12, 3)]);
    }
}
