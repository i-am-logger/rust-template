//! A test that allocates without end, and its twin, which holds a little and
//! passes. Under the memory bound of `.cargo/bound-test` the first is killed by
//! SIGKILL, long before nextest's timer would end it.

use std::hint::black_box;

/// One mebibyte, written so that every page of it is held.
fn mebibyte() -> Vec<u8> {
    vec![1_u8; 1 << 20]
}

#[test]
fn grows_without_end() {
    let mut held = Vec::new();
    loop {
        held.push(black_box(mebibyte()));
    }
}

#[test]
fn holds_a_little() {
    let held: Vec<Vec<u8>> = (0..16).map(|_| black_box(mebibyte())).collect();
    assert_eq!(held.len(), 16);
}
