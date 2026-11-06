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
`[workspace.lints]`, at 0 findings. Each lint the table names fires on its plant in
`lints/plants` (the `lint-plants` check). The twenty no plant can show on edition
2024 code on stable rustc stay denied, listed with their reasons and checked to stay
in the table; what is left out says why. Both are in `lints/EXCLUDED.md`.

**Evidence:** each exclusion by reading the lint and, for those last ruled on, by planting its fault in a scratch crate; each kept lint by its plant. Paying the set down changed no outcome, 0 missed, and it cost +6.1% in instructions on a fixed input, mostly a table written as a `match`; the table came back, and the rest is +0.3% (`MEASUREMENTS.md`).

**Cost:** a lint table of about 170 lines, and code written to it: a word for a one-letter name, a doc comment on every private item.

**Reverses if:** a lint's findings cost more to pay than the faults it stops: drop it here with the reason.
