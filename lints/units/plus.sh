# A line that starts with "++ ": in a diff it reads "+++ ...", an added line, never
# a file header (D4).
++ systemd-run --user --scope --quiet --slice="$guard" "$runner" tail /dev/zero
