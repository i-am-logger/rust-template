# The twin (D5): a script that signals the group of the process it started, held in
# a variable from $!, and of a coproc it holds; neither is refused.
setsid "$runner" sh -c 'exec cat' < "$input" &
leader=$!
kill -TERM -- "-$leader"
coproc held { exec cat; }
kill -KILL "$held_PID" 2> /dev/null || true
