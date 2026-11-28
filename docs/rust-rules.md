# Rust must-rules

Principles (D0189): RT realtime, EV event-driven, ZC zero-copy, DT domain type systems, NP no primitives.
Each rule: principle (All = every one); why; source (D decision, P pillar, research); check.

1. Domain types: no raw primitive in a public API outside a named seam; no `bool` parameter or field; no public
   newtype field; no bare literal, tests and examples too. DT NP. Why: the compiler catches mixed units. D0094
   D0181 P1, API Guidelines C-NEWTYPE C-CUSTOM-TYPE. Check: budgets, trybuild fail cases with twins.
2. Sans-IO: domain code takes events, queues effects; no callbacks, clock or I/O. EV RT. Why: deterministic,
   testable, chunk-invariant. D0094 P2, sans-io.readthedocs.io. Check: arch, clippy bans, event-waits.
3. Zero-copy: borrow input; no allocation per event; no `Box::leak` or `mem::forget`. ZC RT. Why: no copy or
   allocator on the hot path. P4, Nomicon "Leaking". Check: alloc test, clippy `mem_forget`.
4. no_std, no alloc by default; alloc only in silicon at sites `layers.toml` names; std at the app edge and tests.
   ZC RT. Why: no hidden allocation or OS. D0111 P5, Embedded Rust Book. Check: bare, layers.
5. unsafe only in silicon, at owner-approved wrap points; public API sound and safe. DT. Why: one audited place
   for UB. D0109 P6, Reference "Behavior considered undefined". Check: forbid lint, budgets, Miri.
6. `layers.toml` sets each crate's role and dependencies; features additive. EV DT. Why: the boundaries above hold
   by build. P3. Check: layers, features.
7. Few crates, one per area, modules inside. DT. Why: fewer seams, one place per area. D0181.
   Check: layers.
8. No threading change without a research note and the owner's answer. RT. Why: threads add races and CPU;
   the gain must be shown. D0120. Check: review.
9. Research algorithms, literature and best implementations, with a baseline, before a codec or protocol. RT.
   Why: the known best is the floor. D0181. Check: sources.
10. Claims measured: same box, A/A arm, like for like, end to end, ranges apart, on the owner's cost, else
    "unmeasured". RT. Why: layout and machine drift fake results. D0070 D0072, Mytkowicz et al. ASPLOS 2009.
    Check: instructions, bench A/A arms.
11. Red first; a failing gate is fixed in code; a budget moves only in its own commit; nothing lands red. All. Why: a
    check never seen failing proves nothing. Template. Check: controls.
12. `clippy -D warnings`, treefmt, doc examples as tests; edition 2024 unless a delta says why. All. Why: one
    style, no rot. Template. Check: clippy, format, doctests.
13. Names in full, by subject, not vendor or version. DT. Why: a name is read more
    than written. D0151 D0181. Check: review.
14. Checks and releases through cops; no GitHub Actions or hand scripts. All. Why: one local, reproducible gate.
    D0097 D0137 D0163. Check: releasable.
15. Cite the governing text as `[[source: <key>]]`, pinned in `docs/research/sources/MANIFEST.toml`; strike a
    wrong claim in place. All. Why: claims trace to text. Template. Check: sources.
