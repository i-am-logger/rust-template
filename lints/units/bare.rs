// A test that starts a scope with no --collect (D4): killed, it stays loaded as failed.
let started = Command::new("systemd-run").args(["--user", "--scope", "--quiet"]).spawn();
