//! The seal on a line's typestate: a public trait in a private module.

/// A line's typestate: "an abstraction of the operations currently
/// available on an object, which may change as the program executes"
/// [[source: aldrich-2009-typestate §1]]. Sealed, so no other crate
/// can add a state.
///
/// [[concept: line-state]].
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
