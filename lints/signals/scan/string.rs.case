// A test that hands a shell a kill in a string (D5): the string is a script, and its
// target is a number the test does not hold.
let _ = Command::new("bash").args(["-c", "kill -TERM $target"]).status();
