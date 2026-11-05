# Decisions

Each decision is numbered, states its claim, and carries three parts:
**Evidence** (measured, or by reading, said which), **Cost** (what it gives
up), and **Reverses if** (the observation that would undo it). A decision
that departs from a governing text says so and names the text.

A decision the evidence does not settle goes to the judge protocol (the
`rust-research` skill): two independent asks with the options reordered,
0.9 confidence both times, otherwise one re-ask with more context, then the
owner, who holds a veto.

<!-- ### D1. <claim>
**Evidence:** ...
**Cost:** ...
**Reverses if:** ... -->

### D1. The strict lint set

Every clippy group, the restriction lints and what rustc leaves off are denied in
`[workspace.lints]`, at 0 findings. Left out, each for its reason:

- `clippy::arbitrary_source_item_ordering`: alphabetical items scatter what reads together, and churn every diff
- `clippy::big_endian_bytes`, `host_endian_bytes`, `little_endian_bytes`: together they ban all; a format declares the one it uses
- `clippy::blanket_clippy_restriction_lints`: only about enabling the whole group, which this set does not do
- `clippy::exhaustive_enums`, `exhaustive_structs`: demand non_exhaustive, which defeats closed-set matching and contradicts wildcard_enum_match_arm
- `clippy::implicit_return`: contradicts needless_return, in clippy::all
- `clippy::integer_division_remainder_used`: on a signed value modulo_arithmetic already fires, and on an unsigned one `%` has no fault
- `clippy::missing_inline_in_public_items`: forces `#[inline]` on every public item, at a cost in build time
- `clippy::missing_trait_methods`: asks every impl to write out provided methods, which defeats them
- `clippy::mod_module_files`, `self_named_module_files`: a contradictory pair
- `clippy::multiple_inherent_impl`: bans grouping an `impl` by concern; a clash is the compiler's error
- `clippy::pattern_type_mismatch`: contradicts ref_patterns and match ergonomics together
- `clippy::print_stdout`, `print_stderr`: a program prints
- `clippy::pub_use`: bans the re-export facade the layers rely on
- `clippy::pub_with_shorthand`: contradicts pub_without_shorthand; `pub(crate)` is the idiom
- `clippy::question_mark_used`: bans `?`
- `clippy::redundant_pub_crate`: contradicts rustc's unreachable_pub
- `clippy::separated_literal_suffix`: contradicts unseparated_literal_suffix
- `clippy::shadow_same`: `let x = x;` moves a value into a closure; with no move, redundant_locals fires
- `clippy::single_call_fn`: contradicts too_many_lines and sans-IO seams: forbids naming a step used once
- `clippy::single_char_lifetime_names`: `'a` is the Rust book's own form, and a wrong lifetime is the compiler's error
- `clippy::tests_outside_test_module`: a file under `tests/` holds its tests at its root
- `dead_code_pub_in_binary`: treats a library's test build as a binary and reports its public items unused
- `unnameable_types`: a sealed trait is a public item with a private name
- `unused_crate_dependencies`: false positives across a package's targets, by its own docs

Held by other means: `clippy::float_arithmetic` is denied at the root of each pure crate and free in a program. `non_ascii_idents` is denied, with one `#![expect]` at the domain crate's root: zerocopy's derive expands to a name that isn't ASCII, and rustc takes this lint only at a crate's root, so a real non-ASCII name in that crate goes uncaught. `clippy::multiple_crate_versions` holds, with `allowed-duplicate-crates = ["syn"]`: `syn` 2 through zerocopy-derive, `syn` 3 through clap_derive and thiserror-impl.

**Evidence:** each exclusion by reading the lint and, for those last ruled on, by planting its fault in a scratch crate. Paying the set down changed no outcome: every mutant, 85, 48 caught, 0 missed, 37 unviable. A run on 200 MB of input took a median of 439.5 ms against 431.5 ms, with an A/A arm at 439.5 ms and ranges that overlap (`MEASUREMENTS.md`).

**Cost:** a lint table of about 170 lines, and code written to it: a word for a one-letter name, a doc comment on every private item.

**Reverses if:** a lint's findings cost more to pay than the faults it stops: drop it here with the reason.
