# rust-template

Template for a Rust CLI project (package name is still the placeholder `my-project`): a library crate with a thin binary, a devenv/flake dev shell, a `just` task runner, and release-plz release automation.

## Layout

- `src/lib.rs` — the logic (placeholder `greeting` with a unit test and a doctest); `src/main.rs` — thin binary on top of it.
- `Cargo.toml` — single crate that is also the workspace root; `[workspace.lints]` denies `dead_code`, `unused_*`, `unused_must_use`, and clippy `todo`/`unimplemented`/`unreachable`.
- `devenv.nix` + `nix/rust.nix` — devenv shell: stable Rust with the `wasm32-unknown-unknown` target and `rustflags = "-D warnings"`, treefmt, git hooks, `test:*` tasks.
- `flake.nix` — standalone rust-overlay `devShells.default` for plain `nix develop`. It does not wrap devenv (the README line saying it re-exposes the devenv shell is out of date); the two are kept in sync by hand.
- `treefmt.toml` — portable formatter subset for the flake shell; the devenv shell adds statix and shellcheck.
- `.config/nextest.toml` (`default` and `ci` profiles), `proptest.toml`, `.cargo/config.toml` (`git-fetch-with-cli`, needed for hardware-key SSH fetches).
- `release-plz.toml`, `.github/workflows/ci.yml`, `.github/workflows/coverage.yml`.
- `PHASE1-CHANGES.md` — what was ported from pr4xis into this template and what was deliberately left out.

## Commands

Enter with `direnv allow` (devenv) or `nix develop` (flake). Recipes live in `justfile`; devenv scripts and tasks only call them.

- `just run [ARGS]`, `just build` (release), `just watch`, `just watch-check`.
- `just test` — `cargo nextest run --profile ci` plus doctests (nextest skips doctests).
- `just lint` (clippy, `-D warnings`), `just check`, `just check-wasm`, `just fmt`, `just fmt-check`.
- `just ci` or `dev-ci` — the full gate (fmt-check, lint, check, test, check-wasm). `devenv test` runs the same gates as tasks and is what CI runs.
- `just hooks` installs the pre-commit hooks (treefmt, clippy).

## Conventions

- Conventional commits (`feat:`, `fix:`, `ci:`, `chore:`, `refactor:`, `docs:`); release-plz builds the Release PR and changelog from them, and publishing happens only when that PR merges (`release_always = false`).
- The default build has to keep compiling for wasm32; gate native-only code behind features.
