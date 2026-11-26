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

### D2. A wait ends on its event, never on a poll, a sleep or a timer alone

A test that waits for an event fails, when the event cannot come, on a second event
that always comes: a child's exit, the channel's other end closing, EOF. It never
fails by a timer running out, and nothing loops to look again. A deadline is allowed
as a backstop on a wait that ends on its event, and only through one helper,
`event_within` in `crates/my-project/tests/support/wait.rs`: the next event on a
channel, `Missed::Closed` at once when its sender's end closes, or
`Missed::Deadline` once the stated deadline passes. Every timed wait and poll of std
is banned in each `clippy.toml`. The `event-waits` check shows each one refused in
`lints/waits/timer.rs`, a test that fails only when its timer runs out, beside a spin
that polls for its reply, and nothing refused through `event_within`. The
~~`wait-deadlines`~~ `ban-suppressions` check (the same check, named for both helpers
since D5) holds `event_within` as the one place a wait expects the lint.

**Evidence:** in releasable (radicle-release `1ad87b4`), 9 tests that failed only by their timer were made to fail on the run they saw, and the same mutants' test time went from 621 s to 136 s: each mutant those tests caught had waited out a timer. Polling is ruled out on the owner's word, "polling is an anti pattern in realtime event driven system", and the same rule allows a stated deadline on a blocked wait.

**Cost:** a test is designed with its second event: the code under test owns a sender it drops, a child it waits on, a stream it reads to EOF. Production code is held to it too.

**Reverses if:** ~~a wait has no second event that always comes: expect `clippy::disallowed_methods` at that line, with the reason.~~ Replaced (wait-deadlines, now `ban-suppressions`): an expect outside `event_within` is refused. A wait that needs another shape of deadline, such as on a child's exit or a socket's read, is written beside `event_within` in the same module, and the ~~`wait-deadlines`~~ `ban-suppressions` check counts it.

### D3. A doctest illustrates; a test that nextest runs holds the behaviour

A function's behaviour is held by a unit or integration test, which nextest runs and
so does a mutation run. A doctest shows how to call it, and holds nothing.
`accountable check coverage` counts calls in test code alone (`tests/` and
`#[cfg(test)]`), so a public function of domain or core that only a doctest calls is
refused. In every crate, and at every visibility, `mutants-diff` holds it: it runs
nextest (`.cargo/mutants.toml`), which runs no doctests, so a mutant only a doctest
would catch is missed, and the commit is red; limit: the lines a commit changes.

**Evidence:** in cargo-watch-tests (`e31f7e3`), several pure functions were tested only by doctests, which its mutation run under nextest did not run, so each of their mutants counted as missed. With unit tests, and five functions that read the process's environment split into pure ones, the caught mutants of `run.rs` and `cargo.rs` went from 32 of 124 to 93 of 121. Here, a public function of core that only a doctest calls is refused by `accountable check coverage`, and passes once a unit test calls it.

**Cost:** the example in a doc comment is written again as a test.

**Reverses if:** a mutation run comes to run doctests too.

### D4. Every test has a memory bound, and a runaway ends at it

Each test binary runs as a run of its own (`releasable run`, through
`contain-test` and `bound-test`, runners `accountable contain` ships): a systemd unit in a slice of its own
whose `MemoryMax` is `budgets.toml`'s `[tests] memory-max`, with no swap, in the unit,
properties and doctests checks and in a mutation run. A test that allocates without end
is killed by SIGKILL at the bound, and nextest reports it failed, so a mutant it ran
under counts as caught. When the runner ends, however it ends (nextest's SIGKILL to its
group included), everything the test started ends with it, a program in a session of
its own included. The bound is a value the project declares, from its largest per-test
peak and a margin (`MEASUREMENTS.md`); a tool that starts this project's tests reads it
there. Each test's slice sits in the slice of the run that started it, so the run's own
bound holds its tests too. Every unit a test or a check starts is unloaded when it ends, however it
ends (`systemd-run --collect`, held by the `units-collected` check): a unit killed at
its bound would otherwise stay loaded as failed, and the service manager would report
itself degraded until someone reset it.

**Evidence:** on 2026-11-05 at 23:01 a mutant of a list's ordering that pushed without end ran in 32 tests at once, each bounded only by its timer, which ended them at 341 to 351 s. With no memory bound on them, and shielded from the kernel's out-of-memory killer by the machine's configuration, they and the machine's other work filled RAM and swap, and systemd-oomd ended the desktop session. Here the planted test that allocates without end is killed in 0.171 s at a `1G` bound, where nextest's mutants timer would have ended it at 30 s.

**Cost:** a machine with no user service manager, or with a kernel before Linux 6.12 (Landlock's signal scope, D5), runs no tests here; a test that needs more than the bound fails until the bound is raised, ~~in a commit of its own that says why~~ in the commit that needs it, whose message names the raise, as every budget is raised (`budgets.toml`, the `budget-raises` check).

**Reverses if:** cargo or nextest bounds a test's memory itself: the bound moves to its configuration, and the runner goes.

### D5. A test signals only what it holds

A test, a fixture or a test helper sends a signal only to a process it holds: its own
un-reaped `Child`, through `Child::kill`, which sends nothing once the child has been
waited on, and before that names a process whose number nothing else can take, as a
child not yet waited on holds it even after it ends (std 1.99.1,
`library/std/src/sys/process/unix/unix.rs:993-1010`); or a process inside the test's own
cgroup, through `signal_in` in `crates/my-project/tests/support/signal.rs`, which
opens a pidfd on the process, refuses it unless its cgroup is the test's own or one
under it, and signals through that pidfd; or its own `Child` with a signal other than
SIGKILL, through `signal_child` in the same helper, which reads the child's status
once (`try_wait`: once the child has been waited on, std answers from the status it
kept, with no system call, std 1.99.1 `library/std/src/sys/process/unix/unix.rs:1042-1045`),
refuses a child that has been waited on, and otherwise signals through a pidfd opened
after that read, while the child, ended or not, still holds its number. Both hold the
same limit as `Child::kill`: a process that ignores `SIGCHLD`, sets `SA_NOCLDWAIT`, or
waits for any child reaps a child behind std's back. A process is never named by
ancestry (a parent), a pid file, or a scan by name, argument or folder, and
`cgroup.kill` is never written. The one read of a parent allowed is the check that
follows `PR_SET_PDEATHSIG`, since "If the parent thread and all ancestor subreapers
have already terminated by the time of the PR_SET_PDEATHSIG operation, then no
parent-death signal is sent to the caller" [[source: linux-pr-set-pdeathsig §DESCRIPTION]].
The parent is given by the spawner, its own pid at spawn, as an argument (as
`--parent`), the one form allowed; a pid the child reads for itself only moves the
race earlier, since a parent that ended before that read leaves it naming a
subreaper. An environment variable would reach a grandchild unless every command
the reader spawns removes it, so a project that needs that form brings, in the same
commit, a check that each such command removes it and a test of its spawner showing
a grandchild does not inherit it. The request comes first, then the parent read
and compared with the given pid; later reads (one on each signal) compare with it
too, and a read parent goes to nothing but `==` or `!=`: never a signal,
`pidfd_open` or anything else. A program run with no spawner is given no parent and
reads none; a parent that ends before the request then goes unnoticed (a limit), and
its first signal is an ordinary stop, which its help says. Every program that spawns
another under this rule passes `--parent`, held by a test of that spawner's own
command line, since a supervised run is the case the rule exists for: a supervisor
that ends takes its child with it. A child that runs inside a unit which ends when
its spawner ends is given no `--parent`: the unit ends it, setsid escapes included,
which a parent-death signal does not reach, and the spawner's test shows it by ending
the spawner and seeing the child gone. A project whose program makes that request holds the
read in one function, listed by name in the
`ban-suppressions` check; `lints/signals/deathsig.rs` shows the read allowed there,
and a parent read so and then signalled refused all the same. Every way to name a
parent or to signal by number is banned in each `clippy.toml`; the `signal-holds`
check shows each refused in `lints/signals/`, and nothing refused through the
helper. The `signal-targets` check refuses what clippy cannot see: kill, pkill,
killall and fuser started from Rust, a unit stopped by its name, a parent handed to
`signal_in`, ~~and a kill in a shell file of anything but what that file holds from
`$!` or a coproc~~ (a number from `$!` is not held: bash reaps a background job when it
ends, and a kill of the number then reaches whatever took it; replaced by:) a kill in a
shell file, at a command start or inside a quoted string, of anything but a coproc
the file holds, a job (`%N`), or `$$` in a script that starts no subshell or
background job, and a shell kill in a Rust string other than a one-line script's
`kill $$` that forks nothing. A word after a kill is a message only where no kill can
take it: in a Rust string, and in a shell string nothing runs. Elsewhere it is a name,
which util-linux's `kill` accepts. `contain-proof` signals its test's group by number only
while a member of the group blocks on a pipe the proof holds open, so the number
names that group throughout. The `ban-suppressions` check holds the helper's `send`,
the one signal through a pidfd, and `signal_child`'s one read of a child's status as
the only places the ban is expected, each by name. The `budgets` check counts a
crate's `#[expect]` attributes under its `src/` alone, in that crate's `expect_attr`
budget: the template's sit in test support and count in none, while a project whose
program signals carries them in that crate's `expect_attr` in `budgets.toml`.

What a test's signal can reach is the second layer: ~~today the PID namespace of
`contain-test`, where no process outside the test has a number the test can
name~~ replaced by Landlock's signal scope. Each test runs as a run of its own
(`releasable run`, through `bound-test`), whose command is confined before it
starts so that a signal "can only reach out to processes within the same Landlock
domain or in a nested Landlock domain" [[source: linux-landlock §IPC scoping]]: a kill
the test aims at a process outside its run, by a number reused or misread, fails with
`EPERM` and the process lives, while what the test started, a unit it starts with
`systemd-run --scope` included, it can still signal. The `containment` check holds it:
a test under the runner sends SIGTERM to the process that started its runner
(`outside.sh`, which `accountable contain` ships), the kill must fail and that process must live, and a
runner with no scope is refused for it.

**Evidence:** on 2026-11-06 at 11:23:26, in another repository's mutation run, a test
sent SIGKILL to its command's parent, a number it read from `/proc`. Under the mutant,
the process that held the command had already ended, so the command had been
reparented to the user's service manager, and every user service of the session
ended. Its runner gave each test a unit of its own but no PID namespace, so nothing
stopped the signal there. Under bash 5.3.15, traced with strace, `kill "$job"` with
`job=$!` called kill() on the number after the background job had ended and been
reaped, while `kill %1` on the same ended job made no kill() call.

**Cost:** a test that must end a process it did not start as a `Child` starts it
inside its own cgroup; a test that drives units of its own signals them through the
`Child` that started them. The confinement sets no_new_privs, so a setuid or
file-capability program a test runs gains no privilege (releasable v1.56.13-beta,
its `confine_signals`).

**Limit:** ~~the PID namespace and the scan~~ the signal scope and the scan do not
cover D-Bus: a test that reaches the user bus can still stop a unit by its name, which
only the `signal-targets` check sees, and only on one line. Nor does the scope cover
a process inside the test's own run: a test can signal what it started, held or not,
which the first layer alone governs.

**Reverses if:** ~~the runner confines a test's signals by the kernel (Landlock's
signal scope) with the PID namespace gone: the second layer moves there, and the
`containment` check holds it.~~ Taken (Landlock, in the runner). A test signals a
process outside its run under the runner, through the bus or otherwise, and the
`containment` check does not go red: the second layer moves to what stops it.

### D6. A doctest runs in a process of its own, as rustdoc documents

A merged doctest bundle (edition 2024) that the test runner starts runs each example
in a process of its own, as "Whether doctests are merged or not, they are run in
their own process" [[source: rustdoc-documentation-tests §standalone_crate]]. rustdoc
gives a bundle its own path in `RUSTDOC_DOCTEST_BIN_PATH` when it runs the bundle
itself, and the bundle then starts itself once per example; through a runner it gives
none, and the bundle runs every example as a thread of one process. So
`contain-test` gives the bundle its path: it removes the variable from every
program it runs, then sets it to the program, `$1`, when the program holds two strings
rustdoc writes in a bundle, `RUSTDOC_DOCTEST_RUN_NB_TEST` and `No rustdoc doctest
environment variable provided`. The bundle removes the variable before its examples
run, so nothing under it inherits one. The `containment` check holds it: a bundle of
two examples run through the runner reports two process ids, and a program the runner
runs sees no path it inherited; a runner without either line is refused for it.

**Evidence:** measured with rustc 1.99.1 on a bundle of 3 examples that each record their process id: 3 processes with no runner, 1 with a runner that only runs the program, 1 with `contain-test` before this, 3 with it. The bundle's code, embedded in the `rustdoc` binary, reads the variable, removes it and starts itself with `RUSTDOC_DOCTEST_RUN_NB_TEST` per example, and without it prints "WARNING: No rustdoc doctest environment variable provided so doctests will be run in the same process". This template's own doctests printed that warning in 2 of their 3 bundles, and none since. In another repository, examples that changed the process's folder raced, and two that wrote a program and ran it failed with "Text file busy", an exec racing a write in another thread of the same process. `--merge-doctests=no` needs `-Z unstable-options` on stable.

**Cost:** the runner reads each program it runs for the two strings: 1.9 to 2.1 ms on this template's largest test binary (5.0 MB), where `releasable run` itself takes about 30 ms. The doctests check's wall time was not told apart from before (`MEASUREMENTS.md`). The variable and the strings are rustdoc's own, not a stable interface: a toolchain that renames them turns the `containment` check red.

**Limit:** a test binary whose own text holds both strings is given its path too, and a merged bundle it starts other than through rustdoc or this runner would inherit that path.

**Reverses if:** rustdoc gives a bundle its path through a runner too, or its book stops promising a process per doctest: the runner's lines go.

### D7. A run's scratch lives only in the run's own folder, and heavy work runs as a watch job

Tests, mutation runs and checks run as jobs of the watch (`devenv test`, `releasable
watch pass <check>`, the watch's streams), never by hand. Each such run gets a
temporary folder of its own as `TMPDIR` from releasable, which removes it when the run
ends, however it ends: its owner is a lock the kernel lets go when the run's holder
ends, and a sweep at the next start reclaims the folder of a run killed outright. So a
script or test makes its scratch only under `TMPDIR` (`mktemp -d`, `std::env::temp_dir`,
`tempfile::tempdir`), never under a fixed path, the repository's `target/`, or `/tmp`
by name: what it makes there goes when the run goes, and nothing else has to. The
features check builds its copy of the tree there, and the containment check its
planted runners; ~~the one control that needs a folder inside the workspace points
`TMPDIR` at `target/` itself~~ the control that needs a run's folder inside a
workspace makes both inside the check's own folder (replaced once the runners
refused any `TMPDIR` but the run's, which `target/` is not).

An exit trap is no substitute: a SIGKILL runs none, so what removes a run's scratch
is the run's folder, not the script that made it.

What enforces it:

- The runners `accountable contain` ships (`contain-test`, `contain-proof`,
  `contained-mutants`)
  refuse a `TMPDIR` that is not the run's own (`run-scratch`): the folder
  releasable names in `RELEASABLE_RUN_TMP` must exist, and a runner that starts a
  run's work (`contain-proof`, `contained-mutants`, `contain-test --all`) needs
  `TMPDIR` to be it, while a test's runner, handed a folder made inside it, needs
  `TMPDIR` inside it. Every command the watch runs is given the folder as both
  (releasable v1.61.2-beta); `releasable run` passes its starter's through, so a
  run inside a check names the check's. In the containment check, a `TMPDIR` under
  `/tmp`, the variable unset, a variable naming another folder, a folder that is
  gone, and a run's folder inside a workspace are each refused for it, a test's
  runner takes a folder inside the run's, and `contain-test --all` and
  `contained-mutants` refuse one that is not the run's itself. The runners hold no
  exit trap. ~~Not yet in force: no releasable release names the folder yet; until
  one does, the runners keep their exit traps.~~ In force since releasable
  v1.61.2-beta named the folder.
- `accountable check scratch`, specified here for accountable to build:
  - It reads the lines a commit adds, as `signal-targets` does: shell files the
    repository runs (`.cargo/*`, `scripts/`, `lints/` shell plants excluded),
    `releasable.toml` and `devenv.nix` script bodies, and Rust test code (`tests/`,
    `#[cfg(test)]`).
  - It refuses, in shell: `mktemp` given a folder (`-p`, `--tmpdir=`, or a template
    holding `/`) whose root is not `$TMPDIR` or a variable the same file assigned from
    a `mktemp -d` that names none; a literal path under `/tmp`, `/var/tmp`,
    `~/.cache`, `$HOME/.cache` or `target/` that a command writes or makes a folder
    in; `TMPDIR=` set to anything but such a variable.
  - It refuses, in Rust test code: `tempfile::Builder::tempdir_in`, `tempfile_in`,
    `TempDir::new_in` or `NamedTempFile::new_in` given a literal path, and a literal
    `"/tmp"` or `"/var/tmp"` path.
  - Plants, each refused for its reason: `mktemp -d ~/.cache/rt/mXXXXXX` (the
    incident), `mktemp -d "$PWD/target/x.XXXXXX"`, `mktemp -d /tmp/x.XXXXXX`,
    `mktemp -p /var/tmp`, `TMPDIR=/tmp`, `tempfile::Builder::new().tempdir_in("/tmp")`,
    `Path::new("/tmp/x")`. Twins, each passing: `mktemp -d`, `mktemp -d
    "$TMPDIR/x.XXXXXX"`, `d=$(mktemp -d); mktemp -d "$d/XXXXXX"`,
    `tempfile::tempdir()`, `std::env::temp_dir()`.
  - Limit: a path built from pieces at run time, and a folder a program makes for
    itself; the runners' refusal holds those at run time.

**Evidence:** on 2026-11-06, `~/.cache/rt` held 138G from six killed mutation runs of
another repository, whose wrapper made its scratch with `mktemp -d
~/.cache/rt/mXXXXXX` and removed it only in an exit trap, which a SIGKILL skips;
85G of it was from the run killed at 11:23:26. Nothing could reclaim them, since they
lay outside releasable's folder and carried no owner, so a person had to remove them.
The owner asked, "so how come i need to manually delete 138GB?", and said of running
heavy work outside the watch, "i would not run by hand". This template's own checks
had left 19 folders, 34M, under `target/` from runs stopped in flight. A command the
watch runs is given `~/.cache/releasable/tmp/<run>` as `TMPDIR` (seen for a mutation
run); a by-hand `releasable run` gives none (v1.58.0-beta).

**Cost:** no test, mutation run or check by hand. A run's scratch stays until the
run ends, so a long run that loops a script holds all of it until then.

**Reverses if:** a run's folder outlives its run, a killed run's missed by the sweep:
then scratch moves to whatever ends with the run.
