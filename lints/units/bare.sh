# A script that starts a scope with no --collect (D4): killed at its bound, the scope
# stays loaded as failed, and the service manager reports itself degraded.
systemd-run --user --scope --quiet --slice="$guard" "$runner" tail /dev/zero
