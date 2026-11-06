pub fn plant(x: &Option<u8>) -> u8 { match *x { Some(ref y) => *y, None => 0 } }
