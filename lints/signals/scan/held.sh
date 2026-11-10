# The twin (D5): a script that signals the group of a coproc it holds alive on its
# pipe, and a background job by its job number, which names nothing once the job has
# ended, and messages that name a kill; none is refused.
coproc held { exec setsid "$runner" sh -c 'exec cat'; }
leader=$held_PID
kill -TERM -- "-$leader"
sleep 30 &
kill %1
echo "kill refused the group"
refused "a kill at the bound unsaid" "$runner"
echo "an escaped \" stays inside: a kill at the bound"
