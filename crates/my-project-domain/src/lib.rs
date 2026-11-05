//! The domain as a type system (role: `domain`).
//!
//! Every rule here is enforced by the compiler or by a gate, not by a comment:
//! the wrong program does not build, or `devenv test` fails.
//!
//! * **Opaque quantities.** A [`BytePos`] is not a [`ByteLen`] is not a
//!   [`WordCount`]; none exposes its integer except through one named seam
//!   (`get()`), and there is no arithmetic between them that is not declared.
//! * **Constructor narrowing.** An [`Elapsed`] can only come from
//!   [`Millis::since`], and a [`ByteLen`] only from counting real bytes, so a
//!   value of either type is a proof of how it was made.
//! * **Typestate.** A [`Line`] is `Building` until it is completed; `push`
//!   does not exist on a complete line, and `record` does not exist on one
//!   still being built.
//! * **Two-state enums, never `bool`.** [`Pushed`] says what happened.
//! * **The vocabulary is closed.** Input is an [`Event`], output an
//!   [`Effect`]; both are enums whose payloads are already-narrowed types.
//! * **Records at the boundary.** [`LineRecord`] is what a host stores or
//!   sends: `repr(C)`, every multi-byte field little-endian, its kind and
//!   version first and read back through checked accessors, its size pinned.
//!   `zerocopy` derives let a host write it to a pipe, a file or shared
//!   memory as bytes and read it back, with no `unsafe` here or there.
//!
//! ```rust
//! use my_project_domain::{BytePos, Line, Pushed, Wire};
//!
//! // A line takes a read's byte classes, then completes into the record a
//! // host stores or sends.
//! let mut line = Line::starting_at(BytePos::ZERO);
//! for class in Wire::of(b"one two").classes() {
//!     assert_eq!(line.push(class), Pushed::Taken);
//! }
//! let record = line.complete().record();
//! assert_eq!((record.length().get(), record.words().get()), (7, 2));
//! ```
//!
//! `no_std`, `forbid(unsafe_code)`, and no dependency but `zerocopy`
//! (`layers.toml`).

#![deny(clippy::float_arithmetic)]
#![expect(
    non_ascii_idents,
    reason = "zerocopy's derive expands to a name that isn't ASCII, and rustc takes this lint only at a crate's root; so a real non-ASCII name in this crate goes uncaught"
)]
#![no_std]

mod class;
mod event;
mod line;
mod quantity;
mod wire;

pub use class::ByteClass;
pub use event::{Effect, Event, LineRecord, LineVersion, RecordKind};
pub use line::{Building, Complete, Line, Pushed};
pub use quantity::{ByteLen, BytePos, Elapsed, Millis, ReadLen, Tally, WordCount};
pub use wire::Wire;
