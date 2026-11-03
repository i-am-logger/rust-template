//! A line's lifecycle as typestate: building, then complete, one way.

use core::marker::PhantomData;

use crate::{ByteClass, ByteLen, BytePos, LineRecord, WordCount};

mod sealed {
    /// A line's typestate: "an abstraction of the operations currently
    /// available on an object, which may change as the program executes"
    /// [[source: aldrich-2009-typestate]] section 1. Sealed, so no other crate
    /// can add a state.
    ///
    /// ```rust
    /// use my_project_domain::{Building, BytePos, Complete, Line};
    ///
    /// // The state is the type parameter: each state has its own operations.
    /// let building: Line<Building> = Line::starting_at(BytePos::ZERO);
    /// let complete: Line<Complete> = building.complete();
    /// assert_eq!(complete.record().length().get(), 0);
    /// ```
    pub trait State {}
}

/// A line still taking bytes: the state in which `push` exists
/// [[source: aldrich-2009-typestate]] section 1. Uninhabited: it exists only
/// as a type.
///
/// ```rust
/// use my_project_domain::{Building, BytePos, Line, Pushed, Wire};
///
/// let mut line: Line<Building> = Line::starting_at(BytePos::ZERO);
/// for class in Wire::of(b"ab").classes() {
///     assert_eq!(line.push(class), Pushed::Taken);
/// }
/// assert!(!line.is_empty());
/// ```
#[derive(Debug)]
pub enum Building {}
/// A line that has ended: the state in which `record` exists
/// [[source: aldrich-2009-typestate]] section 1. Uninhabited: it exists only
/// as a type.
///
/// ```rust
/// use my_project_domain::{BytePos, Complete, Line};
///
/// let line: Line<Complete> = Line::starting_at(BytePos::ZERO).complete();
/// assert_eq!(line.record().words().get(), 0);
/// ```
#[derive(Debug)]
pub enum Complete {}

impl sealed::State for Building {}
impl sealed::State for Complete {}

/// What happened to a pushed byte: a type that says so, rather than a `bool`
/// [[source: rust-api-guidelines-type-safety]] C-CUSTOM-TYPE.
///
/// ```rust
/// use my_project_domain::{BytePos, Line, Pushed, Wire};
///
/// let mut line = Line::starting_at(BytePos::ZERO);
/// let class = Wire::of(b"x").classes().next().expect("one byte");
/// assert_eq!(line.push(class), Pushed::Taken);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[must_use]
pub enum Pushed {
    /// The byte is part of the line.
    Taken,
    /// The line is at its maximum length; the byte was refused. The caller
    /// counts it -- a refusal is never silent.
    Refused,
}

/// A line, in state `S`. POSIX's line is "a sequence of zero or more
/// non-`<newline>` characters plus a terminating `<newline>` character"
/// [[source: posix-2024-definitions]] 3.185 Line; one completed without its
/// newline is POSIX's incomplete line, "one or more non-`<newline>`
/// characters at the end of the file" (3.172). The states are typestate
/// [[source: aldrich-2009-typestate]] section 1.
///
/// ```rust
/// use my_project_domain::{BytePos, Line, Pushed, Wire};
///
/// let mut line = Line::starting_at(BytePos::ZERO);
/// for class in Wire::of(b"no newline").classes() {
///     assert_eq!(line.push(class), Pushed::Taken);
/// }
/// let record = line.complete().record();
/// assert_eq!((record.length().get(), record.words().get()), (10, 2));
/// ```
#[derive(Debug)]
pub struct Line<S: sealed::State> {
    start: BytePos,
    len: ByteLen,
    words: WordCount,
    prev: ByteClass,
    state: PhantomData<S>,
}

impl Line<Building> {
    /// A new, empty line starting at `start`.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line};
    ///
    /// let line = Line::starting_at(BytePos::ZERO);
    /// assert!(line.is_empty());
    /// assert_eq!(line.complete().record().start(), BytePos::ZERO);
    /// ```
    #[must_use]
    pub const fn starting_at(start: BytePos) -> Self {
        Self {
            start,
            len: ByteLen::ZERO,
            words: WordCount::ZERO,
            prev: ByteClass::Space,
            state: PhantomData,
        }
    }

    /// Takes one non-newline byte's class. A word is counted at its first
    /// byte.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// for class in Wire::of(b"  two  words ").classes() {
    ///     assert_eq!(line.push(class), Pushed::Taken);
    /// }
    /// assert_eq!(line.complete().record().words().get(), 2);
    /// ```
    pub fn push(&mut self, class: ByteClass) -> Pushed {
        let Some(len) = self.len.checked_grow() else {
            return Pushed::Refused;
        };
        self.len = len;
        if class == ByteClass::Other && self.prev != ByteClass::Other {
            self.words = self.words.saturating_incr();
        }
        self.prev = class;
        Pushed::Taken
    }

    /// Whether no byte has been taken yet.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// assert!(line.is_empty());
    /// let space = Wire::of(b" ").classes().next().expect("one byte");
    /// assert_eq!(line.push(space), Pushed::Taken);
    /// assert!(!line.is_empty(), "a space is a byte of the line");
    /// ```
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Ends the line. Consumes it: a completed line cannot take more bytes.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// for class in Wire::of(b"done").classes() {
    ///     assert_eq!(line.push(class), Pushed::Taken);
    /// }
    /// let complete = line.complete();
    /// assert_eq!(complete.record().length().get(), 4);
    /// ```
    #[must_use]
    pub const fn complete(self) -> Line<Complete> {
        Line {
            start: self.start,
            len: self.len,
            words: self.words,
            prev: self.prev,
            state: PhantomData,
        }
    }
}

impl Line<Complete> {
    /// The line as a record, for the host to store or send.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, LineRecord, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// for class in Wire::of(b"one two").classes() {
    ///     assert_eq!(line.push(class), Pushed::Taken);
    /// }
    /// let record: LineRecord = line.complete().record();
    /// assert_eq!(record.start(), BytePos::ZERO);
    /// assert_eq!((record.length().get(), record.words().get()), (7, 2));
    /// ```
    #[must_use]
    pub const fn record(&self) -> LineRecord {
        LineRecord::new(self.start, self.len, self.words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_counted_at_their_first_byte() {
        let mut l = Line::starting_at(BytePos::ZERO);
        for c in [
            ByteClass::Other,
            ByteClass::Other,
            ByteClass::Space,
            ByteClass::Space,
            ByteClass::Other,
        ] {
            assert_eq!(l.push(c), Pushed::Taken);
        }
        let r = l.complete().record();
        assert_eq!(r.words().get(), 2);
        assert_eq!(r.length().get(), 5);
    }

    #[test]
    fn a_full_line_refuses_and_keeps_its_length() {
        let mut l = Line::starting_at(BytePos::ZERO);
        l.len = ByteLen(u32::MAX);
        assert_eq!(l.push(ByteClass::Other), Pushed::Refused);
        assert_eq!(l.complete().record().length().get(), u32::MAX);
    }
}
