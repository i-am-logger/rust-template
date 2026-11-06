pub enum E { A, B, C }
pub const fn plant(e: &E) -> u8 { match e { E::A => 1, _ => 0 } }
