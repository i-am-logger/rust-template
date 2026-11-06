pub trait Base {}
pub trait Sub: Base {}
pub struct W;
impl<'a> core::ops::Deref for dyn Sub + 'a { type Target = dyn Base + 'a; fn deref(&self) -> &Self::Target { loop {} } }
