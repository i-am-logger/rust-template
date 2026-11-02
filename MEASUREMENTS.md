# Measurements

Current numbers only; superseded ones live in git history. Every row names
the commit that first carried it, the host, the power state, the statistic
and the repetitions, and its A/A spread. **If two ranges overlap there is no
result.** A change under its row's floor is reverted, and the row is still
recorded.

Produced by `cargo xtask bench` (pillar M, the `rust-measure` skill).

## The `qa` profile without LTO

`[profile.qa]` with `lto = false` and `codegen-units = 16`, against the same
profile inheriting release's `lto = true` and `codegen-units = 1`. First
carried by the commit that sets them. Host: AMD Ryzen 9 9950X3D (32 threads),
desktop on mains power, rustc 1.99.1. The statistic is min–max wall time.
Rebuilds: two interleaved blocks of 3 per arm, and the A/A spread is each
arm's own range across its two blocks. Test runs: one block of 3 per arm
after a rebuild; the first run of each compiles the trybuild cases (11.5–12.6
s) and is left out.

| What | LTO, 1 codegen unit | no LTO, 16 units |
|---|---|---|
| rebuild after touching one core source file (`cargo nextest run --workspace --all-features --cargo-profile qa --no-run`) | 4660–5060 ms | 325–356 ms |
| test run (`cargo nextest run …`, runs 2–3 of 3) | 685–840 ms | 687–845 ms |

The rebuild ranges do not overlap: about 4.5 s saved per change. The test-run
ranges overlap: no result, so no measurable runtime cost.
