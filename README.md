# my-project

[![CI](https://github.com/i-am-logger/my-project/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/i-am-logger/my-project/actions/workflows/ci.yml)
[![License: CC BY-NC-SA 4.0](https://img.shields.io/badge/License-CC%20BY--NC--SA%204.0-lightgrey.svg)](https://creativecommons.org/licenses/by-nc-sa/4.0/)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

> A Rust CLI project.

## Development

Enter the dev shell either way (both build the identical environment from
`devenv.nix` — toolchain, `just`, formatters, git hooks):

```bash
nix develop        # flake.nix re-exposes the devenv shell; no direnv needed
# or
direnv allow       # .envrc -> use devenv; auto-loads on cd
```

Then drive everything through `just` (run `just` for the full list):

```bash
just run           # run the binary (release)
just build         # build (release)
just test          # nextest + doctests
just lint          # clippy, warnings denied
just check-wasm    # ensure the wasm32 target still compiles
just ci            # the full gate, identical to GitHub Actions CI
```

## Releases

Releases are automated with [release-plz](https://release-plz.dev). Merging
conventional commits to `master` opens a **Release PR** (version bump +
CHANGELOG); merging that PR publishes to crates.io, tags, and cuts a GitHub
release. Configure the `CARGO_REGISTRY_TOKEN` secret (and, recommended, a
`RELEASE_PLZ_TOKEN` PAT) — see [`release-plz.toml`](release-plz.toml) and
[`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## License

Creative Commons Attribution-NonCommercial-ShareAlike (CC BY-NC-SA) 4.0 International

See [LICENSE](LICENSE) for details.
