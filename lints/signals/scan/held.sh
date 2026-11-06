# The twin (D5): a script that signals the group of a coproc it holds alive on its
# pipe, and a background job by its job number, which names nothing once the job has
# ended; neither is refused.
coproc held { exec setsid "$runner" sh -c 'exec cat'; }
leader=$held_PID
kill -TERM -- "-$leader"
sleep 30 &
kill %1
