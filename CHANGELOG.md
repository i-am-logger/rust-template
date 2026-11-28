# Changelog

All notable changes to this project are documented here.

# v1.0.1-unstable · 2026-11-28 · 200 commits

‼ Breaking Features [1]
★ Features [32]
✓ Bug Fixes [108]
↑ Performance [1]
✎ Documentation [24]
⟳ CI [1]
⚙ Chores [33]

## ‼ BREAKING CHANGES

- rebuild the template around six enforced pillars (#4)

## ★ FEATURES

- **signing:** pre-releases are signed by the repository's own signer from the dev shell, its key listed beside the machine key so earlier tags still verify
- **release:** pre-releases are X.Y.Z-unstable, made on the unstable branch and reaching 1.0.0 first, on releasable v1.111.3-beta
- **toolchain:** the dev shell's toolchain carries llvm-profdata and llvm-cov (llvm-tools-preview), which per-mutant test selection reads per-test coverage through
- **watch:** the dev shell's cargo watch-tests is seen failing a pass over a failing test and passing its twin
- **watch:** the dev shell is seen entering with no network, from what the store and devenv.lock hold
- **measure:** the core crate's instructions on a fixed input are held within 1% by the instructions check
- **contain:** every test run and mutation run goes through the runners accountable v0.40.4-beta ships, and the copies are gone
- **contributing:** an outside contribution is signed off under the Contribution Certificate, which every new project carries unchanged
- **run-scratch:** a test run makes its scratch only in the folder the watch gave its run, which goes when the run ends
- **signals:** a test signals only what it holds, and each test runs as a run of its own, so a kill it aims outside its run is refused
- **tests:** every test runs under a memory bound the project declares, and a test that allocates without end is killed at it, not at its timer
- **waits:** a wait ends on its event, never on a timer or a poll, and a new project keeps the rule
- **lints:** each lint the template denies is seen catching a planted fault, and the twenty that cannot fire are left out with their reason
- **new-project:** a new project signs its pre-releases with the tool's own key, and each commit is mutation-tested on its own change
- **measure:** a fixed input through every event kind gives an instruction count the same on any load
- **new-project:** dev-new makes a copy of the template a project of its own
- **tests:** no test can sign with a key of this machine
- **citations:** every domain type says what it means, from a source or a named concept, on accountable v0.24.5-beta
- **lints:** every clippy group, the restriction lints and what rustc leaves off are denied, at 0 findings
- **mutants:** mutation testing covers every crate a diff touches, with no role or crate filter
- **properties:** each commit explores new property cases, with a seed from its content and no by-hand step
- **mutants:** a commit's mutation run compares only with the last commit that passed, on releasable v1.64.19-beta
- **advisories:** dependencies are checked against the RustSec database on each change, with no network and no by-hand step
- **gates:** the gates come from the accountable program, pinned by its tag, and xtask is gone
- **docs:** every public item of domain and core shows a running example that asserts what its doc says, and every domain type cites what it models
- **docs:** domain and core open with a runnable example, a core example runs with the tests, and private docs are checked too
- **pillars:** arch holds the event-driven core's shape, every record that crosses a boundary, and a quarantine crate's lints, and an adopting workspace lists what it cannot meet yet
- **ci:** releasable runs every check as a watch under devenv up, and makes a beta of each development commit that passes
- **devshell:** commits go through dev-commit, and entering the shell changes no file
- **release:** release-plz publishes from the version on crates.io, treefmt formats every file, and the repository has contributing, conduct and security guides
- **ci:** CI runs every devenv check with warnings as errors and reports coverage, and release-please publishes the crate to crates.io
- **template:** a Rust CLI template: a devenv shell with the toolchain, a CI workflow running devenv test, and a release job

## ✓ BUG FIXES

- **new-project:** the new-project check copies docs/rust-rules.md, which the made project's README names, so its docs gate finds it
- **budgets:** the budget-raises check reads a budget's name with its quotes taken off, in budgets.toml and in the message alike, so a raise named with any key quoted is matched
- **mutants:** the mutants-diff check is green where every mutant it missed is decided equivalent, read as releasable reads the decisions
- **budgets:** the budget-raises check reads the forms budgets.toml is written in itself, as no TOML parser is in the dev shell
- **budgets:** the budget-raises check reads budgets.toml with a TOML parser, so a quoted table or key and a list over several lines are read
- **new-project:** the new-project check copies exactly the files its key holds, and its paths name what the made project's checks and docs gate read
- **shell:** the shell-env and offline-shell checks copy exactly the files their key holds, so a verdict is never stored under a key that does not hold what it read
- **budgets:** a budget is raised in the commit that needs it, whose message names the raise, held by the budget-raises check
- **shell:** the shell-env check's planted linker is forced, so it loads where devenv's rust module already declares the linker
- **obligations:** layers.toml requires what the roles of its crates hold, so a project with no core requires no machine
- **advisories:** the advisories check plants one advisory per locked registry crate, so a crate the audit leaves out cannot hide its red
- **shell:** the dev shell keeps a target linker devenv itself declares and still drops a caller's
- **new-project:** dev-new refuses a cargo cache that cannot resolve the workspace before it changes anything
- **lints:** the scans' fragments of Rust test code are named .rs.case, so no tool reads them as Rust files
- **new-project:** the new-project check reads fuzz/, and a made project's fuzz crate resolves as locked after the rename
- **docs:** a kept fuzz failure's folder is declared as one a project holds, so the docs check passes
- **deps:** the controls plants of the instructions and check-list rules hold here, on accountable v0.40.5-beta
- **watch:** the containment check reads only files this repository holds, so releasable reads the check list again
- **watch:** the scans of added lines run on every edit, before a commit, on the diff since the nearest commit that passed
- **containment:** the planted run folder inside a workspace reaches the test, whose own run takes its folder under the cache folder
- **new-project:** the renamed copy's event-waits check is judged at its commit, in the dev shell its tree gives
- **containment:** the planted runner that starts its test outside the caller's run does so with a scope outside it, which releasable v1.85.21-beta still allows
- **new-project:** the home new-project runs under stays empty in the clean dev shell, where treefmt would put its cache there
- **base-diff:** its plant folders live on disk and a run's start removes those whose maker has ended
- **base-diff:** every untracked entry reaches the checks as git would add it, or the check fails
- **diff-headers:** every scan of added lines reads a diff's file headers through one rule, so a line starting with ++ is judged
- **checks:** each check that reads a base sees its own read end it on a base that does not exist, and new-project-inputs judges an added line starting with ++
- **mutants:** mutants-diff judges nothing on a base it cannot read, on a git that fails, or on a record it fails to write
- **new-project:** new-project-inputs fails on a base it cannot read, on a git that fails, and when its comparison fails
- **waits:** ban-suppressions fails on a base it cannot read, on a git that fails, and on any read it judges that fails
- **units:** units-collected fails on a base it cannot read and on a git that fails
- **signals:** signal-targets fails on a base it cannot read and on a git that fails, through one base reader the scans share
- **signals:** a word after kill in a string nothing runs is a message, not a kill the scan refuses
- **tests:** the containment proof judges a run outside its caller's by where it ran, however long the machine keeps it waiting
- **mutants:** a test that fails whatever the code no longer counts as catching every mutant
- **mutants:** a mutation run with no commit to compare with tests nothing, never the whole tree
- **mutants:** a mutation run with a catch by timeout that does not hold judges nothing
- **tests:** a test run of its own is handed no jobserver address it cannot reach
- **mutants:** every mutant the mutants-diff check misses is a survivor the watch lists
- **tests:** the memory proof's slices are under the run that starts it, so its guard holds the test it measures
- **tests:** each example of a merged doctest bundle runs in a process of its own under the runner, as rustdoc documents
- **waits:** event-waits expects a refusal at each line the wait helper's expects stood over, and names the helper once
- **tests:** every unit a test or a check starts is unloaded when it ends, however it ends
- **tests:** contain-proof signals its test's group by number only while the group is held alive, and never after its leader has gone
- **devenv:** the checks find systemctl in the clean shell the watch enters, not on the host's path
- **watch:** a check that runs away is killed at its memory bound, not held under a lower one until the machine's pressure ends it
- **tests:** the proof that a killed test leaves no unit behind asks the test's unit while it lives, so it cannot look too early
- **tests:** a test killed at its memory bound leaves no failed unit in the service manager
- **new-project:** new-project-inputs no longer goes red, without a word, on an untracked file that names no crate
- **signing:** pre-releases are signed by the machine's declared signer, the policy names no path, and the file key holds for its 4 tags alone
- **new-project:** the new-project check reads docs/decisions.md, which now names a crate's path
- **waits:** a wait may carry a stated deadline as its backstop, through one helper, and a spin is still refused
- **new-project:** the new-project check runs only when a file it reads moves
- **new-project:** a project is made and checked on any machine, and only a pre-release needs the machine's signer
- **signing:** pre-releases are signed by the machine's signing service, and a new project asks its own instance
- **lints:** semicolon_outside_block leaves the strict set, and semicolon_inside_block stays
- **lints:** the twenty lints no plant can show stay denied, and dropping one is red
- **new-project:** a project made from a release starts with none of the template's releases, at 0.1.0
- **new-project:** dev-new succeeds once no TEMPLATE note is left
- **new-project:** dev-new says what is still yours to write
- **core:** the class table is back, since a match on every byte cost 5.5% in instructions
- **tests:** a test that asks for a signature itself fails, and reaches a signer only by naming it
- **mutants:** the re-check's unmutated run builds apart from the mutants
- **mutants:** a re-check says how the unmutated run failed, and shows its output
- **mutants:** a catch by timeout stands only if the test passes unmutated and the mutant overruns again
- **shell:** a caller's exported linker or flags no longer change what this shell builds
- **checks:** containment reads no crate's code, and dev-ci works again
- **mutants:** end-to-end tests stay in mutation runs and run last
- **lints:** a fixed sleep fails the build, so nothing waits by the clock
- **mutants:** a mutant that loops dies in 30 s, not 60
- **mutants:** with nothing that passed, only a first commit compares with the empty tree
- **checks:** the properties check runs only what a commit can reach, and mutants-diff no longer depends on where crates live
- **mutants:** one job keeps its warm target folder, and the compile-fail test leaves mutation runs
- **advisories:** each run says the date of the database it read, so an old list shows on a green
- **mutants:** a mutant that only leaves something unused is tested, each job builds alone, and a run stops at the first failure
- **watch:** a document edit no longer reruns the gates that read only the crates and their policy files
- **mutants:** no task tests every mutant, and what a diff cannot see is stated as a limit
- **mutants:** a refused namespace says why in the proof's own message, a masked /proc in a container included
- **mutants:** a commit with no mutant in its changed lines no longer runs the workspace's tests
- **mutants:** a killed mutation run leaves no copies behind, in the watch's scratch folder for the run
- **mutants:** a test failing for its temporary folder no longer counts as catching a mutant, and the whole workspace runs contained first
- **mutants:** a mutation run fails if its slowest test is near the period, since a correct test past it counts as catching a mutant
- **mutants:** a mutant that loops forever is caught rather than turning the check red, and a check proves the containment holds
- **ci:** mutation testing runs on a commit, not while a tree is being edited
- **mutants:** every test of a mutation run is in a PID namespace, so a mutant that loops forever cannot outlive the run
- **lints:** every public item must be documented, and a broken, private or unreadable doc link or code block fails the build
- **ci:** the whole-tree checks are on = "tree", so the unit check is the one test runner releasable reads
- **lints:** the workspace denies multiple_unsafe_ops_per_block, so a quarantine crate can state the same lints and differ only in unsafe_code
- **ci:** the watch runs releasable v1.21.38-beta, whose dashboard at 127.0.0.1:7842 is the new development page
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

- **rust-rules:** rule 5's check names the gates silicon built: confinement, and Miri under Stacked and Tree Borrows per wrap point
- **rust-rules:** a budget is raised in the commit that needs it, as budgets.toml says, and the known gaps are named
- **rust-rules:** team decisions cite as L numbers, a budget is lowered with its count, and the README names no docs gate
- **rust-rules:** the soundness review's conditions: the seam kept, a sound API, wrap-point lints, Miri and confinement to build
- **rust-rules:** each rule read against the owner's own words, cited by date
- **rust-rules:** the five principles first, and each rule's principle, reason, source and check
- **rust-rules:** the must-rules only, one line each; how it's vendored is in README
- rust-rules.md, the must-rules every Rust repo vendors and imports from CLAUDE.md
- **decisions:** D5 says a program that signals carries its expects in its crate's expect_attr budget
- **measurements:** the sentinel on a derived project's real false catch, and its cost there
- **checks:** the diff scans say why a first commit is scanned whole and mutation tests nothing
- **mutants:** the mutants-diff check says when its comparison is the whole history
- **tests:** the teardown of a test killed at its timer, measured in both runner shapes, as the baseline for a slice per test
- **tests:** D3 names mutants-diff as what holds the doctest rule in every crate
- **tests:** a doctest illustrates, and a test that nextest runs holds the behaviour
- **measurements:** two overlapping ranges said no cost, and now say can't tell
- **tests:** the signing guard's other limits, and what a census must override
- **measurements:** what the timeout re-check has not been seen doing, and its limit
- **readme:** the README opens with what a project gets, and says it needs x86_64 Linux
- **readme:** the README opens with what the template gives you and how to start, and the detailed gate tables move to CONTRIBUTING
- **mutants:** a workspace whose tests start the whole program first tries leaving them out of mutation runs
- **readme:** a release is on master and a pre-release on pre-release, and the README no longer names a home folder
- **pillars:** no crate may hold unsafe code, with no exception; what needs it is reached through an audited crate that wraps it safely
- **release:** a pre-release is named X.Y.Z-beta within the last final's major and X.Y.Z-beta.N toward a new one, and a wip commit makes none

## ⟳ CI

- **cache:** CI reuses the Nix store and cargo builds between runs, unused code fails the build, and the README shows the crate's badges

## ⚙ CHORES

- **deps:** the watch runs accountable v0.40.6-beta, where contain-once also refuses an edited copy of a runner by its name
- **deps:** the watch runs releasable v1.86.0-beta, where a check run on every edit may take base = "passed"
- **deps:** the watch runs releasable v1.85.21-beta, where no sweep reclaims a live run's slice and each check runs in the dev shell its commit names
- **deps:** the watch runs releasable v1.66.19-beta, where a run's slice and unit count its IO
- **deps:** the watch runs releasable v1.66.11-beta, where a run's spans count its IO again and nothing can stop runs.slice by name
- **deps:** the watch runs releasable v1.65.5-beta, where a committed or pre-release pass records its unit's cost in its span
- **deps:** the watch runs releasable v1.62.8-beta, whose pre-release loop releases a commit from its own tree while the checkout holds uncommitted work
- **deps:** the watch runs releasable v1.62.7-beta, where a test's run reclaims only the run slices its own ledger admitted
- **deps:** the watch runs releasable v1.62.4-beta, where a run ends with the process its starter ends with and what a check sees is part of its key
- **deps:** the watch runs releasable v1.62.3-beta, whose pre-release restore, past a final, names a branch behind it unless it holds the newest pre-release's source
- **deps:** the watch runs releasable v1.62.2-beta, whose pre-release restore names a branch moved back past a final
- **deps:** the watch runs releasable v1.62.1-beta, which can restore a pre-release and lets a check declare it reads only tracked files
- **deps:** the watch runs releasable v1.61.2-beta, where every command it runs gets its run's folder as TMPDIR and RELEASABLE_RUN_TMP
- **deps:** the watch runs releasable v1.60.1-beta, whose pre-release loop runs a check itself once development has moved past the commit it judges
- **deps:** the watch runs releasable v1.60.0-beta, where a run that leaves a run's slice behind fails and names it
- **deps:** the watch runs releasable v1.58.0-beta, where every run's slice records the control group it was made in
- **deps:** the watch runs releasable v1.57.2-beta, where a run's holder ends a slice whole only where it was told that slice is its run's
- **deps:** the watch runs releasable v1.57.1-beta, which places a run by the slice its starter names, checked against the process's own cgroup
- **deps:** the watch runs releasable v1.57.0-beta, which tells a run's command the slice it runs in
- **deps:** the watch runs releasable v1.56.19-beta, which stops a run's process group through a pidfd, never by its number
- **deps:** the watch runs releasable v1.56.16-beta, where one holder holds every run, a by-hand test or mutation run included
- **deps:** the watch runs releasable v1.56.13-beta, where a run's command signals only the processes it started
- **deps:** the watch runs releasable v1.56.12-beta, whose tests leave no failed unit loaded in the service manager
- **deps:** the watch runs releasable v1.56.11-beta, where a dev shell read the service manager refused waits for its bus instead of waking the other readers
- **deps:** the watch runs releasable v1.56.10-beta, where a dev shell read wakes no other reader and a kept failure is told once, and dev-commit refuses an empty path
- **deps:** the watch runs releasable v1.56.8-beta, where a run takes its slot and its memory share together, and a share is given again only once its slice is empty
- **deps:** the watch runs releasable v1.56.6-beta, where a run's holder, a pause and a test signal only processes inside their own run
- **deps:** the watch runs releasable v1.56.2-beta, where each run is a slice of its own under the machine's runs.slice, ended with the run
- **deps:** the watch runs releasable v1.55.0-beta, which reads the machine's signer and retires a key by the objects it signed
- **deps:** the watch runs releasable v1.51.2-beta, the re-made tag of the same code as v1.70.25-beta
- **layers:** layers.toml declares what each role holds and what the project requires
- **deps:** the watch runs releasable v1.60.2-beta, whose clean dev shell carries the signing programs a pre-release needs
- **deps:** the watch runs releasable v1.41.110-beta, whose pre-releases are the version their changes reach and whose runs each get a scratch folder

