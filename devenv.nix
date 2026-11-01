{ pkgs
, config
, lib
, inputs
, ...
}:
let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  packageName = cargoToml.package.name;
  packageVersion = cargoToml.package.version;
  packageDescription = cargoToml.package.description or "";
in
{
  devenv.root = lib.mkDefault (builtins.toString ./.);

  dotenv.enable = true;
  imports = [
    ./nix/rust.nix
  ];

  # Additional packages for development
  packages = [
    pkgs.git
    pkgs.pkg-config
    # The test runner of the `tests` check (.config/continuous-ci.toml).
    pkgs.cargo-nextest
    # `cargo upgrade` for the dep-bump workflow.
    pkgs.cargo-edit
    # Auto-rebuild/re-run on file change (`dev-watch`).
    pkgs.cargo-watch
    # Rust-native search tooling. The host shell's grep/find wrappers are
    # broken in some environments ("-S: error while loading shared
    # libraries"), so make the canonical Rust replacements first-class.
    pkgs.ripgrep
    pkgs.fd
    # Release and CI tooling, pinned by devenv.yaml: `radicle-release`,
    # `continuous-ci` (runs the check list in .config/continuous-ci.toml) and
    # `dev-commit` (commits named paths after a format check of exactly those).
    inputs.radicle-release.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];

  # There are no git hooks: a hook framework sets every unstaged change in the
  # checkout aside while its hooks run, which in a checkout several writers
  # share hides their uncommitted work. Commits go through `dev-commit`.

  scripts.dev-run.exec = ''cargo run --release -- "$@"'';
  scripts.dev-build.exec = "cargo build --release";
  scripts.dev-watch.exec = ''cargo watch --clear -x "run -- $*"'';

  # Development shell setup. The banner goes to stderr, so the output of
  # `devenv shell -- <cmd>` is that command's output alone.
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
      echo "Commands:"
      echo "  dev-run        - Run the application (release)"
      echo "  dev-build      - Build the application (release)"
      echo "  dev-watch      - Rebuild and re-run on every change"
      echo "  continuous-ci  - One pass of the check list (.config/continuous-ci.toml)"
      echo "  dev-commit     - Commit named paths after a format check"
      echo ""
    } >&2
  '';

  # https://devenv.sh/integrations/treefmt/
  #
  # `treefmt` is the one formatter for the whole tree, and the entry point of
  # the `format` check and of `dev-commit`, so the two always agree.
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

  # Entering the shell formats nothing: treefmt runs where it is asked for
  # (the `format` check, `dev-commit`), never over a checkout whose other files
  # may be another writer's work in progress.
  tasks."devenv:treefmt:run".before = lib.mkForce [ ];
}
