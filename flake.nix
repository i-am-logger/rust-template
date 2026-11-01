{
  # The project's built binaries, for whoever takes it through Nix:
  # `packages.<system>.default`.
  #
  # Nothing here runs a test. The continuous CI runs them where a change
  # lands (.config/continuous-ci.toml), so a build is a compile and nothing
  # more. The development shell is devenv's (devenv.nix).
  description = "A Rust CLI project";

  inputs = {
    nixpkgs.url = "github:cachix/devenv-nixpkgs/rolling";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      # The systems the package is built on and the checks pass on. Another
      # system goes on only after a build there.
      systems = [
        "x86_64-linux"
      ];
      forEachSystem =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );
    in
    {
      packages = forEachSystem (
        pkgs:
        let
          fs = pkgs.lib.fileset;
          manifest = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
          # The toolchain the dev shell uses, from the same file.
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };
        in
        {
          default = rustPlatform.buildRustPackage {
            pname = manifest.name;
            inherit (manifest) version;
            # What cargo reads to build the binary. Tests and docs are not
            # inputs, so an edit to them rebuilds nothing.
            src = fs.toSource {
              root = ./.;
              fileset = fs.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./src
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            doCheck = false;
          };
        }
      );
    };
}
