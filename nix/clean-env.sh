# shellcheck shell=sh
# What a caller's shell exports must not change what this shell builds: cargo reads a target's
# linker, runner and flags from the environment, and a different linker rebuilds every crate.
# Sourced by the dev shell's enterShell.
for name in $(env | sed -n 's/^\(CARGO_TARGET_[A-Z0-9_]*_\(LINKER\|RUNNER\|RUSTFLAGS\|RUSTDOCFLAGS\)\)=.*/\1/p'); do
  unset "$name"
done
unset name
