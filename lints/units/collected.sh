# The twin (D4): the scope is unloaded when it ends, however it ends; and a read of
# systemd-run's version starts no unit.
systemd-run --user --scope --quiet --collect --slice="$guard" "$runner" tail /dev/zero
read -r _ version _ < <(systemd-run --version)
