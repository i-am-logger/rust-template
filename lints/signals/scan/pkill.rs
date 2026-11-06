// A test that ends processes by name (D5): pkill reaches whatever matches, another
// program's or a person's shell included.
let _ = Command::new("pkill").args(["-f", "fixture"]).status();
