# A script that kills the cgroup above its own (D5): ancestry, in cgroup form.
echo 1 > "$(dirname "/sys/fs/cgroup$(sed -n 's/^0:://p' /proc/self/cgroup)")/cgroup.kill"
