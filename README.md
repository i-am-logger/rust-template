<div align="center">

# my-project

[![Nix](https://img.shields.io/badge/Nix-2b2b2b?logo=nixos&logoColor=white)](https://nixos.org)
[![devenv](https://img.shields.io/badge/devenv-2b2b2b?logo=nixos&logoColor=white)](https://devenv.sh)
[![License: CC BY-NC-SA 4.0](https://img.shields.io/badge/CC%20BY--NC--SA%204.0-2b2b2b?logo=creativecommons&logoColor=white)](LICENSE)

</div>

> Start a Rust project whose architecture can't drift: if a rule breaks, the build
> fails. Six pillars hold it: a domain type system, an event-driven core, enforced
> layering, zero-copy, `no_std` and no `unsafe`.

## What you get

- **A small program in the right shape.** `crates/` holds a line and word
  counter split into its domain, core and driver. `dev-new <name>` makes it yours;
  then replace the counter with your program.
- **Rules that fail the build.** Each pillar below has its checks, and `dev-ci`
  runs them all.
- **A watch.** `devenv up` reruns each check as what it reads changes, with a
  dashboard at http://127.0.0.1:7842.
- **Pre-releases on their own.** Each `development` commit that passes every
  check and moves the version becomes one.

## Start here

This needs x86_64 Linux: the tools build only there, and the checks need systemd,
`unshare` and Linux 6.12 or later. A Mac cannot enter the dev shell.

To make a project of your own, in a copy of this tree with no history:

```bash
git init -b development && git add -A
direnv allow                      # or: devenv shell
dev-new acme-tool                 # the name everywhere, the lock file, the pre-release signer
git commit -m "feat(tool): a first commit"
git branch master                 # the branch releases are made on
releasable init                   # its worktrees, and pre-release
devenv up                         # the watch; this commit becomes a first pre-release
```

The program's own commands, here or in that copy:

```bash
# Enter devenv shell
direnv allow

# Build / run the binary
dev-build
dev-run

# Every gate
dev-ci            # = devenv test
```

`devenv test` runs one pass of every check in `releasable.toml`'s `[watch]`.
Add a check there, and nowhere else.

Formatting is `treefmt` across the whole tree (Rust, Nix, shell), wired
identically into `dev-fmt`, the `format` check, and `dev-commit`.

## The pillars

| # | Pillar | The rule | Its gate |
|---|---|---|---|
| 1 | Type system | Every quantity is a type; illegal programs do not compile | `accountable check budgets`; trybuild cases with passing twins |
| 2 | Event-driven | The core takes events and queues effects for the host to poll: no callbacks, no clock, no I/O | `accountable check arch`; clippy bans; the `chunk_invariance_*` property |
| 3 | Layering | Every crate has a role (`layers.toml`) that says what it may depend on | `accountable check layers`; `cargo hack --each-feature` |
| 4 | Zero-copy | Input is borrowed; no allocation per event; own, don't leak | clippy bans `Box::leak`/`mem::forget`; the allocation test; `accountable check arch` on every type deriving `IntoBytes` |
| 5 | `no_std` | Domain and core build with no std at all | `accountable check arch`; the `bare` check |
| 6 | No `unsafe` | Forbidden in every crate, with no exception | the `forbid` lint; `accountable check arch`; `accountable check macros` |

Every gate runs a positive control first -- a fixture it knows is wrong --
and fails if it does not find the fault, so a scanner that matches nothing
cannot read as a clean tree. `accountable controls` (the `controls` check)
goes further: it plants one violation per gate in a scratch
copy and requires each gate to fail **for the planted reason**.

Each rule in full, the other gates and the measuring tools are in
[CONTRIBUTING.md](CONTRIBUTING.md#gates-and-instruments).

## Layout

| path | role | what |
|---|---|---|
| `crates/my-project-domain` | domain | the type system: quantities, typestate, the event vocabulary |
| `crates/my-project-core` | core | the machine: `handle(Event)`, effects polled |
| `crates/my-project` | bin | the driver: stdin, the clock, stdout |

## Releases

releasable computes the version from the commit types, writes
`CHANGELOG.md` and tags the release, under the policy in `releasable.toml`:
releases on `master`, pre-releases on `pre-release`. Under `devenv up`
each `development` commit that every check passed and that moves the version
becomes a pre-release on its own: `X.Y.Z-beta`, the version its changes reach.
A release on `master` is a person's. Versions are never edited by hand.

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Funding

Solo-maintained, and sponsorship buys maintenance time rather than obligations.
See [FUNDING.md](FUNDING.md) — including how to arrange a commercial licence,
which the NonCommercial clause below makes a separate conversation.

## License

Creative Commons Attribution-NonCommercial-ShareAlike (CC BY-NC-SA) 4.0 International

See [LICENSE](LICENSE) for details.

## docs/rust-rules.md

Every Rust repo vendors `docs/rust-rules.md` byte for byte and imports it on line 1 of its CLAUDE.md, followed by that
repo's own deltas. A repo's docs gate pins the copy by sha256, so a change is made here and taken by template update.
