{
  # `nix develop` entry point.
  #
  # This is a standalone rust-overlay devShell — it does NOT wrap devenv,
  # because devenv-as-a-flake requires `nix develop --impure` (it reads
  # DEVENV_ROOT from the environment at eval time). A plain `nix develop`
  # must Just Work, so the shell is defined directly here.
  #
  # Two ways into the same toolchain (rust-overlay stable + wasm32 target,
  # `just`, formatters), kept in sync by convention:
  #   nix develop     — this flake (no direnv/devenv needed)
  #   direnv allow     — .envrc -> use devenv (devenv.nix; also drives CI)
  description = "Rust project template dev shell (rust-overlay, nix develop)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    systems.url = "github:nix-systems/default";
  };

  outputs =
    { nixpkgs, rust-overlay, systems, ... }:
    let
      forEachSystem =
        f:
        nixpkgs.lib.genAttrs (import systems) (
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
      devShells = forEachSystem (
        pkgs:
        let
          # Stable Rust, matching devenv.nix's `languages.rust.channel = "stable"`,
          # with the wasm32 target so `just check-wasm` works out of the box.
          rust = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
              "clippy"
              "rustfmt"
            ];
            targets = [ "wasm32-unknown-unknown" ];
          };
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              pkgs.just
              pkgs.pkg-config
              pkgs.cargo-nextest
              pkgs.cargo-edit
              pkgs.cargo-watch
              # Formatters for `just fmt` in this shell (treefmt.toml drives them).
              # devenv/CI enforce the full lint suite; this is the portable subset.
              pkgs.treefmt
              pkgs.nixpkgs-fmt
              pkgs.deadnix
              pkgs.shfmt
              pkgs.ripgrep
              pkgs.fd
            ];
            env.RUST_SRC_PATH = "${rust}/lib/rustlib/src/rust/library";
          };
        }
      );
    };
}
