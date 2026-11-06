pub fn plant(m: &std::collections::HashSet<u8>) -> u8 { let mut n = 0; for x in m { n ^= *x; } n }
