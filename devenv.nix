{ pkgs
, inputs
, config
, lib
, ...
}:
# The tools build only for this system, and the checks need systemd and unshare.
# Not read from `pkgs`: at this point that is infinite recursion.
assert builtins.currentSystem == "x86_64-linux" || throw "this dev shell needs x86_64 Linux, so a Mac cannot enter it: releasable and accountable build only there, and the checks need systemd and unshare. This machine is ${builtins.currentSystem}.";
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
    pkgs.valgrind
    pkgs.cargo-llvm-cov
    # unshare, for crates/my-project/tests/signal.rs, and setsid, for
    # the containment proof (`accountable contain`).
    pkgs.util-linux
    # systemctl, for the containment proof, which asks for a test's unit and bounds a
    # slice of its own. From the systemd that releasable's systemd-run and busctl come
    # from: the shell the watch enters is clean, so the host's tools are not on its path.
    (pkgs.runCommand "systemctl" { } ''
      mkdir -p $out/bin
      ln -s ${pkgs.systemd}/bin/systemctl $out/bin/systemctl
    '')
    # ssh-keygen, which `releasable signing client` runs for what git asks of the
    # pre-release signing program other than a signature.
    pkgs.openssh
    # jq, for .cargo/lint-plants to read the compiler's messages.
    pkgs.jq

    # The gates (`accountable check`), from the input devenv.yaml pins.
    inputs.accountable.packages.${pkgs.stdenv.hostPlatform.system}.default
    # `cargo watch-tests --fresh`, which `accountable contain mutants` runs before any
    # mutant: the tests once in a fresh copy of the tracked tree.
    inputs.cargo-watch-tests.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];

  # Release and CI tooling, from the releasable input devenv.yaml pins: its
  # module adds `releasable`, `releasable-watch` and `dev-commit` (commits named
  # paths after a format check of exactly those) to the shell, and `devenv up`
  # runs the watch over releasable.toml's [watch] and its dashboard. With
  # betas on, it also makes a pre-release of each development commit every
  # check passed, and rebases development onto master as a release moves it.
  # A release on master stays a person's.
  releasable.betas = true;

  # The repository's own signer, served by the pre-release loop with this
  # machine's key (`releasable signing key`), in place of a signing service
  # the machine runs.
  releasable.signer = true;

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
  scripts.dev-new.exec = ''
    .cargo/new-project "$@"
  '';
  scripts.dev-new.description = "Make this copy of the template a project of its own";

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
  # The CARGO_TARGET_ variables devenv's own `env` exports are named to
  # nix/clean-env.sh, which keeps them and drops a caller's.
  enterShell = ''
    devenv_cargo_target=${lib.escapeShellArg (toString (lib.filter (name: lib.hasPrefix "CARGO_TARGET_" name && config.env.${name} != null) (lib.attrNames config.env)))}
    . ${./nix/clean-env.sh}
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
      echo "  dev-new       - Make this copy of the template a project of its own"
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
        # Each plant is a fault in the form its lint catches; formatting one can
        # write the fault out (`pub(in crate)` becomes `pub(crate)`).
        "lints/plants/**"
        # The scan's plants are fragments in the form .cargo/signal-targets catches,
        # read as a diff, not run or built.
        "lints/signals/scan/**"
        # The same, for .cargo/units-collected.
        "lints/units/**"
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

  # https://devenv.sh/tests/
  # One pass of every check of releasable.toml's [watch], reusing each result
  # stored for the same inputs. Each verdict is in
  # target/releasable/watch/status.json and each log beside it.
  enterTest = lib.mkForce ''
    status=0
    while IFS= read -r check; do
      releasable watch pass "$check" || status=1
    done < <(sed -n '/^\[\[watch\.check\]\]$/,+1s/^name = "\(.*\)"$/\1/p' releasable.toml)
    exit "$status"
  '';
}
