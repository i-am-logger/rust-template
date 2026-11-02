_:

{
  # Rust language configuration
  languages.rust = {
    enable = true;
    # The toolchain (version, components, targets) is rust-toolchain.toml.
    # rust-overlay fetches the targets alongside the toolchain, so a
    # `cargo build --target <triple>` needs no extra setup step.
    toolchainFile = ../rust-toolchain.toml;

    # Warnings are errors for every cargo invocation in the shell, so every
    # check runs under them.
    # devenv folds this into the RUSTFLAGS env var (languages.rust.rustflags).
    # Cargo passes `--cap-lints allow` to registry/git dependencies, so only
    # this project's own crates are held to it — a warning in a third-party
    # dependency never breaks the build.
    rustflags = "-D warnings";
  };
}
