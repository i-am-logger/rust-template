fn inner(s: std::rc::Rc<String>) -> usize { s.len() }
pub fn plant() -> usize { inner(std::rc::Rc::new(String::new())) }
