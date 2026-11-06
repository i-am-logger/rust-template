# A script that kills $$ from a background subshell (D5): there $$ still names the
# script, which may have ended by then, so the number may name another process.
(sleep 1; kill -TERM $$) &
