//! A wait with a deadline as its backstop, through the one helper that may have
//! one: clippy refuses nothing here, where it refuses `timer.rs`'s own deadline and
//! its spin, and the wait ends at once when the sender's end closes.

#[path = "support/wait.rs"]
mod wait;

use core::time::Duration;
use std::sync::mpsc;
use wait::{Missed, event_within};

#[test]
fn a_closed_sender_ends_the_wait_at_once() {
    let (sender, replies) = mpsc::channel::<u8>();
    drop(sender);
    assert_eq!(
        event_within(&replies, Duration::from_secs(30)),
        Err(Missed::Closed)
    );
}
