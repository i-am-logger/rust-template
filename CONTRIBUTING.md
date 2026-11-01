# Contributing

## Setup

This project uses [devenv](https://devenv.sh) to pin the exact Rust toolchain
and tool versions every gate runs with:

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

`dev-ci` is `devenv test`, which runs the `tasks."test:*"` set defined in
`devenv.nix`. If you want to run one piece while iterating, `enterShell` lists
the individual scripts (`dev-fmt`, `dev-lint`, `dev-check`, `dev-test`).

**Add a check by adding a task in `devenv.nix` and naming it in `enterTest`,
never anywhere else.** A check that lives in a second place is one that can
drift from the first.

## Branches

All work lands on one shared `development` branch; there are no feature or
per-writer branches. Pre-releases are made on `pre-release`, final releases on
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
scope, and radicle-release reads them to compute the next version:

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

radicle-release makes the releases under `radicle-release.toml`: it writes the
version into `Cargo.toml` and the entry into `CHANGELOG.md`, and tags
`v<version>`. Do not bump versions or edit `CHANGELOG.md` by hand.

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).
