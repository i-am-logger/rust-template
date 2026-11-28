# Rust must-rules

Principles (D0189): RT realtime, EV event-driven, ZC zero-copy, DT domain type systems, NP no primitives.
Each rule: principle (All = every one), why, source (O owner by date, D decision, P template, research), check.

1. Domain types: a primitive is typed where it enters, at a named seam (FFI), and never propagates; no `bool`
   parameter or field, no public newtype field, no bare literal, tests too. DT NP. Why: primitives hide bugs that
   types find. O11-27 D0181 P1, API Guidelines C-NEWTYPE. Check: budgets, trybuild fail cases.
2. Sans-IO: domain code takes events, queues effects; no callbacks, clock or I/O. EV RT. Why: realtime is
   event-driven. O11-25 D0094 P2, sans-io.readthedocs.io. Check: arch, clippy bans, event-waits.
3. Zero-copy: keep data in place, borrow it; no allocation per event; no `Box::leak` or `mem::forget`. ZC RT.
   Why: a copy costs the hot path. O11-17 O11-26 P4. Check: alloc test, clippy.
4. no_std, no alloc by default; alloc only in silicon at sites `layers.toml` names; std at the app edge and tests.
   ZC RT. Why: no hidden allocation or OS. O11-27 D0111 P5, Embedded Rust Book. Check: bare, layers.
5. unsafe only in silicon, at owner-approved wrap points, behind an API sound for any safe caller; soundness never
   rests on Drop; zerocopy's internals aside. DT. Why: one audited place for UB. O11-25 O11-26 D0109 P6, Reference
   UB list. Check: forbid elsewhere, deny plus one expect per wrap point; to build: confinement, Miri.
6. `layers.toml` sets each crate's role and dependencies; features additive. EV DT. Why: boundaries hold by build.
   P3. Check: layers, features.
7. Few crates, one per area, modules inside. DT. Why: fewer seams. O11-27 D0181. Check: layers.
8. A threading change is decided from research papers on threading models, with the owner's answer. RT. Why: no
   guessed concurrency. O11-27 D0120. Check: review.
9. Research algorithms, data structures, papers and best implementations, with a baseline, before building. RT.
   Why: best of the best. O11-15 O11-25 D0181. Check: sources.
10. Claims measured: same box, equal build and threads, A/A arm, end to end, ranges apart, on the owner's cost,
    else "unmeasured". RT. Why: no apples to oranges. O11-26 D0070 D0072, Mytkowicz ASPLOS 2009.
    Check: instructions, bench A/A arms.
11. Red first; fix a failing gate in code; a budget moves only in its own commit; nothing lands red. All. Why: a
    check never seen failing proves nothing. P. Check: controls.
12. `clippy -D warnings`, treefmt, doc examples as tests; edition 2024 unless a delta says why. All. Why: no rot.
    P. Check: clippy, format, doctests.
13. Names in full, by subject, not vendor or version. DT. Why: names are read. D0151 D0181. Check: review.
14. Checks and releases through cops; no GitHub Actions or hand scripts. All. Why: one local gate. D0097 D0163.
    Check: releasable.
15. Cite the governing text as `[[source: <key>]]`, pinned in the sources MANIFEST; strike a wrong claim
    in place. All. Why: claims trace. P. Check: sources.
