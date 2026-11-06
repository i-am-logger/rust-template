pub fn plant<'a, 'b>(x: &'a u8) -> &'a u8 where 'a: 'b, 'b: 'a { x }
