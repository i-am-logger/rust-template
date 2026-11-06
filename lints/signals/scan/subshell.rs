// A test whose one-line fixture script kills $$ from a background subshell (D5):
// there $$ still names the script, which may have ended by then.
let command = "(sleep 1; kill -TERM $$; true) &";
