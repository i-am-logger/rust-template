# Contributing

## Setup

This project uses [devenv](https://devenv.sh) to pin the exact Rust toolchain
(`rust-toolchain.toml`) and tool versions every gate runs with:

```bash
direnv allow   # or: devenv shell
```

Everything below assumes you are inside that shell (or run each command as
`devenv shell -- <command>`).

## Before committing

Run every gate:

```bash
dev-ci
```

`dev-ci` is `devenv test`, which runs one pass of every check in
`releasable.toml`'s `[watch]`, reusing each result already stored for the same
inputs; a check that holds a commit waits for one. `releasable watch pass <check>`
runs one check, and `enterShell` lists
the individual scripts (`dev-fmt`, `dev-lint`, `dev-check`, `dev-test`).

`devenv up` runs the watch: a stream of every check, rerun as what it reads
changes, a dashboard at http://127.0.0.1:7842, and the pre-releases (below).

**Add a check by adding a `[[watch.check]]` to `releasable.toml`, never
anywhere else.** A check that lives in a second place is one that can drift
from the first.

## Examples

Each crate keeps its examples in `examples/`, where cargo finds them, and every
check that builds all targets builds them. An example that needs no input or
device also runs: it is declared in its crate's `Cargo.toml` as
`[[example]]` with `test = true` and holds a `#[test]` that checks what it
computes, so the unit check runs it with the other tests. Domain and core
crates also open their crate docs with a runnable example of their use, which
the doctests check runs.

In a domain or core crate every public item's doc holds an example that runs
and asserts what the doc says: a plain `rust` block, never `ignore` or
`no_run`. A `compile_fail` block may show misuse beside it, but it is not the
example. Every domain type says where its meaning comes from: `[[source: <key> §<where>]]`
with a clause, the key pinned in `docs/research/sources/MANIFEST.toml` with `about = "meaning"`,
or `[[concept: <name>]]`, an entry in `docs/research/concepts.toml` saying what it is a kind of
and what sets it apart. A source about form, such as how to shape a type, may stand beside
either but does not give a type its meaning. `accountable list concepts` reads each concept
aloud; if the sentence is false, the parent is wrong.

## Mutation testing

The `mutants-diff` check tests the mutants of lines changed since the nearest commit
it judged, so a commit it could not judge is compared again with the next one. No
check, task or release step tests every mutant, since a check's cost follows the
size of the change. A mutant no test catches is a survivor: `releasable watch
survivors` lists each with the line it stands on, and each run first tests the open
ones again, so one stays listed until a test catches it, its line is gone, or
`.releasable/equivalent-mutants` says why no test can. What a diff cannot see stays a
limit: a commit that only changes a test makes no mutants, so a weakened test goes
unseen, a line no diff has touched is not mutated, and a first commit, or a line
of commits red back to its first, has nothing to compare with and tests no mutant.

`accountable contain mutants` runs cargo-mutants under nextest's `mutants` profile
(`.config/nextest.toml`), which stops at the first failure, and with
the flags of its `mutant-rustflags`, so a mutant that only leaves something unused is tested
rather than refused by the workspace's lints. End-to-end tests stay in mutation runs
and run last (`[[profile.mutants.overrides]]` in that file): a mutant most tests
catch stops before them, and one only they can notice is still judged. That order saves
time only: it says nothing about which tests are strong. The
compile-fail cases are left out, since they judge no mutant; they run in the `unit`
check.

Every run also tests a mutant no test can reach, and it must be missed. cargo-mutants
runs its unmutated baseline over the mutated crates alone and each mutant over the
whole workspace, in an environment of its own, so a test that fails there for a
reason outside the code fails under every mutant and counts as catching each one.
The run mutates a copy of the tree holding, beside the first file it mutates, a
module of one function named with a token no test can know. A catch of that function's
mutant names the test that fails whatever the code, and the run judges nothing.
Missed, as it must be, it is no survivor. It costs one more mutant in the same run
and no second build (MEASUREMENTS.md, "A mutant no test can reach").

## Gates and instruments

### The pillars in full

| # | Pillar | The rule | Its gate |
|---|---|---|---|
| 1 | Type system | Every quantity is a type; no raw primitive in a domain or core public API outside a named seam; no `bool` parameter or field; illegal programs do not compile | `accountable check budgets`; trybuild cases with passing twins |
| 2 | Event-driven | The core takes events and queues effects for the host to poll: no callbacks, no clock, no I/O; effects do not depend on how input was split | `accountable check arch`; clippy bans; the `chunk_invariance_*` property; the `machine` fuzz target's body (`fuzz/bodies/machine.rs`), which the `unit` check runs on every input kept under `fuzz/corpus/machine` and `fuzz/regressions/machine` (`fuzz_regressions`) |
| 3 | Layering | Every crate has a role (`layers.toml`) that says what it may depend on; features are additive | `accountable check layers`; `cargo hack --each-feature` |
| 4 | Zero-copy | Input is borrowed; no allocation per event; own, don't leak; a record whose bytes cross a boundary is `repr(C)`, little-endian, private, size-pinned, and starts with its kind and version | clippy bans `Box::leak`/`mem::forget`; the allocation test; `accountable check arch` on every type deriving `IntoBytes` |
| 5 | `no_std` | Domain and core build with no std at all | `accountable check arch`; the `bare` check |
| 6 | No `unsafe` | Forbidden in every crate, with no exception; what needs it is reached through an audited crate that wraps it safely | the `forbid` lint; `accountable check arch`; `accountable check macros` |

### Tests that can fail, and how to measure

| Gate | What it holds |
|---|---|
| `accountable check tests` | no test skips itself into a pass; controls state their count (`assert_eq!`, not `n > K`); every `#[ignore]` is listed in `ignores.toml` with its reason |
| `accountable check coverage` | every public function of domain and core is called by some test, and a doctest is not one (D3): a doctest illustrates, and behaviour is held by a unit or integration test that nextest runs, which is what a mutation run runs; limit: a call is found by its name, and only in crates holding `pure`; in every crate `mutants-diff` holds it for the lines a commit changes, as a mutant only a doctest would catch is missed |
| the `event-waits` check | a wait ends on its event, never on a poll, a sleep or a timer alone (D2): a test whose event cannot come fails at once, on a second event that always comes (a child's exit, a channel closing, EOF), and a deadline as a backstop goes through `event_within` (`crates/my-project/tests/support/wait.rs`) alone. Every `clippy.toml` refuses the 20 std timed waits and polls in `lints/waits/timer.rs`, a test that fails only by its timer beside a spin, and nothing else there; its twin `event.rs` fails at once; `deadline.rs`, waiting through `event_within`, is clean and ends at once on a closed sender; with its expect taken out, `event_within` is refused for its `recv_timeout` alone; the check is seen failing with one ban taken out; a new project keeps it, as the `new-project` check runs it after the rename; limit: the tokio bans cannot be shown firing, as tokio is not in the graph |
| the `ban-suppressions` check | no line added since the last commit that passed expects `clippy::disallowed_methods`, or a group holding it, outside the helper functions it names, each holding one (`event_within`, D2; `send` and `signal_child`, D5), or sets it below deny in a `Cargo.toml`, and each expect in those files sits in its named function; seen finding a planted suppression, and placing a planted expect in its function, first; a base it cannot read, or a git that fails, fails it, its own read seen refused first on a base that does not exist (`.cargo/base-diff`); each added line is read under its file by `.cargo/added-lines`, so a line starting with `++ ` is judged, a planted one first |
| the `signal-holds` check | a test signals only what it holds (D5): under each `clippy.toml`, clippy refuses every way to name a process by ancestry or to signal one by its number in `lints/signals/ancestry.rs`, `pidfile.rs` and `deathsig.rs` (a parent read under the one expect D5 allows, then signalled), and nothing else; the twin `held.rs` (`Child::kill`) and the tests of `signal_in` and `signal_child` pass; seen failing with the `kill_process` ban taken out, and with the helper's expects taken out, refused at exactly the lines its expects stood over |
| the `signal-targets` check | where clippy cannot see (D5): no line added since the last commit that passed runs kill, pkill, killall or fuser from Rust, stops a unit by its name, hands `signal_in` a parent, holds a shell kill in a Rust string other than a one-line script's `kill $$` that forks nothing, kills from a shell file, at a command start or in a quoted string, anything but a coproc it holds, a job (`%N`) or `$$` in a script that forks nothing (never a number from `$!`), or names `cgroup.kill` (`.cargo/signal-targets`); each case in `lints/signals/scan/` refused for its reason first, and each twin not; a base it cannot read, or a git that fails, fails it, its own read seen refused first on a base that does not exist (`.cargo/base-diff`); each added line is read under its file by `.cargo/added-lines`, where a header lies only between `diff --git` and its `+++` line, so a line starting with `++ ` is judged (`plus.sh`); limit: a verb on another line, a raw-string script (refused whole), and what a variable holds when the kill runs |
| the `units-collected` check | every unit a test or a check starts is unloaded when it ends (D4): no line added since the last commit that passed starts one with `systemd-run`, from a shell file or from Rust, without `--collect` on that line (`.cargo/units-collected`); each case in `lints/units/` refused first, and each twin not; a base it cannot read, or a git that fails, fails it, its own read seen refused first on a base that does not exist (`.cargo/base-diff`); each added line is read under its file by `.cargo/added-lines`, so a line starting with `++ ` is judged (`plus.sh`); limit: a `--collect` on another line of the same command |
| the `mutants-diff` check | every mutant of a line changed since the nearest commit the check judged, in any crate, is caught (cargo-mutants) or decided equivalent by a line of `.releasable/equivalent-mutants` with a reason, read as releasable reads it, so a decided survivor whose line a later commit touches stays green (one decided and one undecided seen first: only the undecided is named, and the check is red), and each one missed is listed by `releasable watch survivors` until a test catches it or a decision closes it, after every test passes in a copy of the tracked tree (`cargo watch-tests --fresh`, the default of `[contain] fresh`); each test runs as a run of its own (`accountable contain mutants`), the whole workspace unmutated first, so a mutant that loops forever fails its test and cannot outlive its run, and a machine that cannot give a test its run fails the check; a base it cannot read, or a git that fails, judges nothing, its own read seen refused first on a base that does not exist (`.cargo/base-diff`); line coverage is not a gate |
| the `containment` check | what a test run relies on holds (`accountable contain`, from the runners accountable ships): each test a run of its own (`releasable run`, D4), in a slice bounded by `budgets.toml`'s `[tests] memory-max` with no swap, so a test that allocates without end is killed by SIGKILL at the bound, not at its timer, and leaves no failed unit in the service manager; a background child, or one in a session of its own, ends with its test, nextest's SIGKILL included; a test runs inside the run that started its runner, and every slice the proof makes is under that run's (`RELEASABLE_RUN_SLICE`), so the machine's account of runs holds it; and a kill the test aims at the process that started its runner fails and that process lives (D5, Landlock's signal scope); each example of a merged doctest bundle runs in a process of its own, and no program the runner runs is handed a doctest bundle's path it inherited (D6), or a jobserver address (`CARGO_MAKEFLAGS`, `MAKEFLAGS`, `MFLAGS`) whose descriptors a run of its own does not hold; each runner refuses a `TMPDIR` that is not the run's own folder, `RELEASABLE_RUN_TMP` (D7), a test's runner one not inside it; a planted test that allocates without end, in nextest's mutants profile, is killed so and its twin passes, inside a slice of twice the bound, under the run the check runs in, whose peak shows a runner with no bound; and the proof is seen failing for each reason; a catch by timeout stands only if the test passes unmutated and the mutant overruns again, since a correct test past the period counts as catching a mutant, and a run with one that does not stand judges nothing, whatever else it found; each catch names its test in the check's log |
| the `unit` check | the `qa` profile: release speed with overflow checks and `debug_assert!` on; proptest seed pinned; every test a run of its own, in its memory bound (`accountable contain test --`), as in `properties`, `doctests` and a mutation run; limit: a test run outside these checks, which D7 rules out, is not bounded |
| `crates/my-project/tests/signing.rs` | no test can sign with a key of this machine: `.cargo/config.toml` gives what cargo runs no global or system git config, no agent, a gpg home under `target/` that holds no key, and a signer that always refuses (openpgp, x509 and ssh), whatever a repository's own config says. A test that needs a signer names it in its own line, `git -c gpg.program=...`. `cargo run` gets it too, so a real release runs a built binary. Outside it: a shell script a check starts directly, a test that calls `gpg` itself, a `cargo <external subcommand>`'s own process, and `--manifest-path` from another folder, which gives no error since cargo reads this file from where it runs |
| the `records` check | the release records are what the release tags say, and pre-releases are signed by the machine's signer (`[signing.pre-release]` says `signer = "machine"` and names no path; the machine declares it in `releasable/signing.toml` under `$XDG_CONFIG_DIRS`, where a service's own account holds the key; never the owner's card), its signers tracked in `.releasable/allowed_signers`; `dev-new` lists the key the machine declares, and on a machine that declares none lists no signer, so making and checking a project work anywhere; the `new-project` check sees both machines under a home of its own; limit: a pre-release waits until the machine's signer names the repository, and `releasable check` holds tags only where the release records are, on the pre-release branch |
| the `new-project` and `new-project-inputs` checks | `dev-new` makes a project from a copy of the template, on a fixture machine with no signing service and on one with a service key, and what the rename can break still checks; on a cargo cache that lacks the workspace's crates it refuses before changing anything, a planted empty cache first; it copies exactly the files its key holds, so a file outside them cannot change its verdict, and runs only when one moves: its paths, which hold what the project's own checks and its docs gate read, and every file naming the template's crates, which `new-project-inputs` holds to them on each commit, over the lines added since the last commit that passed, failing on a base it cannot read or a git that fails, its own read seen refused first on a base that does not exist (`.cargo/base-diff`), each added line read under its file by `.cargo/added-lines`, so a line starting with `++ ` is judged, a planted one first |
| the `offline-shell` check | the dev shell enters with no network (`unshare -rn`), from what the store and `devenv.lock` hold, so shell entry fetches nothing, with the devenv the watch enters with; a lock that moves one input to a revision the store lacks is refused first; it judges this machine's store, and runs when `devenv.yaml`, `devenv.lock`, `devenv.nix`, `nix/` or `rust-toolchain.toml` moves |
| the `shell-env` check | a caller's exported target linker and runner do not reach the dev shell, and a linker devenv's own `env` declares does (`nix/clean-env.sh`): it reads the environment the shell hands its command, in the tree and in a copy that plants a linker in devenv's `env`; it reads the variables, not a build through them, and runs when `devenv.yaml`, `devenv.lock`, `devenv.nix` or `nix/` moves |
| the `coverage-tools` check | the dev shell's toolchain carries LLVM's coverage tools (`llvm-tools-preview` in `rust-toolchain.toml`), which per-mutant test selection reads per-test coverage through: `cargo llvm-cov show-env` finds them, and `llvm-profdata` and `llvm-cov` run from the sysroot; a copy whose toolchain lists no `llvm-tools-preview` is refused first, and it runs when `devenv.yaml`, `devenv.lock`, `devenv.nix`, `nix/` or `rust-toolchain.toml` moves |
| the `watch-tests` check | the dev shell's `cargo watch-tests` (from the cargo-watch-tests input) runs tests and judges them: one pass (`--once`) over a package of one failing test exits 1 and names it, and over its twin exits 0, each package with no dependency in the check's scratch; it runs when `devenv.yaml`, `devenv.lock` or `devenv.nix` moves |
| the `properties` check | the properties of the crates a commit changed and what depends on them, at 20 000 cases, with a seed from its content; on red it says whether the same seed fails at the parent, and a failure stays in `unit` once its regressions file is committed |
| the `clippy` check | every clippy group, the restriction lints and what rustc leaves off, at 0 findings; each lint left out says why in `lints/EXCLUDED.md` |
| the `lint-plants` check | each lint `[workspace.lints]` names fires, as an error, on its plant in `lints/plants` (a fault it must catch), and a lint with no plant fails unless `lints/EXCLUDED.md` lists it as denied with no plant possible, where each one listed must stay denied; what is left out says why there; limit: a group is shown by one member, and a lint by one form of its fault |
| the `deny` check | licenses, bans and sources of every dependency |
| the `advisories` check | every dependency against the RustSec database at the revision in `advisory-db.rev`, with no network, one planted advisory per registry crate in `Cargo.lock` seen red first (the audited graph can leave out a locked crate); a new advisory reaches nothing until a commit moves that revision |
| the `budget-raises` check | a budget is raised in the commit that needs it, and that commit's message names each raise in a line of its own, `<table>.<key>: <old> → <new>, <why>`: each commit since the nearest that passed, against its parent; an integer budget a table leaves out is 0, so adding one is a raise from 0, and a size compares in bytes; a first commit, or one whose parent has no `budgets.toml`, starts the budgets; seen first in a repository of its own, an integer budget and the memory bound raised with no line, and with lines that give no reason, refused, and the same raises named with a reason, and a budget lowered with no line, passed; a name is its TOML key path, read with its quotes taken off on both sides, so a line may quote any key or none (`crates."my-crate"."clippy::as_conversions"` and `crates.my-crate.clippy::as_conversions` are one name); it reads the forms a `budgets.toml` is written in (table headers of bare or quoted names, bare or quoted keys, lists over one line or several) and refuses a line in any other, whether the file is TOML at all being the budgets gate's to judge; the plants are in a quoted table and key with a list over several lines |

| Instrument | What it does |
|---|---|
| `crates/my-project-core/benches/instructions.rs` | a fixed input through every event kind, for `valgrind --tool=cachegrind --cache-sim=no`: the same number each run on a busy machine, where seconds cannot see a 6% rise. ~~By hand so far~~ Held within 1% of budgets.toml [instructions] by the `instructions` check; a project with a crate holding `machine` keeps one such program |
| `accountable measure arms <rev> <rev>` | builds both revisions from `git archive` at one path and compares the machine code first: byte-identical is neutral, with no timing |
| `accountable measure bench --arm a=<bin> --arm b=<bin> --aa` | timed launches, order rotated, first round dropped, medians with ranges, an A/A arm; overlapping ranges say "can't tell", never "no cost" |
| `MY_PROJECT_STARTUP=1` | the driver prints a mark per startup stage, which `bench` tabulates |

Adopting the gates
in an existing workspace: `accountable init`
(every budget 0) or `accountable init --ratchet` (today's counts, which may only
shrink, and an `exemptions.toml` holding the structural rules a workspace
without a domain or core crate cannot meet yet; an entry nothing fails fails
too, so it goes when its crate lands).

The reasoning behind each rule, with its evidence, lives in the accountable
plugin's skills, which `.claude/settings.json` enables for Claude Code sessions
in this repository (after you trust the folder; each person installs it once
with `claude plugin install accountable@accountable --scope project`). The
marketplace is a local accountable checkout, a `directory` source whose `path`
that file names, so nothing is fetched from a network; point it at your own
checkout.

## Branches

All work lands on one shared `development` branch; there are no feature or
per-writer branches. Pre-releases are made on `pre-release`, releases on
`master`.

## Commits

Commit with `dev-commit`, never plain `git commit`:

```bash
dev-commit -m "type(scope): subject" [-m "paragraph"]... <path>...
```

It commits only the named paths, after a `treefmt --fail-on-change` check of
exactly those paths, so several writers can share one checkout: nothing else
that is staged or changed is touched. There are no git hooks, since a hook
framework sets every unstaged change aside while it runs.

Subjects are [Conventional Commits](https://www.conventionalcommits.org/) with a
scope, and releasable reads them to compute the next version:

- `wip(<piece>):` → a step of unfinished work; no version move, not in the
  release notes
- `feat:` → minor
- any other type → patch
- `!` after the scope, or `BREAKING CHANGE:` in the body → major (minor before
  1.0)

Each commit moves the version by its own level. Only the commit that finishes a
piece (code, tests and docs) carries its real type, and its subject says what
the whole piece gives.

## Releases

releasable makes the releases under `releasable.toml`: it writes the
version into `Cargo.toml` and the entry into `CHANGELOG.md`, and tags
`v<version>`. Do not bump versions or edit `CHANGELOG.md` by hand.

Pre-releases are automatic: under `devenv up`, each `development` commit
that every check passed and that moves the version becomes a pre-release on
`pre-release` (`X.Y.Z-beta`, the version its changes reach), made in the
worktree `releasable init`
checks `pre-release` out in (`[release] worktrees`). A `wip` commit moves no
version, so it makes none.
A release on `master` is a person's: `releasable prepare --no-patch --from
<pre-release tag>` in the `master` worktree, then `releasable publish`.

## Contributing from outside

A commit by someone outside the project's own team is signed off: its last
paragraph is a `Signed-off-by:` line with the author's name and email, which
`dev-commit` takes as its last `-m`:

```bash
dev-commit -m "type(scope): subject" -m "paragraph" -m "Signed-off-by: Name <email>" <path>...
```

The sign-off certifies the [Contribution Certificate](CERTIFICATE.md) as
`CERTIFICATE.md` reads at the commit the contribution is based on. A file's
licence is the one it names or, where it names none, the one in `LICENSE`. The
team's own commits carry no sign-off.

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).
