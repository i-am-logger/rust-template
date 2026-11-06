fn inner(s: &str) -> Result<u8, u8> { let y = s.parse::<u8>().unwrap(); Ok(y) }
pub fn plant() -> Result<u8, u8> { inner("1") }
