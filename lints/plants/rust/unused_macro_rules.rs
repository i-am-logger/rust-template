macro_rules! m { (a) => { 1 }; (b) => { 2 }; }
pub fn plant() -> u8 { m!(a) }
