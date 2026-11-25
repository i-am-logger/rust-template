// The twin (D5): a test that signals the child it holds, one-line fixture scripts
// that signal themselves, and a message that names a kill; none is refused.
child.kill()?;
let command = "test -e switch || kill -TERM $$";
let stopped = "echo $$; exec >&-; kill -STOP $$; exec sleep 100";
let message = "a kill at the bound was not said";
let refused = "kill refused the group";
let formatter = "kill -KILL $$\n";
