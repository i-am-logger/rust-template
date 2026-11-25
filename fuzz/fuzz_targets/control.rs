//! The positive control: a `u8` overflow on the first byte, which a build with
//! overflow checks turns into a panic and libFuzzer into a crash. The fuzz check
//! is red unless this target crashes: it shows the flags are live and that a crash
//! fails the check.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Some(&first) = data.first() {
        let _sum: u8 = core::hint::black_box(first) + 200;
    }
});
