# Changelog

All notable changes to this project are documented here.

# v1.5.20-beta.1 · 2026-11-02 · 26 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [17]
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

# v1.5.19-beta.1 · 2026-11-02 · 25 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [17]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.18-beta.1 · 2026-11-02 · 24 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [16]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.17-beta.1 · 2026-11-02 · 23 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [15]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.16-beta.1 · 2026-11-02 · 22 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [14]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.14-beta.1 · 2026-11-02 · 20 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [12]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.13-beta.1 · 2026-11-02 · 19 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [11]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.10-beta.1 · 2026-11-02 · 16 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [8]
↑ Performance [1]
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

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.9-beta.1 · 2026-11-02 · 15 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [7]
↑ Performance [1]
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

- **ci:** the watch runs releasable v1.0.0-beta.20, which never stores a result from a run whose inputs were written, and prints each check's verdict
- **toolchain:** every check compiles with one exact rustc, 1.99.1, named in rust-toolchain.toml
- **xtask:** the gates pass clippy at any MSRV, so a project with a newer rust-version than the template copies xtask unchanged
- **ci:** the features check builds a copy of the tree, so it never strips dev-dependencies from under the checks running beside it
- **devshell:** the dev shell builds again, on releasable v1.0.0-beta.12
- **claude:** the rust-pillars plugin comes from the local checkout, not GitHub
- **ci:** a merge to master stays green: the release-PR job runs only when the repository variable RELEASE_PR is true

## ↑ PERFORMANCE

- **qa:** a change rebuilds for the unit check in about 0.3 s rather than 5 s, with no LTO in the qa profile

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.8-beta.1 · 2026-11-02 · 14 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [7]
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

- **ci:** the watch runs releasable v1.0.0-beta.20, which never stores a result from a run whose inputs were written, and prints each check's verdict
- **toolchain:** every check compiles with one exact rustc, 1.99.1, named in rust-toolchain.toml
- **xtask:** the gates pass clippy at any MSRV, so a project with a newer rust-version than the template copies xtask unchanged
- **ci:** the features check builds a copy of the tree, so it never strips dev-dependencies from under the checks running beside it
- **devshell:** the dev shell builds again, on releasable v1.0.0-beta.12
- **claude:** the rust-pillars plugin comes from the local checkout, not GitHub
- **ci:** a merge to master stays green: the release-PR job runs only when the repository variable RELEASE_PR is true

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.7-beta.1 · 2026-11-02 · 13 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [6]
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

- **toolchain:** every check compiles with one exact rustc, 1.99.1, named in rust-toolchain.toml
- **xtask:** the gates pass clippy at any MSRV, so a project with a newer rust-version than the template copies xtask unchanged
- **ci:** the features check builds a copy of the tree, so it never strips dev-dependencies from under the checks running beside it
- **devshell:** the dev shell builds again, on releasable v1.0.0-beta.12
- **claude:** the rust-pillars plugin comes from the local checkout, not GitHub
- **ci:** a merge to master stays green: the release-PR job runs only when the repository variable RELEASE_PR is true

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

# v1.5.5-beta.1 · 2026-11-02 · 11 commits

‼ Breaking Features [1]
★ Features [5]
✓ Bug Fixes [4]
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

- **ci:** the features check builds a copy of the tree, so it never strips dev-dependencies from under the checks running beside it
- **devshell:** the dev shell builds again, on releasable v1.0.0-beta.12
- **claude:** the rust-pillars plugin comes from the local checkout, not GitHub
- **ci:** a merge to master stays green: the release-PR job runs only when the repository variable RELEASE_PR is true

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

