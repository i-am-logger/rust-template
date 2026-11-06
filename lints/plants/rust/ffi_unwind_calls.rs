extern "C-unwind" fn callee() {}
pub fn plant() { let p: extern "C-unwind" fn() = callee; p(); }
