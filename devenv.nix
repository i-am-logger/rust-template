{ pkgs
, inputs
, config
, lib
, ...
}:
let
  # A virtual workspace has no [package]: the project's name and description
  # live in [workspace.metadata.project], its version in [workspace.package].
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  packageName = cargoToml.workspace.metadata.project.name;
  packageVersion = cargoToml.workspace.package.version;
  packageDescription = cargoToml.workspace.metadata.project.description or "";
in
{
  # Set root explicitly for flake compatibility
  devenv.root = lib.mkDefault (builtins.toString ./.);

  dotenv.enable = true;
  imports = [
    ./nix/rust.nix
  ];

  # Additional packages for development
  packages = [
    pkgs.git
    pkgs.pkg-config
    # The gates' tools. Pinned by devenv.lock, so every shell runs the same
    # versions.
    pkgs.cargo-nextest
    pkgs.cargo-hack
    pkgs.cargo-deny
    pkgs.cargo-mutants
    pkgs.cargo-llvm-cov
    # unshare, for .cargo/contain-test.
    pkgs.util-linux

    # The gates (`accountable check`), from the input devenv.yaml pins.
    inputs.accountable.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];

  # Release and CI tooling, from the releasable input devenv.yaml pins: its
  # module adds `releasable`, `releasable-watch` and `dev-commit` (commits named
  # paths after a format check of exactly those) to the shell, and `devenv up`
  # runs the watch over releasable.toml's [watch] and its dashboard. With
  # betas on, it also makes a pre-release of each development commit every
  # check passed, and rebases development onto master as a release moves it.
  # A release on master stays a person's.
  releasable.betas = true;

  # There are no git hooks: a hook framework sets every unstaged change in the
  # checkout aside while its hooks run, which in a checkout several writers
  # share hides their uncommitted work. Commits go through `dev-commit`.

  # Development scripts
  scripts.dev-test.exec = ''
    echo "Running tests..."
    releasable watch pass unit
  '';

  scripts.dev-fmt.exec = ''
    echo "Checking formatting..."
    treefmt --fail-on-change
  '';

  scripts.dev-lint.exec = ''
    echo "Running clippy..."
    cargo clippy --quiet --workspace --all-targets --all-features -- -D warnings
  '';

  scripts.dev-check.exec = ''
    echo "Checking compilation..."
    cargo check --quiet --workspace --all-targets
  '';

  # Every check: `devenv test` runs one pass of releasable.toml's [watch].
  scripts.dev-ci.exec = ''
    echo "Running every gate..."
    devenv test
  '';

  scripts.dev-run.exec = ''
    echo "Running ${packageName}..."
    cargo run --release -p ${packageName}
  '';

  scripts.dev-build.exec = ''
    echo "Building ${packageName}..."
    cargo build --release -p ${packageName}
  '';

  # Environment variables
  env = {
    CARGO_TARGET_DIR = "./target";
  };

  # Development shell setup.
  #
  # The whole banner goes to stderr. `devenv shell -- <cmd>` runs this first, so
  # anything on stdout is prepended to that command's output, and a command
  # whose output is parsed (`devenv shell -- cargo metadata`) would read the
  # banner first.
  enterShell = ''
    {
      printf '\033[2J\033[H'
      ${pkgs.figlet}/bin/figlet "${packageName}"
      echo
      {
        ${pkgs.lib.optionalString (packageDescription != "") ''echo "• ${packageDescription}"''}
        echo -e "• \033[1mv${packageVersion}\033[0m"
        echo -e " \033[0;32m✓\033[0m Development environment ready"
      } | ${pkgs.boxes}/bin/boxes -d stone -a l -i none
      echo
      echo "Available scripts:"
      echo "  dev-ci        - Run the full gate suite (devenv test)"
      echo "  dev-test      - Run tests"
      echo "  dev-fmt       - Check formatting"
      echo "  dev-lint      - Run clippy"
      echo "  dev-check     - Check compilation"
      echo "  dev-run       - Run the application"
      echo "  dev-build     - Build the application"
      echo "  dev-commit    - Commit named paths after a format check"
      echo ""
    } >&2
  '';

  # https://devenv.sh/integrations/treefmt/
  #
  # One formatter for the whole tree, not just Rust — a Nix or shell file that
  # CI reformats is as much a diff-noise source as an unformatted .rs. `treefmt`
  # is the single entry point for `dev-fmt`, the `format` check, and
  # `dev-commit`, so all three can only ever agree.
  treefmt = {
    enable = true;
    config = {
      settings.global.excludes = [
        ".devenv.flake.nix"
        ".devenv/"
      ];

      programs = {
        # Nix
        nixpkgs-fmt.enable = true;
        deadnix = {
          enable = true;
          no-underscore = true;
        };
        statix.enable = true;

        # Rust — use the devenv toolchain so the formatter understands the
        # same edition the compiler does.
        rustfmt = {
          enable = true;
          package = config.languages.rust.toolchainPackage;
        };

        # Shell
        shellcheck.enable = true;
        shfmt.enable = true;
      };
    };
  };

  # Entering the shell formats nothing: treefmt runs where it is asked for
  # (`dev-fmt`, the `format` check, `dev-commit`), never over a checkout whose
  # other files may be another writer's work in progress.
  tasks."devenv:treefmt:run".before = lib.mkForce [ ];

  # https://devenv.sh/tasks/
  #
  # The checks are releasable.toml's [watch], not tasks: `devenv up` runs a
  # stream of each, and `devenv test` one pass of them all. These tasks are the
  # slow or networked runs kept out of that list, run by hand or on a schedule.
  tasks = {
    # Every mutant of domain and core, not only changed lines. Each mutant
    # builds in a copy of the tree under $TMPDIR, put on disk: /tmp is often a
    # RAM disk, and a copy with its build is about a gigabyte per job.
    # .cargo/contained-mutants first runs every test in such a copy (the
    # mutants-diff check says why).
    "qa:mutants" = {
      exec = ''
        export TMPDIR="''${XDG_CACHE_HOME:-$HOME/.cache}/cargo-mutants"
        mkdir -p "$TMPDIR" || exit 1
        crates=$(accountable list crates --role domain,core) || exit 1
        # shellcheck disable=SC2086 # one word per -p argument
        PROPTEST_CASES=256 PROPTEST_RNG_SEED=1 .cargo/contained-mutants $crates
      '';
    };

    # Properties at depth, with fresh seeds: the gate pins its seed so it is
    # deterministic; this is where new cases are found (and then committed as
    # regressions beside the test).
    "qa:props" = {
      exec = "PROPTEST_CASES=20000 cargo nextest run --workspace --all-features --cargo-profile qa";
    };

    # Needs the network.
    "qa:advisories" = {
      exec = "cargo deny check advisories";
    };
  };

  # https://devenv.sh/tests/
  # One pass of every check of releasable.toml's [watch], reusing each result
  # stored for the same inputs. Each verdict is in
  # target/releasable/watch/status.json and each log beside it.
  enterTest = lib.mkForce "releasable-watch";
}
