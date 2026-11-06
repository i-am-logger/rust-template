pub fn plant() -> bool { let m = std::sync::Mutex::new(true); m.into_inner().unwrap_or_default() }
