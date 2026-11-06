pub trait T { fn f(&self); }
pub struct Plant;
impl Plant { pub const fn f(&self) {} }
impl T for Plant { fn f(&self) {} }
