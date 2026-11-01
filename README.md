# my-project

[![License: CC BY-NC-SA 4.0](https://img.shields.io/badge/License-CC%20BY--NC--SA%204.0-lightgrey.svg)](https://creativecommons.org/licenses/by-nc-sa/4.0/)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

> A Rust CLI project.

## Development

Enter the dev shell with `direnv allow` (`.envrc` → devenv), or run a command
in it with `devenv shell -- <cmd>`.

```bash
dev-run            # run the binary (release)
dev-build          # build (release)
dev-watch          # rebuild and re-run on every change
continuous-ci      # one pass of the check list
dev-commit -m "type(scope): subject" <path>...
```

## Checks

`.config/continuous-ci.toml` is the one list of checks: format, commit subject,
clippy, tests (nextest), doctests, and a check that the dev shell and `nix build`
compile with the same rustc (both read `rust-toolchain.toml`).
`continuous-ci` runs a pass over the working tree, reusing a stored result for
any check whose inputs have not changed; `continuous-ci --all` runs every
check. A new check goes into that list and nowhere else.

## Commits and branches

- Work lands on `development`; pre-releases are made on `pre-release`, final
  releases on `master`.
- Commits go through `dev-commit`, which commits only the named paths after a
  format check of exactly those paths, so several writers can share one
  checkout. There are no git hooks.
- Subjects are `type(scope): subject`. A step of an unfinished piece of work is
  `wip(<piece>): …`; the commit that finishes the piece carries its real type.

## Releases

radicle-release computes the version from the commit
types, writes the changelog and tags the release. The policy is
`radicle-release.toml`.

## Nix

`nix build` builds the binary (`packages.<system>.default`). The flake runs no
test; the checks run in the continuous CI.

## License

Creative Commons Attribution-NonCommercial-ShareAlike (CC BY-NC-SA) 4.0 International

See [LICENSE](LICENSE) for details.
