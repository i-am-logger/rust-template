<div align="center">

# my-project

[![Nix](https://img.shields.io/badge/Nix-2b2b2b?logo=nixos&logoColor=white)](https://nixos.org)
[![devenv](https://img.shields.io/badge/devenv-2b2b2b?logo=nixos&logoColor=white)](https://devenv.sh)
[![License: CC BY-NC-SA 4.0](https://img.shields.io/badge/CC%20BY--NC--SA%204.0-2b2b2b?logo=creativecommons&logoColor=white)](LICENSE)

</div>

> A Rust workspace built on six pillars: a domain type system, an
> event-driven core, enforced layering, zero-copy, `no_std` and no `unsafe` --
> each one a gate that fails the build, not a guideline.

## The pillars

| # | Pillar | The rule | Its gate |
|---|---|---|---|
| 1 | Type system | Every quantity is a type; no raw primitive in a domain or core public API outside a named seam; no `bool` parameter or field; illegal programs do not compile | `cargo xtask budgets`; trybuild cases with passing twins |
| 2 | Event-driven | The core takes events and queues effects for the host to poll: no callbacks, no clock, no I/O; effects do not depend on how input was split | `cargo xtask arch`; clippy bans; the `chunk_invariance_*` property |
| 3 | Layering | Every crate has a role (`layers.toml`) that says what it may depend on; features are additive | `cargo xtask layers`; `cargo hack --each-feature` |
| 4 | Zero-copy | Input is borrowed; no allocation per event; own, don't leak; a record whose bytes cross a boundary is `repr(C)`, little-endian, private, size-pinned, and starts with its kind and version | clippy bans `Box::leak`/`mem::forget`; the allocation test; `cargo xtask arch` on every type deriving `IntoBytes` |
| 5 | `no_std` | Domain and core build with no std at all | `cargo xtask arch`; the `bare` check |
| 6 | No `unsafe` | Forbidden in every crate, with no exception; what needs it is reached through an audited crate that wraps it safely | the `forbid` lint; `cargo xtask arch` |

Every gate runs a positive control first -- a fixture it knows is wrong --
and fails if it does not find the fault, so a scanner that matches nothing
cannot read as a clean tree. `cargo xtask controls` (the last task of
`devenv test`) goes further: it plants one violation per gate in a scratch
copy and requires each gate to fail **for the planted reason**.

### Tests that can fail, and how to measure

| Gate | What it holds |
|---|---|
| `cargo xtask tests` | no test skips itself into a pass; controls state their count (`assert_eq!`, not `n > K`); every `#[ignore]` is listed in `ignores.toml` with its reason |
| `cargo xtask coverage` | every public function of domain and core is called by some test |
| the `mutants-diff` check | every mutant of a changed line in domain or core is caught (cargo-mutants), after every test passes in a copy of the tracked tree (`cargo xtask fresh-tests`); each test runs in a PID namespace (`.cargo/contain-test`), the whole workspace unmutated first, so a mutant that loops forever fails its test and cannot outlive its run, and a machine that refuses one fails the check; line coverage is not a gate |
| the `containment` check | what a mutation run relies on holds (`.cargo/contain-proof`), and the proof is seen failing for each reason; a mutation run also fails, before it tests a mutant and after, if its slowest test took more than a third of nextest's period (`.cargo/test-margin`), since a correct test past the period counts as catching a mutant |
| the `unit` check | the `qa` profile: release speed with overflow checks and `debug_assert!` on; proptest seed pinned |
| the `deny` check | licenses, bans and sources of every dependency |

| Instrument | What it does |
|---|---|
| `cargo xtask arms <rev> <rev>` | builds both revisions from `git archive` at one path and compares the machine code first: byte-identical is neutral, with no timing |
| `cargo xtask bench --arm a=<bin> --arm b=<bin> --aa` | timed launches, order rotated, first round dropped, medians with ranges, an A/A arm; overlapping ranges are no result |
| `MY_PROJECT_STARTUP=1` | the driver prints a mark per startup stage, which `bench` tabulates |

Manual or scheduled: `qa:mutants` (every mutant), `qa:props` (20 000 cases,
fresh seeds), `qa:advisories` (RustSec). Adopting the gates in an existing
workspace: `cargo xtask init` (every budget 0) or `cargo xtask init
--ratchet` (today's counts, which may only shrink, and an `exemptions.toml`
holding the structural rules a workspace without a domain or core crate
cannot meet yet; an entry nothing fails fails too, so it goes when its crate
lands).

The reasoning behind each rule, with its evidence, lives in the rust-pillars
plugin's skills, which `.claude/settings.json` enables for Claude Code sessions
in this repository (after you trust the folder; each person installs it once
with `claude plugin install rust-pillars@rust-pillars --scope project`). The
marketplace is a local rust-pillars checkout, a `directory` source whose `path`
that file names, so nothing is fetched from a network; point it at your own
checkout.

## Layout

| path | role | what |
|---|---|---|
| `crates/my-project-domain` | domain | the type system: quantities, typestate, the event vocabulary |
| `crates/my-project-core` | core | the machine: `handle(Event)`, effects polled |
| `crates/my-project` | bin | the driver: stdin, the clock, stdout |
| `xtask` | tool | the gates |

## Development

```bash
# Enter devenv shell
direnv allow

# Build / run the binary
dev-build
dev-run

# Every gate
dev-ci            # = devenv test
```

`devenv test` runs one pass of every check in `releasable.toml`'s `[watch]`,
and `devenv up` keeps a stream of each running, with a dashboard at
http://127.0.0.1:7842. Add a check there, and nowhere else.

Formatting is `treefmt` across the whole tree (Rust, Nix, shell), wired
identically into `dev-fmt`, the `format` check, and `dev-commit`.

## Releases

releasable computes the version from the commit types, writes
`CHANGELOG.md` and tags the release, under the policy in `releasable.toml`:
releases on `master`, pre-releases on `pre-release`. Under `devenv up`
each `development` commit that every check passed and that moves the version
becomes a pre-release on its own: `X.Y.Z-beta` within the major of the last
release on `master`, `X.Y.Z-beta.N` toward a new one. A release on `master` is
a person's. Versions are never edited by hand.

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Funding

Solo-maintained, and sponsorship buys maintenance time rather than obligations.
See [FUNDING.md](FUNDING.md) — including how to arrange a commercial licence,
which the NonCommercial clause below makes a separate conversation.

## License

Creative Commons Attribution-NonCommercial-ShareAlike (CC BY-NC-SA) 4.0 International

See [LICENSE](LICENSE) for details.
