pub fn plant(p: *const u8, q: *const u8) -> u8 { unsafe { *p ^ *q } }
