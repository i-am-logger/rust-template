# Task runner for this project. Recipes are the single source of truth for
# the dev/CI commands: the devenv tasks (`devenv test`, git-hooks) and the
# GitHub Actions CI both call these same recipes, so "works locally" and
# "passes CI" can never diverge.
#
# Run inside the dev shell (`nix develop` or `direnv allow`). `just` lists
# recipes; `just <name>` runs one.

# Show available recipes.
default:
    @just --list

# Run the binary (release).
run *ARGS:
    cargo run --release -- {{ ARGS }}

# Auto-rebuild and re-run on every source change.
watch *ARGS:
    cargo watch --clear -x 'run -- {{ ARGS }}'

# Auto type-check on every source change.
watch-check:
    cargo watch --clear -x check

# Build (release).
build:
    cargo build --release

# Run the test suite (nextest + doctests, which nextest does not run).
# `--no-tests=pass` so a project with zero tests yet is not a CI failure.
test:
    cargo nextest run --workspace --profile ci --no-tests=pass
    cargo test --doc --workspace

# Format the tree in place (Nix, Rust, shell — see devenv.nix treefmt).
fmt:
    treefmt

# Verify formatting without writing (CI gate).
fmt-check:
    treefmt --fail-on-change

# Clippy with warnings denied (CI gate).
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Type-check the workspace.
check:
    cargo check --workspace

# Ensure the wasm32 target still compiles. WASM-incompatible features must
# stay feature-gated; this gate fails the moment something native-only
# leaks into the default build. Runs in CI.
check-wasm:
    cargo check --workspace --target wasm32-unknown-unknown

# Full local gate — mirrors .github/workflows/ci.yml exactly.
ci: fmt-check lint check test check-wasm

# Install the git pre-commit hooks (treefmt + clippy; managed by devenv).
hooks:
    pre-commit install
