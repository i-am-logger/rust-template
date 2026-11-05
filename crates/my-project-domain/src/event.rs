//! The core's whole vocabulary: events in, effects out.

use zerocopy::byteorder::little_endian;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, TryFromBytes};

use crate::{ByteLen, BytePos, Millis, Wire, WordCount};

/// Everything that can happen to the core.
///
/// The host turns the outside world --
/// a read, the clock, the end of input -- into one of these (pillar 2). The
/// core is sans-I/O: "defined entirely in terms of synchronous functions
/// returning synchronous results, and that does not block or wait for any
/// form of I/O" [[source: sans-io §What Is An I/O-Free Protocol Implementation?]].
///
/// [[concept: host-event]].
///
/// ```rust
/// use my_project_domain::{Event, Millis, ReadLen, Wire};
///
/// let buf = *b"hello\n";
/// let read = Event::Bytes(Wire::of(&buf));
/// assert!(matches!(read, Event::Bytes(wire) if wire.len() == ReadLen::of(&buf)));
/// assert!(matches!(Event::Tick(Millis::ZERO), Event::Tick(at) if at == Millis::ZERO));
/// ```
#[derive(Clone, Copy, Debug)]
pub enum Event<'input> {
    /// A read's bytes, borrowed.
    Bytes(Wire<'input>),
    /// The host's clock, read by the host.
    Tick(Millis),
    /// No more input will come.
    End,
}

/// Everything the core can owe the host. Queued, and polled by the host --
/// never a callback: produced "in response to the calling code's request"
/// [[source: sans-io §Events]].
///
/// [[concept: owed-output]].
///
/// ```rust
/// use my_project_domain::{BytePos, Effect, Line, Millis, Pushed, Wire};
///
/// let mut line = Line::starting_at(BytePos::ZERO);
/// for class in Wire::of(b"hi").classes() {
///     assert_eq!(line.push(class), Pushed::Taken);
/// }
/// let owed = [Effect::Line(line.complete().record()), Effect::Idle(Millis::ZERO)];
/// assert!(matches!(owed[0], Effect::Line(record) if record.length().get() == 2));
/// assert_eq!(owed[1], Effect::Idle(Millis::from_host(0)));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// A line ended.
    Line(LineRecord),
    /// No input arrived for the configured threshold, as of this time.
    Idle(Millis),
}

/// The byte that marks a [`LineRecord`]: one place, which [`RecordKind`] and
/// [`LineRecord::new`] both use.
const LINE: u8 = 1;
/// The byte of a [`LineRecord`]'s current layout: one place, which
/// [`LineVersion`] and [`LineRecord::new`] both use.
const LINE_V1: u8 = 1;

/// What a stored record is: the first byte of every record this crate
/// defines.
///
/// Read back through a checked accessor, since a byte off a disk or a
/// socket is not necessarily one of these: "Rust's field-less enums can only
/// legally hold the discriminant values"
/// [[source: rust-reference-type-layout §The C representation]], field-less
/// enums, so the byte is read with zerocopy's `TryFromBytes`, for "types for
/// which some bit patterns are valid" [[source: zerocopy-0.8.63-lib §`TryFromBytes`]].
///
/// [[concept: record-kind]].
///
/// ```rust
/// use my_project_domain::{ByteLen, BytePos, LineRecord, RecordKind, WordCount};
/// use zerocopy::{FromBytes, IntoBytes};
///
/// let record = LineRecord::new(BytePos::ZERO, ByteLen::ZERO, WordCount::ZERO);
/// assert_eq!(record.kind(), Some(RecordKind::Line));
///
/// // A first byte that names no kind is refused, not trusted.
/// let mut bytes = [0_u8; 18];
/// bytes[0] = 0xff;
/// let foreign = LineRecord::read_from_bytes(&bytes[..]).expect("18 bytes");
/// assert_eq!(foreign.kind(), None);
/// assert_eq!(record.as_bytes()[0], 1);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug, TryFromBytes, KnownLayout, Immutable)]
#[repr(u8)]
pub enum RecordKind {
    /// A [`LineRecord`].
    Line = LINE,
}

/// The layout of a [`LineRecord`]: its second byte.
///
/// A new layout is a new
/// variant, so stored bytes of an older one are still told apart. One byte:
/// "a field-less enum with a u8 representation can only have discriminants
/// between 0 and 255 inclusive" [[source: rust-reference-type-layout §The primitive representations]].
///
/// [[concept: line-version]].
///
/// ```rust
/// use my_project_domain::{ByteLen, BytePos, LineRecord, LineVersion, WordCount};
/// use zerocopy::IntoBytes;
///
/// let record = LineRecord::new(BytePos::ZERO, ByteLen::ZERO, WordCount::ZERO);
/// assert_eq!(record.version(), Some(LineVersion::V1));
/// assert_eq!(record.as_bytes()[1], 1);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug, TryFromBytes, KnownLayout, Immutable)]
#[repr(u8)]
pub enum LineVersion {
    /// Kind, version, start, length and words, little-endian, 18 bytes.
    V1 = LINE_V1,
}

/// One line's summary as a host stores or sends it: a record whose bytes are
/// a contract (pillar 4).
///
/// `repr(C)` with no padding, every multi-byte field
/// little-endian, its kind and version first, any 18 bytes a value -- so a
/// host writes it with `as_bytes()` and reads it back with
/// `read_from_bytes()`, no `unsafe` on either side, and checks
/// [`LineRecord::kind`] and [`LineRecord::version`] before trusting the rest.
///
/// `repr(C)` lays the fields out "in declaration order"
/// [[source: rust-reference-type-layout §`#[repr(C)]` Structs]]; the
/// multi-byte fields are zerocopy's byte-order types, which "have alignment 1,
/// and take a type parameter specifying the byte order"
/// [[source: zerocopy-0.8.63-byteorder §module docs]], so no padding falls
/// between them.
///
/// [[concept: line-record]].
///
/// ```rust
/// use my_project_domain::{BytePos, LineRecord, Line, Pushed, Wire};
/// use zerocopy::{FromBytes, IntoBytes};
///
/// let mut line = Line::starting_at(BytePos::ZERO);
/// for class in Wire::of(b"one two").classes() {
///     assert_eq!(line.push(class), Pushed::Taken);
/// }
/// let record = line.complete().record();
///
/// // 18 bytes out, the same record back.
/// let bytes = record.as_bytes();
/// assert_eq!(bytes.len(), 18);
/// assert_eq!(LineRecord::read_from_bytes(bytes), Ok(record));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct LineRecord {
    /// The first byte: what [`LineRecord::kind`] reads back.
    kind: u8,
    /// The second byte: what [`LineRecord::version`] reads back.
    version: u8,
    /// Where the line starts in the stream.
    start: little_endian::U64,
    /// The line's length in bytes, newline excluded.
    len: little_endian::U32,
    /// How many words the line holds.
    words: little_endian::U32,
}

// The layout is part of the contract with hosts that read it as bytes.
const _: () = assert!(
    size_of::<LineRecord>() == 18,
    "a line record is 18 bytes on every host"
);

impl LineRecord {
    /// A line of `len` bytes holding `words` words, starting at `start`, in
    /// the current layout.
    ///
    /// ```rust
    /// use my_project_domain::{ByteLen, BytePos, LineRecord, WordCount};
    ///
    /// let record = LineRecord::new(BytePos::ZERO, ByteLen::ZERO, WordCount::ZERO);
    /// assert_eq!(record.start(), BytePos::ZERO);
    /// assert_eq!(record.length(), ByteLen::ZERO);
    /// assert_eq!(record.words(), WordCount::ZERO);
    /// ```
    #[must_use]
    pub const fn new(start: BytePos, len: ByteLen, words: WordCount) -> Self {
        Self {
            kind: LINE,
            version: LINE_V1,
            start: little_endian::U64::new(start.get()),
            len: little_endian::U32::new(len.get()),
            words: little_endian::U32::new(words.get()),
        }
    }

    /// What the stored bytes say this record is: `None` where its first byte
    /// names no kind.
    ///
    /// ```rust
    /// use my_project_domain::{LineRecord, RecordKind};
    /// use zerocopy::FromBytes;
    ///
    /// let mut bytes = [0_u8; 18];
    /// bytes[0] = 1;
    /// let ours = LineRecord::read_from_bytes(&bytes[..]).expect("18 bytes");
    /// assert_eq!(ours.kind(), Some(RecordKind::Line));
    /// bytes[0] = 9;
    /// let other = LineRecord::read_from_bytes(&bytes[..]).expect("18 bytes");
    /// assert_eq!(other.kind(), None);
    /// ```
    #[must_use]
    pub fn kind(&self) -> Option<RecordKind> {
        RecordKind::try_read_from_bytes(&[self.kind]).ok()
    }

    /// Which layout the stored bytes say this is: `None` where its second
    /// byte names none.
    ///
    /// ```rust
    /// use my_project_domain::{LineRecord, LineVersion};
    /// use zerocopy::FromBytes;
    ///
    /// let mut bytes = [0_u8; 18];
    /// bytes[1] = 1;
    /// let v1 = LineRecord::read_from_bytes(&bytes[..]).expect("18 bytes");
    /// assert_eq!(v1.version(), Some(LineVersion::V1));
    /// bytes[1] = 2;
    /// let newer = LineRecord::read_from_bytes(&bytes[..]).expect("18 bytes");
    /// assert_eq!(newer.version(), None);
    /// ```
    #[must_use]
    pub fn version(&self) -> Option<LineVersion> {
        LineVersion::try_read_from_bytes(&[self.version]).ok()
    }

    /// Where the line starts in the stream.
    ///
    /// ```rust
    /// use my_project_domain::{ByteLen, BytePos, LineRecord, ReadLen, WordCount};
    ///
    /// let at = BytePos::ZERO.saturating_advance(ReadLen::of(b"first\n"));
    /// let record = LineRecord::new(at, ByteLen::ZERO, WordCount::ZERO);
    /// assert_eq!(record.start().get(), 6);
    /// ```
    #[must_use]
    pub const fn start(&self) -> BytePos {
        BytePos::from_raw(self.start.get())
    }

    /// Its length in bytes, newline excluded.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// for class in Wire::of(b"abc").classes() {
    ///     assert_eq!(line.push(class), Pushed::Taken);
    /// }
    /// assert_eq!(line.complete().record().length().get(), 3);
    /// ```
    #[must_use]
    pub const fn length(&self) -> ByteLen {
        ByteLen::from_raw(self.len.get())
    }

    /// How many words it holds.
    ///
    /// ```rust
    /// use my_project_domain::{BytePos, Line, Pushed, Wire};
    ///
    /// let mut line = Line::starting_at(BytePos::ZERO);
    /// for class in Wire::of(b"a b\tc").classes() {
    ///     assert_eq!(line.push(class), Pushed::Taken);
    /// }
    /// assert_eq!(line.complete().record().words().get(), 3);
    /// ```
    #[must_use]
    pub const fn words(&self) -> WordCount {
        WordCount::from_raw(self.words.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_survives_its_bytes_and_says_what_it_is() {
        let record = LineRecord::new(
            BytePos::from_raw(70_000),
            ByteLen::from_raw(5),
            WordCount::from_raw(2),
        );
        let back = LineRecord::read_from_bytes(record.as_bytes()).expect("18 bytes");
        assert_eq!(back, record);
        assert_eq!(
            (back.kind(), back.version()),
            (Some(RecordKind::Line), Some(LineVersion::V1))
        );
        assert_eq!(
            (back.start().get(), back.length().get(), back.words().get()),
            (70_000, 5, 2)
        );
        // Little-endian on every host: the start's low byte comes first.
        assert_eq!(&record.as_bytes()[2..5], &[0x70, 0x11, 0x01]);
    }

    #[test]
    fn bytes_that_name_no_kind_or_version_are_refused_by_the_accessors() {
        let mut bytes = [0_u8; 18];
        bytes[0] = 9;
        bytes[1] = 9;
        let record = LineRecord::read_from_bytes(&bytes[..]).expect("any 18 bytes are a record");
        assert_eq!((record.kind(), record.version()), (None, None));
    }
}
