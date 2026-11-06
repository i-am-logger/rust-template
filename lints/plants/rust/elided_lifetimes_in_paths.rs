pub struct Holder<'a>(pub &'a u8);
pub fn plant(h: Holder) -> u8 { *h.0 }
