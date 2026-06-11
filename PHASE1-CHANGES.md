# Phase 1 — rust-template synced with pr4xis practices

This template was reconciled against `pr4xis` (the most mature project in the
constellation), porting its current infrastructure conventions while staying
generic — no pr4xis names, crates, domains, or corpus logic leaked in. This is
a **merge of best practices**: where the template already had something pr4xis
lacks, it was kept.

## Ported from pr4xis

### Release automation: release-please → release-plz
- **New `release-plz.toml`** (genericised from pr4xis's): `semver_check`,
  `git_tag_name = "{{ package }}-v{{ version }}"`, `git_release_enable`,
  `release_always = false` (publish only when a Release PR merges — explicit
  human gate), `pr_labels = ["release", "automated"]`, and the changelog
  `commit_parsers` that skip release-plz's own `chore: release` commits to
  break the empty-PR self-feeding loop. Dropped all pr4xis per-package
  `[[package]]`/`version_group` blocks — the template is single-crate.
- **`.github/workflows/ci.yml`**: replaced the single `release-please-action`
  job with pr4xis's **two-job split** — `release-plz-pr` (opens/updates the
  Release PR every push) and `release-plz-release` (publishes + tags on the
  default branch). Token handling ported: `CARGO_REGISTRY_TOKEN` for the
  publish, and `GITHUB_TOKEN: ${{ secrets.RELEASE_PLZ_TOKEN || secrets.GITHUB_TOKEN }}`
  with a comment explaining the PAT-vs-GITHUB_TOKEN gotcha (PRs opened by the
  default token don't trigger CI).

### CI/CD structure & caching
- Adopted pr4xis's **`concurrency` group with `cancel-in-progress`**, explicit
  per-job **`permissions`**, **`Swatinem/rust-cache@v2` with a shared key**,
  and **`cache-nix-action` with `gc-max-store-size`**.
- Adopted the **clippy + fmt + test gate granularity** by routing them through
  `just` recipes (see below); CI runs `devenv test`, which expands to exactly
  those gates plus the new **wasm gate**.
- **New `.github/workflows/coverage.yml`** (genericised from pr4xis): coverage
  via `cargo-llvm-cov` on `release: published` + `workflow_dispatch`, uploaded
  to Codecov — one snapshot per shipped version, no per-PR noise.

### Toolchain / devshell (`nix/rust.nix`, `devenv.yaml`, `devenv.nix`)
- `nix/rust.nix`: added the **`wasm32-unknown-unknown` target** and
  **`rustflags = "-D warnings"`** (warnings-as-errors in the shell, matching CI;
  `--cap-lints allow` keeps it off dependencies).
- `devenv.yaml`: pinned the **`git-hooks` and `treefmt-nix` inputs explicitly**
  (pr4xis convention) so the devenv shell and the flake resolve identically.
- `devenv.nix`: added `just`, `cargo-nextest`, `cargo-edit`, `ripgrep`, `fd` to
  the shell; added a `test:wasm` task; **wired every `test:*` task and the dev
  scripts to delegate to `just` recipes** so local/devenv/CI never diverge.

### Lints, test config, misc
- **`Cargo.toml` workspace lints**: ported `[workspace.lints.rust]`
  (`dead_code`, `unused_imports`, `unused_variables`, `unused_must_use` = deny)
  and `[workspace.lints.clippy]` (`todo`, `unimplemented`, `unreachable` = deny),
  with `[lints] workspace = true`. Added a `[workspace]` table so the repo can
  grow into a multi-crate workspace without restructuring.
- **`.config/nextest.toml`**: generic `default` + `ci` profiles (slow-timeout,
  no fail-fast in CI, JUnit output). Dropped pr4xis's corpus-specific overrides.
- **`proptest.toml`**: 256 cases / 1000 shrink iters (the task calls for
  proptest setup; the game built from this template relies on it).
- **`.cargo/config.toml`**: `git-fetch-with-cli = true` (this user's hardware
  security-key SSH setup needs it; harmless otherwise).
- **`.gitignore`**: added `mutants.out/` and nextest output.

## Added (not in pr4xis, required by how the template is consumed)
- **`flake.nix`** — a standalone rust-overlay `devShell` so `nix develop` works
  with no direnv/devenv CLI (pr4xis is direnv-only; the template is also
  scaffolded into projects driven via plain `nix develop`). It is NOT a
  devenv-as-flake wrapper: devenv-as-a-flake needs `nix develop --impure`
  (it reads `DEVENV_ROOT` at eval time), which would break a plain
  `nix develop`. The standalone flake pins the same stable Rust channel +
  wasm32 target as `devenv.nix`; the two are kept in sync by convention.
- **`treefmt.toml`** — the portable formatter subset (rustfmt, nixpkgs-fmt,
  deadnix, shfmt) so `just fmt` works under the flake shell too. CI + the
  devenv shell still enforce the full lint suite via the devenv treefmt
  integration.
- **`justfile`** as the canonical task runner (`run`, `build`, `test`, `fmt`,
  `fmt-check`, `lint`, `check`, `check-wasm`, `ci`, `hooks`). devenv tasks and
  CI both call these recipes.

## Deliberately NOT ported from pr4xis (with reasons)
- **The `build`/`lint-docs`/`test`/`wasm`/`pages` CI job fan-out** — it exists
  to amortise pr4xis's multi-hour corpus build (nextest archive, external-data
  fetch, WordNet/USC caches, mdBook, wasm-pack browser + WebDriver E2E, GitHub
  Pages). A generic template has no such build; one `devenv test` job is faster
  and simpler. The *release* split and caching strategy were adopted; the
  corpus-driven job graph was not.
- **`[profile.dev] opt-level = 1`** — pr4xis sets it to speed up its ~85 MB XML
  corpus parse in debug. Project-specific perf tuning; a project built from the
  template sets its own profiles (e.g. the game adds Bevy's recommended ones).
- **`citations.toml`, `praxis.toml`, `praxis.lock`, `.prx-cache/`, the
  external-data `.gitignore` blocks, `dev-web`/`dev-wasm`/`dev-e2e`/`dev-data`/
  `dev-mutants`/`dev-upgrade` scripts, marp/mdBook, geckodriver/firefox,
  `nextest` corpus overrides, the `crates/*` workspace members** — all
  pr4xis-domain-specific (knowledge-base runtime, browser demo, legal/lexical
  corpora). Not generic.
- **`FUNDING.yml` / LICENSE / author** — left as the template's existing
  values; not infrastructure to reconcile.
