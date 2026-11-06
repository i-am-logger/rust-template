//! The one wait with a deadline (D2) ends on its event, at once when the sender's
//! end closes, and at its deadline when neither comes.

#[path = "support/wait.rs"]
mod wait;

use core::time::Duration;
use std::sync::mpsc;
use wait::{Missed, event_within};

/// A deadline no test here reaches: each ends on an event first.
const BACKSTOP: Duration = Duration::from_secs(30);

#[test]
fn the_event_ends_the_wait() {
    let (sender, events) = mpsc::channel();
    sender.send(7_u8).expect("the receiver is held");
    assert_eq!(event_within(&events, BACKSTOP), Ok(7));
}

#[test]
fn a_closed_sender_ends_the_wait_at_once() {
    let (sender, events) = mpsc::channel::<u8>();
    drop(sender);
    assert_eq!(event_within(&events, BACKSTOP), Err(Missed::Closed));
}

#[test]
fn the_deadline_ends_a_wait_nothing_else_ends() {
    let (_sender, events) = mpsc::channel::<u8>();
    assert_eq!(event_within(&events, Duration::ZERO), Err(Missed::Deadline));
}
