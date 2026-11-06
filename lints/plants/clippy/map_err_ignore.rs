pub fn plant(r: Result<u8, u16>) -> Result<u8, u8> { r.map_err(|_| 0) }
