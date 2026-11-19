# Measurements

Current numbers only; superseded ones live in git history. Every row names
the commit that first carried it, the host, the power state, the statistic
and the repetitions, and its A/A spread. **If two ranges overlap, that says "can't
tell", never "no cost":** seconds at load 70 could not see a 6% rise in instructions, so
there is no result. A change under its row's floor is reverted, and the row is still
recorded.

Produced by `accountable measure bench` (pillar M, the `rust-measure` skill).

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
ranges overlap: ~~no result, so no measurable runtime cost~~ can't tell whether the test
run costs more.

## Each test of a mutation run in a PID namespace

One planted mutant, `+=` to `*=` in a `while` loop of core, so the loop never
ends; three tests reach it: the test itself, a program it starts, and a program
it starts that ignores SIGTERM. `cargo mutants --timeout 20`, then what the run
left 10 s after it ended, and that CPU over the next 10 s. Host: AMD Ryzen 9
9950X3D (32 threads), desktop on mains power, rustc 1.99.1. One run per arm.

| Test runner | No nextest timeout | nextest `terminate-after` at 10 s |
|---|---|---|
| none | 1 process left, on 1 core | 1 process left, on 1 core |
| a shell that stays the group's leader, then `unshare` | 5 processes left, on 2 cores | 5 processes left, on 2 cores |
| `exec unshare` (`.cargo/contain-test` until each test ran as a run of its own, D4) | 0 left | 0 left |

The second row is worse than none, so the `exec` is load-bearing. What the
first row leaves is a started program, not a test binary; which of the two
programs was not recorded.

Cost: `cargo nextest run --workspace`, 55 tests, min–max wall time, interleaved,
after one cold run of the plain arm is left out: 598–599 ms plain (2 runs),
616–640 ms contained (3 runs). The ranges do not overlap: about 30 ms a pass. A
pass makes 75 empty temporary folders, one per test and per binary listed;
`.cargo/contained-mutants` removes them when the run ends.

With nextest's `mutants` profile (`.config/nextest.toml`, period 60 s,
`cargo mutants --timeout 180`), and a fourth test whose program starts in its
own session, one run per arm, read the same way:

| Test runner, grace | `cargo mutants` | Took | Left |
|---|---|---|---|
| none, 0 s | exit 0, caught | 66 s | 1 process, on 1 core |
| a shell that stays the leader, 0 s | exit 0, caught | 69 s | 0 |
| `exec unshare`, 0 s | exit 0, caught | 67 s | 0 |
| `exec unshare`, 10 s | exit 0, caught | 80 s | 0 |

Without the profile the same mutant is exit 3, a timeout. At no grace nextest
sends SIGKILL to the group, so only the program in its own session outlives a
run without the runner. The 10 s grace is spent on every hung test, since a
contained test does not take SIGTERM. The looping mutant is planted: this
template's own runs have none, so the 60 s cost and the exit 0 rest on it.

### The slowest test, against the period

The limit this measured for has gone: a catch by timeout is now run
once more (below, "A catch by timeout"), since the third moved with the load.

The slowest test is the cold trybuild test, in a fresh target folder, one run
per CPU limit, on a machine already busy (load 21–26 on 32 CPUs at each start):

| CPU limit | Slowest test |
|---|---|
| none | 8.7 s |
| 8 CPUs | 9.2 s |
| 2 CPUs | 9.8 s |
| 1 CPU | 22.3 s |

That is 2.6 times slower at the worst, so the limit allowed a third of
the period: 20 s of 60 s. One test, one kind of work (a compile): another test
may slow differently. A live mutation run's baseline took 12.4 s. A run this
loaded can also fail the limit, so the message states the load. A test past the
period logs no pass under a mutant, so the limit also reads the unmutated
`fresh-tests` run. Not covered: a test that compiles, fast in that warm run and
past the period in a mutant's cold copy.

### A test's temporary folder, against the workspace

One function no test calls, so both its mutants should survive, and a test in
another crate that makes a cargo project under its `TMPDIR`. One run per arm.

| The test's `TMPDIR` | `cargo mutants` | Mutants |
|---|---|---|
| inside the workspace | exit 0 | 2 caught, both logs with cargo's "believes it's in a workspace" |
| outside it | exit 2 | 2 missed |

The unmutated run goes through the runner: a planted test that passes only as
PID 1 passed there, and one that fails only as PID 1 turned the run red before
any mutant was tested.

### A diff with no mutant in it

`mutants-diff` lists the diff's mutants before it runs anything. One run of the
check per row, in a scratch copy, at a load of 20 to 24 on 32 CPUs, so these
show what each kind of commit does, not a comparison with ranges.

| The commit | Before | After | What ran |
|---|---|---|---|
| one test, in a test file | 17 s | under 1 s | before: every test, then no mutants; after: nothing |
| a comment inside a core function | not run | under 1 s | nothing |
| one line in `Effects::clear` | not run | 21 s | every test, then 1 mutant, caught |
| `.cargo/mutants.toml` unreadable | not run | under 1 s | red, naming the line |

### In a rootless container

`.cargo/contain-proof` in rootless podman, with a local image and `/nix` mounted
read-only, one run per row.

| Settings | The proof | Why |
|---|---|---|
| default | exit 1, before any mutant | `unshare: mount /proc failed: Operation not permitted`, which it quotes |
| `--security-opt unmask=ALL` | exit 0, every part holds | |

### What a commit is compared with

`cargo mutants --list` for domain and core, over the 25 first-parent commits up to
5cb19d2, summed. The parent stands in for the last commit that passed; 2 of the 25
have no record of passing, and each lists no mutant.

| Compared with | Listed in total | Commits listing none |
|---|---|---|
| where the branch left the default branch | 184 | 2 |
| the commit before | 8 | 24 |

### What a mutation run tests, by its flags

Every mutant of domain and core, 79 of them, through
`.cargo/contained-mutants`, at a load of 21 to 86 on 32 CPUs. These ran to compare
what each setting tests; no run like this is part of any check. Outcomes are the
same between runs of an arm, so a set is compared by its contents.

| The run | Caught | Missed | Unviable | Timed out | Exit |
|---|---|---|---|---|---|
| as the workspace's lints leave it (2 runs) | 35 | 0 | 44 | 0 | 0 |
| first failure stops the test run (2 runs) | 35 | 0 | 44 | 0 | 0, and 1 when the slowest test passed its limit at load 64 |
| also `-A unused` (2 runs) | 41 | 0 | 38 | 0 | 0 |
| first failure and `cap_lints = true`, no build timeout | stopped at 22 minutes, `rustc` on one mutant | | | | |
| first failure, `cap_lints = true` and `--build-timeout 120` | 41 | 0 | 37 | 1 | 3 |

- `-A unused` takes effect over `unused = deny` in the workspace's `[lints]`: 6
  more mutants build, and tests catch all 6. They were `replace Machine<N>::tick
  with ()` and its like, real changes of behaviour that only left something unused.
- `i *= 1` in the `const fn` then at `crates/my-project-domain/src/class.rs:56` never
  ends. With `-A unused` rustc refuses it, `long_running_const_eval`, and it counts
  as unviable. `cap_lints` lifts that limit too: with no build timeout the build
  does not end, and with one the run exits 3, a red no test can fix.
- Stopping at the first failure: ~~shows no gain at this size~~ can't tell at this size: 44 and 126 s against
  112 and 106 s, ranges that overlap, under a load that moved between runs. It
  caught the same set.

Each job needs its own target folder. Through the wrapper, with `$CARGO_TARGET_DIR`
naming one absolute folder, one run per row, load 28 to 54:

| The run | Caught | Unviable |
|---|---|---|
| one job | 41 | 38 |
| `--jobs 4`, the variable removed for cargo-mutants | 41 | 38 |
| `--jobs 4`, one folder shared | 58 | 21 |

The same 41 in the first two rows; 17 of the 58 are false catches.

At one job, the folder it was given is the cheaper. One changed line, 1 mutant,
the whole script, 5 runs each way in turn, load 44 to 77:

| Target folder | Median | Range |
|---|---|---|
| the given folder, warm | 4 s | 4–37 s |
| removed, so built in the mutant's copy | 14 s | 11–21 s |

The ranges overlap only through the first run of the first arm. The removed arm
builds again whatever the size of the change, so one job keeps the folder.

The compile-fail test judges no mutant here. Every mutant, 2 runs each way, load
35 to 87:

| The mutation profile | Caught | Unviable | Slowest test |
|---|---|---|---|
| with `binary(typesystem)` | 41 | 38 | 14.3 s, 11.0 s |
| without it | 41 | 38 | 0.10 s, 0.12 s |

The same 41 in both. Its slowest test is what passed the 20 s limit under load
(20.2 s at load 73, 22.7 s at load 58), and those runs were red for no mutant.

### A property's cost by its cases

The two properties of `crates/my-project-core/tests/chunk_invariance.rs`, built in
the `qa` profile, 3 seeds each, load 27 to 40:

| Cases | Time |
|---|---|
| 256 | 0.005–0.007 s |
| 20 000 | 0.23–0.24 s |
| 200 000 | 2.3–2.4 s |
| 2 000 000 | 23–26 s |

The time follows the cases, about 12 µs a case. `.cargo/properties` takes 20 000: a
choice, since no source gives a number. It keeps the cost under a second here, and
about 12 s for a property 50 times slower.

### Every crate, not only domain and core

Every mutant of the workspace through `.cargo/contained-mutants --workspace`. With
no package named, cargo-mutants takes only the default members, here the driver.

| The run | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| the driver, before it had tests of its own | 10 | 3 | 6 | 1 |
| the workspace, with `crates/my-project/tests/driver.rs` | 89 | 50 | 0 | 39 |

The 6 were real gaps: `run` replaced by `Ok(())`, `main` by a default exit code, and
the marks' switch. Each of those lines would have gone red the first time a commit
touched it. 40 s, one run, slowest test 0.07 s.

### The strict lint set

Paying the set in `docs/decisions.md` D1 down, the same build and input as each
arm's other runs. The driver in release, 200 MB of 40-byte lines, 8 runs of each arm in
turn, load about 70:

| Arm | Median | Range |
|---|---|---|
| before | 431.5 ms | 411–477 ms |
| before, repeated | 439.5 ms | 399–527 ms |
| after | 439.5 ms | 416–482 ms |

~~The ranges overlap, so this shows no result: no measured cost from the class table
becoming a `match`, or the checked arithmetic.~~ Time could not see it: instructions
did (below, "Instructions on a fixed input"), and the table is back. Every mutant of the workspace after
it: 85, 48 caught, 0 missed, 37 unviable, 144 s.

### A catch by timeout

A planted loop in a scratch copy, one run: 7 mutants, 7 caught, 121 s including the
checks of the wrapper. `i *= 1` in the loop was caught by `TIMEOUT` at the 30 s period;
the test then passed unmutated and the mutant overran again, so the catch stood:
`RECHECK … unmutated passed mutant TIMEOUT => caught`. That one catch cost about two
periods more, and the other six catches, by `FAIL`, were not run again.

Not seen yet: a catch by timeout under the watch itself, since no diff here has made
one. A limit: a mutant that only slows a test may overrun twice on a busy machine and
stand as caught. It did change the test's behaviour, even if a quiet machine would have
let it pass.

With the mutants' target folder named by `$CARGO_TARGET_DIR`, as under the watch, the
test "unmutated" ran the last mutant's build, which cargo took as fresh, and a real
catch went red: `unmutated TIMEOUT mutant TIMEOUT`, twice, one run per folder state. The
unmutated run now builds in a folder of its own: `unmutated passed mutant TIMEOUT =>
caught`, 102 s, one run. A second run in the same folder had a clean baseline, one
sample.

### A test and the machine's signing key

`.cargo/config.toml`'s `[env]`, with a home directory that asks for a signature and a
stand-in signer that counts, one run each. A doctest reads the variable.

| Runner | With `[env]` | Without it |
|---|---|---|
| `cargo test` | passed, signer not asked | exit 101, "the signer was asked" |
| `cargo nextest run` | passed, signer not asked | exit 100, "the signer was asked" |
| `cargo test --doc` | passed | exit 101, the variable not present |
| `.cargo/contained-mutants` | 1 mutant, caught | exit 1, before any mutant |

With `SSH_AUTH_SOCK` empty, `ssh-add -l` says "Could not open a connection to your
authentication agent": empty means no agent.

A signer that always refuses, `gpg.program = false` through git's environment config,
holds a test that asks for a signature itself. One run each, stand-ins only:

| A test that | With it | Without those entries |
|---|---|---|
| sets `commit.gpgsign` and `gpg.program` in its repository | commit fails, nobody asked | red, the stand-in asked |
| passes `-S`, with a `gpg` first on `PATH` | commit fails, nobody asked | red, that `gpg` asked |
| passes `git -c gpg.program=<stand-in> -S` | the stand-in asked | the same |

A census of what would reach a signer has to remove these entries to run, and must
override both `gpg.program` and `gpg.openpgp.program`, since a machine's config can set
the second, and it takes precedence for OpenPGP.

### A test's memory

Each test binary of the unit check's suite in a cgroup of its own, its `memory.peak`
read when it ended, one run (2026-11-06): 33 tests, 57 processes. The largest,
95.7 MiB, was `illegal_programs_do_not_compile_and_their_twins_do`, which runs rustc on
the compile-fail cases; the next, 6.6 MiB. `memory.peak` counts page cache too, so these
are at most what each test held. `[tests] memory-max` in `budgets.toml` is `1G`, about
ten times the largest.

Under that bound, through `.cargo/contain-test` in nextest's mutants profile, the
planted `grows_without_end` (`lints/memory/grows.rs`) was killed by SIGKILL in 0.171 s,
where the profile's timer would have ended it at 30 s, and its twin, holding 16 MiB,
passed. With the bound taken out of a copy of `.cargo/bound-test`, the same test ran on
until a slice of twice the bound stopped it, at 2,147,483,648 bytes. One run each.

Where that slice sits decides what its peak shows. Made at the top of the user's
service manager, outside any run, it held only the process that starts the test:
`releasable run` finds no run on its path and starts the test as a run of its own
under `runs.slice`, beside the caller's, and the slice's peak was 6,139,904 to
6,483,968 bytes in 3 runs of the proof, which passed. Made under the caller's run
slice, it holds the test, and its peak was 1,077,055,488 to 1,077,878,784 bytes in
3 runs, against a bound of 1,073,741,824. 2026-11-06.

### A test's teardown

A planted test starts `sleep 20` and sleeps past nextest's mutants profile, with its
timer set to 1 s (SIGKILL at once, `grace-period = "0s"`). The test holds one FIFO open
and gives its child another as stdout. A reader of each takes the shell clock
(`EPOCHREALTIME`) at EOF, so each time marks the moment the last holder was gone, and no
loop watches for it. The figure is the child's end minus the test's, in microseconds,
on 2026-11-06.

| Runner | The child | Rounds | Lowest | Highest |
|---|---|---|---|---|
| a PID namespace in a bounded scope | in the test's process group | 20 | -135 | 88 |
| a PID namespace in a bounded scope | in a session of its own (`setsid`) | 20 | -66 | 242 |
| a bounded scope alone | in the test's process group | 3 | -78 | -15 |
| a bounded scope alone | in a session of its own | 3 | 19,008,281 | 19,011,420 |
| `.cargo/contain-test`, a run of its own (`releasable run`, v1.56.13-beta) | in the test's process group | 20 | -12 | 123 |
| `.cargo/contain-test`, a run of its own | in a session of its own | 20 | -35 | 138 |
| none (a pass-through runner) | in the test's process group | 3 | -3 | 64 |
| none | in a session of its own | 3 | 19,003,030 | 19,003,363 |

Negative figures show the readers' own order, about 0.1 ms, so these are the limit of
this method. In the PID namespace the child is gone within 0.25 ms of the test, however
it left the test's group. In a scope alone, a child that left the group lives on until
its own end: the scope holds the memory bound but not the test's life. As a run of its own
(`releasable run`), the child is gone within 0.14 ms of the test in either shape, as in the
PID namespace; the runner with none shows the method still sees a child that lives on.

The cost of a pass, `cargo nextest run --workspace`, 38 tests, interleaved after one
warm pass of each, 4 rounds: 795–1,520 ms in a PID namespace in a bounded scope,
1,058–1,802 ms as a run of its own, and 1,095–2,907 ms for the same runner again
(A/A). The ranges overlap and the A/A arm alone spans 1.8 s on a machine other work
shared, so the two runners are not told apart here.

### A doctest's process

A bundle of 3 merged examples (edition 2024), each writing its process id, run with
`cargo test --doc`, rustc 1.99.1, on 2026-11-06, one run per arm:

| Runner | Processes | The bundle's warning |
|---|---|---|
| none | 3 | no |
| one that only runs the program (`exec "$@"`) | 1 | yes |
| `.cargo/contain-test`, before D6 | 1 | yes |
| one that also sets `RUSTDOC_DOCTEST_BIN_PATH` to the program | 3 | no |
| none, with `RUSTDOCFLAGS=--merge-doctests=no` | refused: needs `-Z unstable-options` | |

This template's doctests (`cargo test --workspace --all-features --doc --profile qa`):
2 of 3 bundles printed the warning under `.cargo/contain-test` before D6, none with
it. The check's wall time, 5 rounds each, interleaved after a warm run: 497–1,811 ms
before, 515–1,522 ms with D6, and 520–1,541 ms for the same runner again (A/A). The
ranges overlap, so the two are not told apart here. The runner's search for rustdoc's
two strings took 1.9 to 2.1 ms on the largest test binary, 5,013,096 bytes, 5 runs.

### A mutant no test can reach

`releasable watch pass --committed mutants-diff` in a clone at b464726, on a commit
that adds an untested `same(n: u32) -> u32` to domain, 2026-11-06, one run per arm
unless counted. The planted test, in the bin crate, fails only when built inside a
copy cargo-mutants made: cargo-mutants' baseline runs only domain's tests, and the
unmutated run of every test (`accountable fresh-tests`) builds elsewhere.

| The run | Exit | What it reported |
|---|---|---|
| planted test, no sentinel | 0 | both mutants of `same` caught, by the planted test; judged, no survivor |
| planted test, with the sentinel | 1 | the sentinel caught by `my-project::plant passes_only_outside_a_mutant_copy`; judged nothing |
| no planted test, no sentinel (2 runs) | 2 | both mutants missed; tried 2 |
| no planted test, with the sentinel (2 runs) | 2 | both mutants missed, the sentinel not among them; tried 2 |

The cost, the same 2 + 2 runs, interleaved: the check took 11.7 and 13.0 s without the
sentinel and 13.0 and 14.4 s with it; cargo-mutants' own phase 9 and 10 s against 10
and 11 s, the third mutant about 1 s; the baseline built in 4 s in all four, so the
copy of the tree adds no second build. No A/A arm was run, and the ranges touch, so
nothing finer than one mutant's test run is claimed.

In cargo-watch-tests, a project made from this template, on a defect it really had
(its runner at `e1838c0` handed tests cargo-mutants' jobserver address, and its
`reach` test, which starts cargo, failed under every mutant): one mutant of an
untested function, through `.cargo/contained-mutants` with the sentinel, exited 1,
the sentinel caught by `cargo-watch-tests::reach
a_second_fresh_run_says_it_waits_for_the_first`. With the runner fixed, 2 runs each,
interleaved, at a load of 31 to 78 on 32 CPUs: the wrapper took 95 and 79 s with the
sentinel against 56 and 49 s without, and cargo-mutants' phase 67 and 54 s against 33
and 29 s. There one mutant runs all 347 of the workspace's tests, so the sentinel
costs one whole-workspace test run per mutation run.

### Instructions on a fixed input

`valgrind --tool=cachegrind --cache-sim=no` over a program that drives `Machine` with
every event kind on a fixed input of about 400 kB, built in release. Four runs at load
156 gave the same number each time, on another program and on the driver.

Over the 26 first-parent commits to 680f93e, 25 moved the count by 0.000%, in release
and in `qa`. One commit touching code among them is a thin sample of what unrelated
code does to inlining; adding a comment moved nothing.

| Commit or arm | Instructions | Against the one before |
|---|---|---|
| 67e4e2c, before the strict lints | 11,994,399 | |
| 0a92380, the strict lints | 12,726,175 | +6.1% |
| the class table back, with `get` | 12,026,210 | -5.5%, and +0.3% on the first row |
| a guard before the `match`, not kept | 13,591,016 | +6.8% on 0a92380 |
| `+=` in `Effects::push`, not kept | 12,666,181 | -0.5% on 0a92380 |

Every mutant after the table came back: 83, 46 caught, 0 missed, 37 unviable. The
timing above could not see a 6.1% rise, with its arms' ranges overlapping, which is why
instructions are the measure to hold.

The program is `crates/my-project-core/benches/instructions.rs`, built in `qa`, which
moved with release over that history at no extra compile variant:
`valgrind --tool=cachegrind --cache-sim=no --cachegrind-out-file=/dev/null <the bench>`.

| A slowdown planted in | Instructions | Against 4,351,928 |
|---|---|---|
| the handling of bytes, each byte's class once more | 5,161,641 | +18.6% |
| the handling of a tick, 16 more loads | 4,791,928 | +10.1% |
| the end of a stream, 64 more loads | 4,615,928 | +6.1% |
| each effect owed, 64 more loads | 5,889,928 | +35.3% |

So the one program sees each event kind. It sees only what its input reaches, and a
count is not time: cache and branch behaviour do not show in it, and it is the host's
target, not the `no_std` ones. The same tree in another folder, with the dev shell's own
valgrind, gave 4,351,655, 0.006% off. ~~Instructions are not yet held by a check.~~ The
`instructions` check holds them now: budgets.toml [instructions] gives each crate's
count, and `accountable check instructions` fails one that moves more than 1% from it.

| Commit | Instructions | Against 4,351,928 (a1f35b4) |
|---|---|---|
| b7f5960, `accountable measure instructions` (v0.40.4-beta) | 4,279,962 | -1.65% |

No core or domain source changed between a1f35b4 and b7f5960, only their
`clippy.toml` files, and the toolchain's pins (rust-overlay, nixpkgs) are the same.
What moved is `Cargo.lock`, which gained 31 lines, and the measuring tool:
`accountable measure instructions` against valgrind run by hand. The fall is not
traced to either.
