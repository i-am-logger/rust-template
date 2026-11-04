# Changelog

All notable changes to this project are documented here.

# v0.10.32-beta · 2026-11-04 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **mutants:** a test failing for its temporary folder no longer counts as catching a mutant, and the whole workspace runs contained first

# v0.10.31-beta · 2026-11-04 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **mutants:** a mutation run fails if its slowest test is near the period, since a correct test past it counts as catching a mutant

# v0.10.30-beta · 2026-11-04 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **mutants:** a mutant that loops forever is caught rather than turning the check red, and a check proves the containment holds

# v0.10.29-beta · 2026-11-04 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **ci:** mutation testing runs on a commit, not while a tree is being edited

# v0.10.28-beta · 2026-11-04 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **mutants:** every test of a mutation run is in a PID namespace, so a mutant that loops forever cannot outlive the run

# v0.10.27-beta · 2026-11-04 · 1 commit

✎ Documentation [1]

## ✎ DOCUMENTATION

- **readme:** a release is on master and a pre-release on pre-release, and the README no longer names a home folder

# v0.10.26-beta · 2026-11-03 · 1 commit

★ Features [1]

## ★ FEATURES

- **docs:** every public item of domain and core shows a running example that asserts what its doc says, and every domain type cites what it models

# v0.9.26-beta · 2026-11-03 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **lints:** every public item must be documented, and a broken, private or unreadable doc link or code block fails the build

# v0.9.25-beta · 2026-11-03 · 1 commit

✎ Documentation [1]

## ✎ DOCUMENTATION

- **pillars:** no crate may hold unsafe code, with no exception; what needs it is reached through an audited crate that wraps it safely

# v0.9.24-beta · 2026-11-03 · 1 commit

★ Features [1]

## ★ FEATURES

- **docs:** domain and core open with a runnable example, a core example runs with the tests, and private docs are checked too

# v0.8.24-beta · 2026-11-03 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **ci:** the whole-tree checks are on = "tree", so the unit check is the one test runner releasable reads

# v0.8.23-beta · 2026-11-03 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **lints:** the workspace denies multiple_unsafe_ops_per_block, so a quarantine crate can state the same lints and differ only in unsafe_code

# v0.8.22-beta · 2026-11-03 · 1 commit

★ Features [1]

## ★ FEATURES

- **pillars:** arch holds the event-driven core's shape, every record that crosses a boundary, and a quarantine crate's lints, and an adopting workspace lists what it cannot meet yet

# v0.7.22-beta · 2026-11-03 · 1 commit

✓ Bug Fixes [1]

## ✓ BUG FIXES

- **ci:** the watch runs releasable v1.21.38-beta, whose dashboard at 127.0.0.1:7842 is the new development page

# v0.7.21-beta · 2026-11-03 · 28 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [19]
↑ Performance [1]
✎ Documentation [1]
⟳ CI [1]

## ‼ BREAKING CHANGES

- rebuild the template around six enforced pillars (#4)

## ★ FEATURES

- **ci:** releasable runs every check as a watch under devenv up, and makes a beta of each development commit that passes
- **devshell:** commits go through dev-commit, and entering the shell changes no file
- **release:** release-plz publishes from the version on crates.io, treefmt formats every file, and the repository has contributing, conduct and security guides
- **ci:** CI runs every devenv check with warnings as errors and reports coverage, and release-please publishes the crate to crates.io
- **template:** a Rust CLI template: a devenv shell with the toolchain, a CI workflow running devenv test, and a release job

## ✓ BUG FIXES

- **ci:** the watch runs releasable v1.19.36-beta, which counts a pre-release from the commits it folds
- **mutants:** a mutant counts as caught only after every test passes in a copy of the tracked tree
- **ci:** the watch runs releasable v1.0.0-beta.31, which upgrades a running watch in place and names pre-releases by the next major
- **ci:** the watch runs releasable v1.0.0-beta.27, which follows dev-shell changes in place and checks pre-releases in a worktree of its own
- **test:** the allocation test honours --skip, as libtest does
- **test:** the allocation test runs alone on its main thread, so libtest's own allocations never count against the hot path
- **xtask:** one controls run at a time per checkout, so the watch's run and one by hand never break each other
- **xtask:** the docs gate finds a named path or link only where git tracks it or would add it, so a checkout and a clean clone get one verdict
- **ci:** the watch's dashboard serves its page at http://127.0.0.1:7842/, on releasable v1.0.0-beta.25
- **test:** a failing allocation test saves its heap profile under target/, not beside the source
- **test:** the illegal programs and their twins build in one trybuild test, so a pass twin never compiles its illegal twin's source
- **mutants:** a mutation run copies only the tracked tree, and builds it on disk rather than in /tmp
- **ci:** the watch runs releasable v1.0.0-beta.20, which never stores a result from a run whose inputs were written, and prints each check's verdict
- **toolchain:** every check compiles with one exact rustc, 1.99.1, named in rust-toolchain.toml
- **xtask:** the gates pass clippy at any MSRV, so a project with a newer rust-version than the template copies xtask unchanged
- **ci:** the features check builds a copy of the tree, so it never strips dev-dependencies from under the checks running beside it
- **devshell:** the dev shell builds again, on releasable v1.0.0-beta.12
- **claude:** the rust-pillars plugin comes from the local checkout, not GitHub
- **ci:** a merge to master stays green: the release-PR job runs only when the repository variable RELEASE_PR is true

## ↑ PERFORMANCE

- **qa:** a change rebuilds for the unit check in about 0.3 s rather than 5 s, with no LTO in the qa profile

## ✎ DOCUMENTATION

- **release:** a pre-release is named X.Y.Z-beta within the last final's major and X.Y.Z-beta.N toward a new one, and a wip commit makes none

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

