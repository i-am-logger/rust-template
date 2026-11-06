# A script that kills a background job by the number $! gave it (D5): bash reaps the
# job when it ends, and the number may name another process by the time of the kill.
sleep 30 &
job=$!
kill -TERM "$job"
