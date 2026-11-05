//! Bytes off the wire, borrowed: the domain never owns or copies input.

use crate::{ByteClass, ReadLen};

/// One read's bytes, borrowed from the host's buffer (pillar 4: zero-copy):
/// what POSIX `read()` leaves "into the buffer pointed to by buf"
/// [[source: posix-2024-read §DESCRIPTION]].
///
/// The core sees only [`ByteClass`]es, never the raw `u8`s: the one place a
/// byte becomes a meaning is here.
///
/// ```rust
/// use my_project_domain::{ReadLen, Wire};
///
/// let buf = *b"two words";
/// let wire = Wire::of(&buf[..3]);
/// assert_eq!(wire.len(), ReadLen::of(b"two"));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Wire<'input>(&'input [u8]);

impl<'input> Wire<'input> {
    /// The entry seam: a host's bytes.
    ///
    /// ```rust
    /// use my_project_domain::{ByteClass, Wire};
    ///
    /// assert!(Wire::of(b"\n").classes().eq([ByteClass::Newline]));
    /// ```
    #[must_use]
    pub const fn of(bytes: &'input [u8]) -> Self {
        Self(bytes)
    }

    /// How many bytes this read holds.
    ///
    /// ```rust
    /// use my_project_domain::{ReadLen, Wire};
    ///
    /// assert_eq!(Wire::of(b"abc").len(), ReadLen::of(&[0; 3]));
    /// ```
    #[must_use]
    pub const fn len(&self) -> ReadLen {
        ReadLen::of(self.0)
    }

    /// Whether the read is empty.
    ///
    /// ```rust
    /// use my_project_domain::Wire;
    ///
    /// assert!(Wire::of(b"").is_empty());
    /// assert!(!Wire::of(b" ").is_empty());
    /// ```
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The bytes' classes, in order. No allocation, no copy.
    ///
    /// ```rust
    /// use my_project_domain::{ByteClass, Wire};
    ///
    /// let classes = Wire::of(b"a \n").classes();
    /// assert!(classes.eq([ByteClass::Other, ByteClass::Space, ByteClass::Newline]));
    /// ```
    pub fn classes(&self) -> impl Iterator<Item = ByteClass> + 'input {
        self.0.iter().map(|&byte| ByteClass::of(byte))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_yields_one_class_per_byte_in_order() {
        let wire = Wire::of(b"a \n");
        assert!(
            wire.classes()
                .eq([ByteClass::Other, ByteClass::Space, ByteClass::Newline])
        );
        assert_eq!(wire.len(), ReadLen::of(b"abc"));
    }
}
