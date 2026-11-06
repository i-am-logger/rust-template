pub fn plant(x: Option<u8>) -> Option<u8> { x.and_then(|y| y.checked_add(1)) }
