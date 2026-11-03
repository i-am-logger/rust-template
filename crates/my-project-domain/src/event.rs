//! The core's whole vocabulary: events in, effects out.

use zerocopy::byteorder::little_endian;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, TryFromBytes};

use crate::{ByteLen, BytePos, Millis, Wire, WordCount};

/// Everything that can happen to the core. The host turns the outside world --
/// a read, the clock, the end of input -- into one of these (pillar 2).
#[derive(Clone, Copy, Debug)]
pub enum Event<'a> {
    /// A read's bytes, borrowed.
    Bytes(Wire<'a>),
    /// The host's clock, read by the host.
    Tick(Millis),
    /// No more input will come.
    End,
}

/// Everything the core can owe the host. Queued, and polled by the host --
/// never a callback.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// A line ended.
    Line(LineRecord),
    /// No input arrived for the configured threshold, as of this time.
    Idle(Millis),
}

/// The byte that marks a [`LineRecord`], and the byte of its current layout:
/// one place each, which the enums below and [`LineRecord::new`] both use.
const LINE: u8 = 1;
const LINE_V1: u8 = 1;

/// What a stored record is: the first byte of every record this crate
/// defines. Read back through a checked accessor, since a byte off a disk or a
/// socket is not necessarily one of these.
#[derive(Clone, Copy, PartialEq, Eq, Debug, TryFromBytes, KnownLayout, Immutable)]
#[repr(u8)]
pub enum RecordKind {
    /// A [`LineRecord`].
    Line = LINE,
}

/// The layout of a [`LineRecord`]: its second byte. A new layout is a new
/// variant, so stored bytes of an older one are still told apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug, TryFromBytes, KnownLayout, Immutable)]
#[repr(u8)]
pub enum LineVersion {
    /// Kind, version, start, length and words, little-endian, 18 bytes.
    V1 = LINE_V1,
}

/// One line's summary as a host stores or sends it: a record whose bytes are
/// a contract (pillar 4). `repr(C)` with no padding, every multi-byte field
/// little-endian, its kind and version first, any 18 bytes a value -- so a
/// host writes it with `as_bytes()` and reads it back with
/// `read_from_bytes()`, no `unsafe` on either side, and checks
/// [`LineRecord::kind`] and [`LineRecord::version`] before trusting the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct LineRecord {
    kind: u8,
    version: u8,
    start: little_endian::U64,
    len: little_endian::U32,
    words: little_endian::U32,
}

// The layout is part of the contract with hosts that read it as bytes.
const _: () = assert!(core::mem::size_of::<LineRecord>() == 18);

impl LineRecord {
    /// A line of `len` bytes holding `words` words, starting at `start`, in
    /// the current layout.
    #[must_use]
    pub const fn new(start: BytePos, len: ByteLen, words: WordCount) -> Self {
        Self {
            kind: LINE,
            version: LINE_V1,
            start: little_endian::U64::new(start.0),
            len: little_endian::U32::new(len.0),
            words: little_endian::U32::new(words.0),
        }
    }

    /// What the stored bytes say this record is: `None` where its first byte
    /// names no kind.
    #[must_use]
    pub fn kind(&self) -> Option<RecordKind> {
        RecordKind::try_read_from_bytes(&[self.kind]).ok()
    }

    /// Which layout the stored bytes say this is: `None` where its second
    /// byte names none.
    #[must_use]
    pub fn version(&self) -> Option<LineVersion> {
        LineVersion::try_read_from_bytes(&[self.version]).ok()
    }

    /// Where the line starts in the stream.
    #[must_use]
    pub const fn start(&self) -> BytePos {
        BytePos(self.start.get())
    }

    /// Its length in bytes, newline excluded.
    #[must_use]
    pub const fn length(&self) -> ByteLen {
        ByteLen(self.len.get())
    }

    /// How many words it holds.
    #[must_use]
    pub const fn words(&self) -> WordCount {
        WordCount(self.words.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_survives_its_bytes_and_says_what_it_is() {
        let r = LineRecord::new(BytePos(70_000), ByteLen(5), WordCount(2));
        let back = LineRecord::read_from_bytes(r.as_bytes()).expect("18 bytes");
        assert_eq!(back, r);
        assert_eq!(
            (back.kind(), back.version()),
            (Some(RecordKind::Line), Some(LineVersion::V1))
        );
        assert_eq!(
            (back.start().get(), back.length().get(), back.words().get()),
            (70_000, 5, 2)
        );
        // Little-endian on every host: the start's low byte comes first.
        assert_eq!(&r.as_bytes()[2..5], &[0x70, 0x11, 0x01]);
    }

    #[test]
    fn bytes_that_name_no_kind_or_version_are_refused_by_the_accessors() {
        let mut bytes = [0_u8; 18];
        bytes[0] = 9;
        bytes[1] = 9;
        let r = LineRecord::read_from_bytes(&bytes[..]).expect("any 18 bytes are a record");
        assert_eq!((r.kind(), r.version()), (None, None));
    }
}
