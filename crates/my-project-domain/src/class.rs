//! The byte classes, as a table.
//!
//! [`ByteClass::of`] loads one entry per byte. The table is built at compile time, and
//! the test checks every one of the 256 inputs against a definition written
//! independently of it.

/// What a byte means to a line counter:
///
/// POSIX's white-space class, which in
/// the POSIX locale holds "exactly `<space>`, `<form-feed>`, `<newline>`,
/// `<carriage-return>`, `<tab>`, and `<vertical-tab>`"
/// [[source: posix-2024-locale §7.3.1 `LC_CTYPE`]], `space`. `<newline>` has a
/// class of its own because it also ends a line
/// [[source: posix-2024-definitions §3.185 Line]].
///
/// ```rust
/// use my_project_domain::{ByteClass, Wire};
///
/// // Vertical tab (0x0b) and form feed (0x0c) separate words too.
/// let classes = Wire::of(b"a\x0b\x0c\n").classes();
/// assert!(classes.eq([
///     ByteClass::Other,
///     ByteClass::Space,
///     ByteClass::Space,
///     ByteClass::Newline,
/// ]));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ByteClass {
    /// `\n`: ends a line.
    Newline,
    /// ASCII whitespace other than `\n`: separates words.
    Space,
    /// Anything else: part of a word.
    Other,
}

/// Each byte's class. One load per byte: 5.5% fewer instructions than a `match` over
/// the same bytes (`MEASUREMENTS.md`).
static CLASS: [ByteClass; 256] = {
    let mut table = [ByteClass::Other; 256];
    table[0x0a] = ByteClass::Newline;
    table[0x09] = ByteClass::Space;
    table[0x0b] = ByteClass::Space;
    table[0x0c] = ByteClass::Space;
    table[0x0d] = ByteClass::Space;
    table[0x20] = ByteClass::Space;
    table
};

impl ByteClass {
    /// The class of one byte. A `u8` always indexes 256 entries, so the compiler drops
    /// the check, and `Other` is never what this returns for a byte the table holds.
    #[must_use]
    #[inline]
    pub(crate) fn of(byte: u8) -> Self {
        CLASS.get(usize::from(byte)).copied().unwrap_or(Self::Other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The classes as `core` defines whitespace, written independently of
    /// [`ByteClass::of`]: comparing it with itself would pass whatever it
    /// said. `core`'s `is_ascii_whitespace` leaves out vertical tab (0x0b),
    /// which [`ByteClass::of`] counts as space, so it is added here by name.
    fn independent(byte: u8) -> ByteClass {
        if byte == b'\n' {
            ByteClass::Newline
        } else if byte.is_ascii_whitespace() || byte == 0x0b {
            ByteClass::Space
        } else {
            ByteClass::Other
        }
    }

    /// Exhaustive: the domain is finite, so every input is checked, and the
    /// count is asserted so a loop that silently ran short cannot pass.
    #[test]
    fn a_class_agrees_with_an_independent_definition_for_every_byte() {
        let mut checked = 0_u32;
        for byte in u8::MIN..=u8::MAX {
            assert_eq!(ByteClass::of(byte), independent(byte), "byte {byte:#04x}");
            checked += 1;
        }
        assert_eq!(checked, 256, "the sweep did not cover every byte");
    }
}
