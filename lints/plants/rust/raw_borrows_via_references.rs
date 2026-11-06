pub fn plant(x: *const (i32, i32)) -> *const i32 { unsafe { &(*x).0 as *const i32 } }
