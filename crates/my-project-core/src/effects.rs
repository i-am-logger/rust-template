//! A bounded effect queue: a fixed array and a length, no allocation.

use my_project_domain::{Effect, Millis};

/// What a push did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[must_use]
pub(crate) enum Queued {
    /// The effect is queued.
    Taken,
    /// The queue was full; the effect was dropped and must be counted.
    Dropped,
}

/// Up to `N` effects, in order. The host drains it between events; a
/// machine's queue is read through [`crate::Machine::effects`].
///
/// ```rust
/// use my_project_core::Effects;
///
/// let queue: Effects<4> = Effects::default();
/// assert!(queue.as_slice().is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct Effects<const N: usize> {
    buf: [Effect; N],
    len: Slots,
}

/// How many slots are used. Private: only the queue counts its own slots.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Slots(usize);

/// What fills an unused slot. Never read: [`Effects::as_slice`] stops at the
/// length.
const VACANT: Effect = Effect::Idle(Millis::ZERO);

impl<const N: usize> Effects<N> {
    const NONZERO: () = assert!(N > 0, "an effect queue needs at least one slot");

    /// An empty queue. A queue of no slots does not compile.
    ///
    /// ```rust
    /// use my_project_core::Effects;
    ///
    /// const QUEUE: Effects<2> = Effects::new();
    /// assert_eq!(QUEUE.as_slice().len(), 0);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// use my_project_core::Effects;
    ///
    /// let none: Effects<0> = Effects::new();
    /// assert!(none.as_slice().is_empty());
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        let () = Self::NONZERO;
        Self {
            buf: [VACANT; N],
            len: Slots(0),
        }
    }

    /// The queued effects, oldest first. Borrowed: nothing is copied.
    ///
    /// ```rust
    /// use my_project_core::{Effect, Effects};
    ///
    /// let queue: Effects<3> = Effects::new();
    /// let queued: &[Effect] = queue.as_slice();
    /// assert!(queued.is_empty(), "the slice stops at the length, not at N");
    /// ```
    #[must_use]
    pub fn as_slice(&self) -> &[Effect] {
        &self.buf[..self.len.0]
    }

    pub(crate) fn push(&mut self, e: Effect) -> Queued {
        match self.buf.get_mut(self.len.0) {
            Some(slot) => {
                *slot = e;
                self.len.0 += 1;
                Queued::Taken
            }
            None => Queued::Dropped,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.len = Slots(0);
    }
}

impl<const N: usize> Default for Effects<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use my_project_domain::Millis;

    #[test]
    fn a_queue_holds_its_effects_in_order_until_full() {
        let mut q: Effects<2> = Effects::new();
        let at = |ms| Effect::Idle(Millis::from_host(ms));
        assert_eq!(q.push(at(1)), Queued::Taken);
        assert_eq!(q.push(at(2)), Queued::Taken);
        assert_eq!(q.push(at(3)), Queued::Dropped);
        assert_eq!(q.as_slice(), &[at(1), at(2)]);
        q.clear();
        assert!(q.as_slice().is_empty());
    }
}
