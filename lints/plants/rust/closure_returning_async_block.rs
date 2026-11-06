pub fn plant() -> impl Fn() -> core::pin::Pin<Box<dyn core::future::Future<Output = ()>>> { || Box::pin(async {}) }
pub fn plant2() { let _c = || async {}; }
