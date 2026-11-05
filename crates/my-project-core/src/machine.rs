//! The state machine.

use core::mem;

use my_project_domain::{
    Building, ByteClass, BytePos, Effect, Elapsed, Event, Line, Millis, Pushed, ReadLen, Tally,
    Wire,
};

use crate::effects::{Effects, Queued};

/// What the machine refused, by kind. A refusal is always counted, never
/// silent: the host reads these to know what it lost.
///
/// ```rust
/// use my_project_core::{Elapsed, Event, Machine, Wire};
///
/// // One slot, two lines: the second line's effect is refused and counted.
/// let mut machine: Machine<1> = Machine::new(Elapsed::threshold_ms(10));
/// machine.handle(Event::Bytes(Wire::of(b"a\nb\n")));
/// let refused = machine.refused();
/// assert_eq!((refused.effects.get(), refused.bytes.get(), refused.after_end.get()), (1, 0, 0));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Refusals {
    /// Bytes beyond a line's maximum length.
    pub bytes: Tally,
    /// Effects that found the queue full.
    pub effects: Tally,
    /// Events that arrived after [`Event::End`].
    pub after_end: Tally,
}

impl Refusals {
    /// Nothing refused yet.
    const NONE: Self = Self {
        bytes: Tally::ZERO,
        effects: Tally::ZERO,
        after_end: Tally::ZERO,
    };

    /// Every refusal of every kind.
    ///
    /// ```rust
    /// use my_project_core::{Elapsed, Event, Machine, Wire};
    ///
    /// let mut machine: Machine<1> = Machine::new(Elapsed::threshold_ms(10));
    /// machine.handle(Event::Bytes(Wire::of(b"a\nb\n")));
    /// machine.handle(Event::End);
    /// machine.handle(Event::End);
    /// // One effect found the queue full, one event came after the end.
    /// assert_eq!(machine.refused().total().get(), 2);
    /// ```
    #[must_use]
    pub const fn total(&self) -> Tally {
        self.bytes
            .saturating_add(self.effects)
            .saturating_add(self.after_end)
    }
}

/// Whether input has ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    /// More input may come.
    Open,
    /// [`Event::End`] has arrived; every later event is refused.
    Ended,
}

/// Whether bytes arrived since the last tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Activity {
    /// Bytes arrived since the last tick.
    Seen,
    /// No bytes arrived since the last tick.
    Quiet,
}

/// Whether the current quiet spell has been reported.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Idle {
    /// Not reported yet.
    Pending,
    /// Reported: this spell owes no more.
    Reported,
}

/// Counts lines and words in a byte stream, and reports when the stream goes
/// quiet. Holds at most `N` unread effects.
///
/// ```rust
/// use my_project_core::{Effect, Elapsed, Event, Machine, Millis, Wire};
///
/// let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(100));
/// machine.handle(Event::Bytes(Wire::of(b"one two\n")));
/// machine.handle(Event::Tick(Millis::from_host(0)));
/// machine.handle(Event::Tick(Millis::from_host(100)));
/// let Some(Effect::Line(line)) = machine.effects().first() else {
///     panic!("the line comes first");
/// };
/// assert_eq!((line.length().get(), line.words().get()), (7, 2));
/// assert_eq!(machine.effects()[1], Effect::Idle(Millis::from_host(100)));
/// ```
#[derive(Debug)]
pub struct Machine<const N: usize> {
    /// How far into the stream the machine has read.
    pos: BytePos,
    /// The line taking bytes now.
    line: Line<Building>,
    /// Whether input has ended.
    phase: Phase,
    /// Whether bytes arrived since the last tick.
    activity: Activity,
    /// Whether the current quiet spell has been reported.
    idle: Idle,
    /// The tick that last saw input arrive.
    last_input: Millis,
    /// How long a quiet spell lasts before it is reported.
    idle_after: Elapsed,
    /// What the machine owes the host.
    effects: Effects<N>,
    /// What the machine has refused.
    refused: Refusals,
}

impl<const N: usize> Machine<N> {
    /// A machine at the start of a stream, reporting a quiet spell of
    /// `idle_after` or longer.
    ///
    /// ```rust
    /// use my_project_core::{Elapsed, Machine};
    ///
    /// let machine: Machine<8> = Machine::new(Elapsed::threshold_ms(1_000));
    /// assert!(machine.effects().is_empty());
    /// assert_eq!(machine.refused().total().get(), 0);
    /// ```
    #[must_use]
    pub const fn new(idle_after: Elapsed) -> Self {
        Self {
            pos: BytePos::ZERO,
            line: Line::starting_at(BytePos::ZERO),
            phase: Phase::Open,
            activity: Activity::Quiet,
            idle: Idle::Pending,
            last_input: Millis::ZERO,
            idle_after,
            effects: Effects::new(),
            refused: Refusals::NONE,
        }
    }

    /// Takes one event. Never blocks, never allocates, never fails: what it
    /// cannot keep it refuses and counts in [`Machine::refused`].
    ///
    /// ```rust
    /// use my_project_core::{Effect, Elapsed, Event, Machine, Wire};
    ///
    /// let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
    /// // How the host splits the input into reads does not change the result.
    /// machine.handle(Event::Bytes(Wire::of(b"spl")));
    /// machine.handle(Event::Bytes(Wire::of(b"it\n")));
    /// assert!(matches!(machine.effects(), [Effect::Line(line)] if line.length().get() == 5));
    /// ```
    pub fn handle(&mut self, event: Event<'_>) {
        if self.phase == Phase::Ended {
            self.refused.after_end = self.refused.after_end.saturating_incr();
            return;
        }
        match event {
            Event::Bytes(wire) => self.bytes(wire),
            Event::Tick(now) => self.tick(now),
            Event::End => self.end(),
        }
    }

    /// The effects owed since the last [`Machine::clear_effects`], oldest
    /// first. Borrowed: the host reads them where they sit.
    ///
    /// ```rust
    /// use my_project_core::{Effect, Elapsed, Event, Machine, Wire};
    ///
    /// let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
    /// machine.handle(Event::Bytes(Wire::of(b"a\nbc\n")));
    /// let lengths: Vec<u32> = machine
    ///     .effects()
    ///     .iter()
    ///     .filter_map(|effect| match effect {
    ///         Effect::Line(line) => Some(line.length().get()),
    ///         Effect::Idle(_) => None,
    ///     })
    ///     .collect();
    /// assert_eq!(lengths, [1, 2], "oldest first");
    /// ```
    #[must_use]
    pub const fn effects(&self) -> &[Effect] {
        self.effects.as_slice()
    }

    /// Forgets the effects the host has read.
    ///
    /// ```rust
    /// use my_project_core::{Elapsed, Event, Machine, Wire};
    ///
    /// let mut machine: Machine<1> = Machine::new(Elapsed::threshold_ms(10));
    /// machine.handle(Event::Bytes(Wire::of(b"a\n")));
    /// machine.clear_effects();
    /// assert!(machine.effects().is_empty());
    /// // The slot is free again: the next line is queued, not refused.
    /// machine.handle(Event::Bytes(Wire::of(b"b\n")));
    /// assert_eq!((machine.effects().len(), machine.refused().total().get()), (1, 0));
    /// ```
    pub const fn clear_effects(&mut self) {
        self.effects.clear();
    }

    /// Everything refused so far.
    ///
    /// ```rust
    /// use my_project_core::{Elapsed, Event, Machine, Wire};
    ///
    /// let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
    /// machine.handle(Event::End);
    /// machine.handle(Event::Bytes(Wire::of(b"late\n")));
    /// assert_eq!(machine.refused().after_end.get(), 1);
    /// assert!(machine.effects().is_empty());
    /// ```
    #[must_use]
    pub const fn refused(&self) -> Refusals {
        self.refused
    }

    /// Takes a read, byte class by byte class.
    fn bytes(&mut self, wire: Wire<'_>) {
        if !wire.is_empty() {
            self.activity = Activity::Seen;
        }
        for class in wire.classes() {
            self.pos = self.pos.saturating_advance(ReadLen::ONE);
            match class {
                ByteClass::Newline => self.finish_line(),
                ByteClass::Space | ByteClass::Other => {
                    if self.line.push(class) == Pushed::Refused {
                        self.refused.bytes = self.refused.bytes.saturating_incr();
                    }
                }
            }
        }
    }

    /// Takes the clock: ends activity, or reports a quiet spell that lasted.
    fn tick(&mut self, now: Millis) {
        match self.activity {
            Activity::Seen => {
                self.last_input = now;
                self.activity = Activity::Quiet;
                self.idle = Idle::Pending;
            }
            Activity::Quiet => {
                if self.idle == Idle::Pending && now.since(self.last_input) >= self.idle_after {
                    self.idle = Idle::Reported;
                    self.emit(Effect::Idle(now));
                }
            }
        }
    }

    /// Ends the input, completing a last line that has no newline.
    fn end(&mut self) {
        if !self.line.is_empty() {
            self.finish_line();
        }
        self.phase = Phase::Ended;
    }

    /// Ends the current line and starts the next at the current position.
    fn finish_line(&mut self) {
        let done = mem::replace(&mut self.line, Line::starting_at(self.pos)).complete();
        self.emit(Effect::Line(done.record()));
    }

    /// Queues `effect`, counting it if the queue is full.
    fn emit(&mut self, effect: Effect) {
        if self.effects.push(effect) == Queued::Dropped {
            self.refused.effects = self.refused.effects.saturating_incr();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines<const N: usize>(machine: &Machine<N>) -> usize {
        machine
            .effects()
            .iter()
            .filter(|effect| matches!(effect, Effect::Line(_)))
            .count()
    }

    #[test]
    fn a_full_queue_drops_and_counts() {
        let mut machine: Machine<2> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::Bytes(Wire::of(b"a\nb\nc\n")));
        assert_eq!(lines(&machine), 2);
        assert_eq!(machine.refused().effects.get(), 1);
        assert_eq!(machine.refused().total().get(), 1);
    }

    #[test]
    fn clearing_forgets_what_was_read_and_the_queue_refills_from_empty() {
        let mut machine: Machine<2> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::Bytes(Wire::of(b"a\nb\n")));
        assert_eq!(lines(&machine), 2);
        machine.clear_effects();
        assert_eq!(machine.effects(), []);
        machine.handle(Event::Bytes(Wire::of(b"c\nd\n")));
        assert_eq!(lines(&machine), 2);
        assert_eq!(
            machine.refused().effects.get(),
            0,
            "a cleared queue has room again"
        );
    }

    #[test]
    fn an_empty_read_is_not_activity() {
        let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::Bytes(Wire::of(b"x")));
        machine.handle(Event::Tick(Millis::from_host(100)));
        machine.handle(Event::Bytes(Wire::of(b"")));
        machine.handle(Event::Tick(Millis::from_host(200)));
        assert_eq!(machine.effects(), &[Effect::Idle(Millis::from_host(200))]);
    }

    #[test]
    fn events_after_the_end_are_refused_and_counted() {
        let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::End);
        machine.handle(Event::Bytes(Wire::of(b"late\n")));
        assert_eq!(lines(&machine), 0);
        assert_eq!(machine.refused().after_end.get(), 1);
    }

    #[test]
    fn the_last_line_needs_no_newline() {
        let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::Bytes(Wire::of(b"one two")));
        assert_eq!(lines(&machine), 0);
        machine.handle(Event::End);
        assert_eq!(lines(&machine), 1);
    }

    #[test]
    fn a_quiet_spell_is_reported_once_and_only_after_the_threshold() {
        let mut machine: Machine<4> = Machine::new(Elapsed::threshold_ms(10));
        machine.handle(Event::Bytes(Wire::of(b"x")));
        machine.handle(Event::Tick(Millis::from_host(100)));
        machine.handle(Event::Tick(Millis::from_host(109)));
        assert_eq!(machine.effects(), [], "9 ms is under the threshold");
        machine.handle(Event::Tick(Millis::from_host(110)));
        machine.handle(Event::Tick(Millis::from_host(500)));
        assert_eq!(machine.effects(), &[Effect::Idle(Millis::from_host(110))]);
    }
}
