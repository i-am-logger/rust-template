//! The core machine on any bytes, in reads of any length: see `bodies/machine.rs`.
#![no_main]

#[path = "../bodies/machine.rs"]
mod machine;

libfuzzer_sys::fuzz_target!(|data: &[u8]| machine::check(data));
