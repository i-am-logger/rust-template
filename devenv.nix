{ pkgs
, config
, lib
, ...
}:
let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  packageName = cargoToml.package.name;
  packageVersion = cargoToml.package.version;
  packageDescription = cargoToml.package.description or "";
in
{
  # Set root explicitly for the devenv CLI / direnv path. (`nix develop`
  # uses the standalone flake.nix, not devenv, so this never conflicts.)
  devenv.root = lib.mkDefault (builtins.toString ./.);

  dotenv.enable = true;
  imports = [
    ./nix/rust.nix
  ];

  # Additional packages for development
  packages = [
    pkgs.git
    pkgs.pkg-config
    # Task runner — the single source of truth for dev/CI commands lives
    # in `justfile`; devenv tasks and CI both call `just` recipes.
    pkgs.just
    # Faster test runner (used by `just test`).
    pkgs.cargo-nextest
    # `cargo upgrade` for the dep-bump workflow.
    pkgs.cargo-edit
    # Auto-rebuild/re-run on file change (`just watch`).
    pkgs.cargo-watch
    # Rust-native search tooling. The host shell's grep/find wrappers are
    # broken in some environments ("-S: error while loading shared
    # libraries"), so make the canonical Rust replacements first-class.
    pkgs.ripgrep
    pkgs.fd
  ];

  # Development scripts. These stay thin: the actual commands live in the
  # `justfile` so local, devenv, and CI invocations never diverge.
  scripts.dev-ci.exec = ''
    echo "Running the full CI gate locally (just ci)..."
    just ci
  '';

  scripts.dev-run.exec = "just run \"$@\"";
  scripts.dev-build.exec = "just build";
  scripts.dev-test.exec = "just test";

  # Environment variables
  env = {
    CARGO_TARGET_DIR = "./target";
  };

  # Development shell setup
  enterShell = ''
    printf '\033[2J\033[H'
    ${pkgs.figlet}/bin/figlet "${packageName}"
    echo
    {
      ${pkgs.lib.optionalString (packageDescription != "") ''echo "• ${packageDescription}"''}
      echo -e "• \033[1mv${packageVersion}\033[0m"
      echo -e " \033[0;32m✓\033[0m Development environment ready"
    } | ${pkgs.boxes}/bin/boxes -d stone -a l -i none
    echo
    echo "Task runner (run 'just' for the full list):"
    echo "  just run      - Run the application"
    echo "  just build    - Build the application"
    echo "  just test     - Run tests"
    echo "  just ci       - Run the full CI gate (fmt + clippy + check + test + wasm)"
    echo ""
  '';

  # https://devenv.sh/integrations/treefmt/
  treefmt = {
    enable = true;
    config = {
      settings.global.excludes = [
        ".devenv.flake.nix"
        ".devenv/"
      ];
      programs = {
        nixpkgs-fmt.enable = true;
        deadnix = {
          enable = true;
          no-underscore = true;
        };
        statix.enable = true;
        # Use devenv toolchain rustfmt (supports edition 2024)
        rustfmt = {
          enable = true;
          package = config.languages.rust.toolchainPackage;
        };
        shellcheck.enable = true;
        shfmt.enable = true;
      };
    };
  };

  # https://devenv.sh/git-hooks/
  git-hooks.settings.rust.cargoManifestPath = "./Cargo.toml";

  # Use the same Rust toolchain for git-hooks as for development
  git-hooks.tools = {
    cargo = lib.mkForce config.languages.rust.toolchainPackage;
    clippy = lib.mkForce config.languages.rust.toolchainPackage;
    rustfmt = lib.mkForce config.languages.rust.toolchainPackage;
  };

  git-hooks.hooks = {
    treefmt.enable = true;
    clippy.enable = true;
  };

  # https://devenv.sh/tasks/
  # Each task delegates to the matching `just` recipe so `devenv test`,
  # the git hooks, and CI all run the exact same commands as a developer.
  tasks = {
    "test:fmt".exec = "just fmt-check";
    "test:clippy".exec = "just lint";
    "test:check".exec = "just check";
    "test:unit".exec = "just test";
    "test:wasm".exec = "just check-wasm";
  };

  # https://devenv.sh/tests/
  enterTest = lib.mkForce "devenv tasks run test:fmt test:clippy test:check test:unit test:wasm";
}
