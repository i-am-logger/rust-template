# A script that signals the number a pid file names (D5): after a crash the number
# may name any process.
kill -TERM "$(cat "$target/pass.pid")"
