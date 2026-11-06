pub fn plant(b: Box<u8>) -> &'static mut u8 { Box::leak(b) }
