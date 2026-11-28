# Rust must-rules (sources: P template pillar, D decision)

1. Domain types: no raw primitive in a public API outside a named seam, no `bool` parameter or field, no public
   newtype field, no bare literal, tests and examples included. P1 D0094 D0181
2. Event-driven, sans-IO: domain code takes events and queues effects; no callbacks, clock or I/O. P2 D0094
3. `layers.toml` sets each crate's role and dependencies; features are additive. P3
4. Zero-copy: borrow input; no allocation in domain code; no `Box::leak` or `mem::forget`. P4
5. no_std and no alloc by default; alloc only in silicon, at sites its `layers.toml` names with their reasons; std
   only at the app edge and in tests, named. P5 D0111
6. unsafe only in silicon, at owner-approved wrap points; public API safe; other repos forbid it. P6 D0109
7. Few crates: one per area, with modules; split only for a measured reason. D0181
8. No threading change without a research note and the owner's answer. D0120
9. Research the algorithms, literature and best implementations, and measure a baseline, before building a codec
   or protocol. D0181
10. Claims are measured: same box, A/A arm, like for like, end to end, ranges that don't overlap, on the owner's
    cost; else "unmeasured". D0070 D0072
11. Red first. Fix a failing gate in code; a budget moves only in its own commit; nothing lands red.
12. `clippy -D warnings`, `treefmt --fail-on-change` and doc examples as tests gate every commit; edition 2024
    unless a delta says why.
13. Names in full, by subject, never by vendor or version. D0151 D0181
14. Checks and releases through cops; no GitHub Actions or hand scripts. D0097 D0137 D0163
15. Cite the governing text as `[[source: <key>]]`, pinned in `docs/research/sources/MANIFEST.toml`; strike a
    wrong claim in place and say what replaced it.
