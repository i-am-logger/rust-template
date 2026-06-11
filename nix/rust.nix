{ ...
}:

{
  # Rust language configuration
  languages.rust = {
    enable = true;
    # https://devenv.sh/reference/options/#languagesrustchannel
    channel = "stable";

    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
    ];

    # Keep the wasm32 target installed so `just check-wasm`
    # (cargo check --target wasm32-unknown-unknown) works out of the box.
    # WASM-incompatible features must stay feature-gated; CI runs this gate.
    targets = [
      "wasm32-unknown-unknown"
    ];

    # Warnings are errors for every cargo invocation in the shell, matching
    # CI. devenv folds this into RUSTFLAGS. Cargo passes `--cap-lints allow`
    # to registry/git deps, so only this workspace's own crates are held to
    # it — third-party dep warnings never break the build.
    rustflags = "-D warnings";
  };
}
