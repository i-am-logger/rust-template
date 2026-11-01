_:

{
  # Rust language configuration
  languages.rust = {
    enable = true;
    # The toolchain (version, components, targets) is rust-toolchain.toml,
    # which the flake's build reads too.
    toolchainFile = ../rust-toolchain.toml;

    # Warnings are errors for every cargo invocation in the shell, so every
    # check runs under them. devenv folds this into RUSTFLAGS. Cargo passes
    # `--cap-lints allow` to registry/git deps, so only this workspace's own
    # crates are held to it — third-party dep warnings never break the build.
    rustflags = "-D warnings";
  };
}
