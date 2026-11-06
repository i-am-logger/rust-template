#!/bin/sh
# usage: outside.sh <pid>
#
# A test that signals a process outside its run (D5): the process that started its
# runner, as the 11:23:26 incident signalled its parent. Under the runner the signal
# is refused (EPERM), so the process lives; .cargo/contain-proof runs this with a
# shell of its own as that process, never one it did not start. Says how the kill
# ended.
kill -TERM "$1" 2>&1
echo "sent $?"
