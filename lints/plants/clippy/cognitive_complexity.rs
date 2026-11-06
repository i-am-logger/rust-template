pub fn plant(x: u8) -> u8 {
    let mut n = 0_u8;
    if x > 1 { if n > 1 { n ^= 1; } else if n < 1 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 2 { if n > 2 { n ^= 1; } else if n < 2 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 3 { if n > 3 { n ^= 1; } else if n < 3 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 4 { if n > 4 { n ^= 1; } else if n < 4 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 5 { if n > 5 { n ^= 1; } else if n < 5 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 6 { if n > 6 { n ^= 1; } else if n < 6 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 7 { if n > 7 { n ^= 1; } else if n < 7 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 8 { if n > 8 { n ^= 1; } else if n < 8 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 9 { if n > 9 { n ^= 1; } else if n < 9 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 10 { if n > 10 { n ^= 1; } else if n < 10 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 11 { if n > 11 { n ^= 1; } else if n < 11 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    if x > 12 { if n > 12 { n ^= 1; } else if n < 12 { n ^= 2; } else { n ^= 3; } } else { match n { 1 => n ^= 4, 2 => n ^= 5, _ => {} } }
    n
}
