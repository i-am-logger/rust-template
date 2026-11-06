fn inner(m: std::rc::Rc<std::sync::Mutex<u8>>) -> usize { std::rc::Rc::strong_count(&m) }
pub fn plant() -> usize { inner(std::rc::Rc::new(std::sync::Mutex::new(1))) }
