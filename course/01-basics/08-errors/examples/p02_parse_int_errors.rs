// Primer: Before the exercises

fn main() {
    println!("{:?}", "-7".parse::<i32>());          // Ok(-7)
    println!("{:?}", " 5".parse::<i32>().is_err()); // true: parse does not trim
    let e = "x1".parse::<i32>().unwrap_err();
    println!("{e}");                                // invalid digit found in string
    println!("{e:?}");                              // ParseIntError { kind: InvalidDigit }
    println!("{}", "".parse::<i32>().unwrap_err()); // cannot parse integer from empty string
    println!("{}", "99999999999".parse::<i32>().unwrap_err()); // number too large to fit in target type
    println!("{:?}", u8::from_str_radix("fF", 16)); // Ok(255)
}

// expect-stdout:
// Ok(-7)
// true
// invalid digit found in string
// ParseIntError { kind: InvalidDigit }
// cannot parse integer from empty string
// number too large to fit in target type
// Ok(255)
