use std::io::Read as _;
pub fn plant(f: &mut std::fs::File) -> std::io::Result<Vec<u8>> { let mut v = Vec::new(); f.read_to_end(&mut v)?; Ok(v) }
