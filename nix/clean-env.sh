# shellcheck shell=sh
# What a caller's shell exports must not change what this shell builds: cargo reads a target's
# linker, runner and flags from the environment, and a different linker rebuilds every crate.
# A variable devenv's own `env` exports is kept: enterShell names those in $devenv_cargo_target,
# and devenv has already set their values. Sourced by the dev shell's enterShell.
: "${devenv_cargo_target?enterShell names the CARGO_TARGET_ variables devenv exports}"
for name in $(env | sed -n 's/^\(CARGO_TARGET_[A-Z0-9_]*_\(LINKER\|RUNNER\|RUSTFLAGS\|RUSTDOCFLAGS\)\)=.*/\1/p'); do
  case " $devenv_cargo_target " in
  *" $name "*) ;;
  *) unset "$name" ;;
  esac
done
unset name devenv_cargo_target
