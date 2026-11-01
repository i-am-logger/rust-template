# rust-template

Template for a Rust CLI project (package name is still the placeholder `my-project`): a library crate with a thin binary, a devenv dev shell, a check list run by the continuous CI, and radicle-release for releases and CI tooling.

## Layout

- `src/lib.rs` — the logic (placeholder `greeting` with a unit test and a doctest); `src/main.rs` — thin binary on top of it.
- `Cargo.toml` — single crate that is also the workspace root; `[workspace.lints]` denies `dead_code`, `unused_*`, `unused_must_use`, and clippy `todo`/`unimplemented`/`unreachable`.
- `rust-toolchain.toml` — the one Rust toolchain, an exact version; the dev shell (`nix/rust.nix`, `languages.rust.toolchainFile`) and the flake (rust-overlay `fromRustupToolchainFile`) both read it, and the `toolchain` check holds them to the same rustc.
- `devenv.nix` + `nix/rust.nix` — devenv shell: the toolchain from `rust-toolchain.toml` with `rustflags = "-D warnings"`, treefmt (rustfmt, nixpkgs-fmt, deadnix, statix, shellcheck, shfmt), and radicle-release's `packages.<system>.default` (`radicle-release`, `continuous-ci`, `dev-commit`). Entering the shell formats nothing and installs no git hook.
- `devenv.yaml` — inputs; radicle-release is pinned to a release tag (a local `git+file` input, which devenv leaves unlocked, so the tag is the pin).
- `.config/continuous-ci.toml` — the check list: `format`, `commit-subject`, `clippy`, `tests` (nextest), `doctests`, `toolchain`. The one place a check is declared.
- `flake.nix` — `packages.x86_64-linux.default`, the built binary (`doCheck = false`), compiled with the toolchain from `rust-toolchain.toml`. No dev shell, and nothing in it runs a test.
- `radicle-release.toml` — release policy: final releases on `master`, `X.Y.Z-beta.N` pre-releases on `pre-release`, `wip` commits move no version and are not release notes.
- `.config/nextest.toml` (`default` and `ci` profiles), `proptest.toml`, `.cargo/config.toml` (`git-fetch-with-cli`, needed for hardware-key SSH fetches).

## Commands

Enter with `direnv allow`, or run one command with `devenv shell -- <cmd>`.

- `dev-run [ARGS]`, `dev-build` (release), `dev-watch [ARGS]` (`cargo watch` re-running the binary).
- `continuous-ci` — one pass of the check list over the working tree, reusing stored results; `continuous-ci --all` runs every check.
- `dev-commit -m "type(scope): subject" <path>...` — commits only the named paths, after `treefmt --fail-on-change` on exactly those paths; refuses while a git hook is installed.
- `nix build` — the binary.

## Conventions

- Branches: one shared `development` branch where all work lands, `pre-release` for pre-releases, `master` for final releases. No per-agent or feature branches.
- Commits through `dev-commit`, unsigned (`--no-gpg-sign`), subject `type(scope): subject`. A step of unfinished work is `wip(<piece>): …`; only the commit that finishes the piece (code, tests and docs) carries `feat`/`fix`/`docs`/…, and radicle-release builds the version and changelog from those types.
- No git hooks: a hook framework sets every unstaged change aside while it runs, hiding other writers' work in a shared checkout.
- A new check goes into `.config/continuous-ci.toml` and nowhere else; no Nix derivation runs tests.
- wasm32 is opt-in: add `targets = ["wasm32-unknown-unknown"]` to `rust-toolchain.toml` and a `[[check]]` running `cargo check --workspace --target wasm32-unknown-unknown` (`on = "workspace"`) to the check list.
- License CC-BY-NC-SA-4.0.
