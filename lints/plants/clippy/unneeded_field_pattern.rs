pub struct Plant { pub a: u8, pub b: u8 }
pub const fn plant(p: &Plant) -> u8 { let Plant { a, b: _ } = *p; a }
