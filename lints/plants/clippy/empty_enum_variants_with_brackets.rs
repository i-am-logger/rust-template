enum Plant { Some(u8), Empty() }
pub const fn plant() -> u8 { match Plant::Empty() { Plant::Some(x) => x, Plant::Empty() => 0 } }
