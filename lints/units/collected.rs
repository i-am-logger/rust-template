// The twin (D4): the scope is unloaded when it ends, however it ends.
let started = Command::new("systemd-run").args(["--user", "--scope", "--collect"]).spawn();
