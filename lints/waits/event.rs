//! The twin of `timer.rs`: the same wait for a reply that cannot come fails at once,
//! because the sender's end closing is a second event that always comes.

use std::sync::mpsc;

#[test]
fn the_reply_arrives() {
    let (sender, replies) = mpsc::channel::<u8>();
    drop(sender);
    assert!(replies.recv().is_ok());
}
