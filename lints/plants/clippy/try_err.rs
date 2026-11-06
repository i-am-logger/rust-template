pub fn plant(x: u8) -> Result<u8, u8> { if x > 1 { Err(x)?; } Ok(x) }
