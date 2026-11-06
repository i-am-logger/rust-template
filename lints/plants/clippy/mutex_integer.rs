pub fn plant() -> u32 { let m = std::sync::Mutex::new(0_u32); m.into_inner().unwrap_or_default() }
