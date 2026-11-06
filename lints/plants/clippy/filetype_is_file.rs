pub fn plant(m: &std::fs::Metadata) -> bool { m.file_type().is_file() }
