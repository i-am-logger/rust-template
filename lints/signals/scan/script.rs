// A test whose fixture script, on lines of its own, kills itself from a subshell
// (D5): a script on several lines is not seen whole, so any kill in one is refused.
let script = r#"
kill -TERM $$
"#;
