//! The one wait with a deadline (D2): it ends on the event, at once when the
//! sender's end closes, and, as a backstop, when the stated deadline passes. Every
//! other timed wait, and every poll and sleep, is refused by clippy.

use core::time::Duration;
use std::sync::mpsc::{Receiver, RecvTimeoutError};

/// Why a wait ended with no event.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Missed {
    /// The sender's end closed, so the event cannot come.
    Closed,
    /// The deadline passed first.
    Deadline,
}

/// The next event on `events`, or why there is none.
///
/// # Errors
///
/// [`Missed::Closed`] as soon as the sender's end closes, and
/// [`Missed::Deadline`] once `deadline` passes with neither.
pub(crate) fn event_within<T>(events: &Receiver<T>, deadline: Duration) -> Result<T, Missed> {
    #[expect(
        clippy::disallowed_methods,
        reason = "D2: the one wait with a deadline"
    )]
    let waited = events.recv_timeout(deadline);
    waited.map_err(|missed| match missed {
        RecvTimeoutError::Disconnected => Missed::Closed,
        RecvTimeoutError::Timeout => Missed::Deadline,
    })
}
