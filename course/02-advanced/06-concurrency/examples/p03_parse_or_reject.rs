// Primer: Before the exercises
fn square(s: &str) -> Option<u64> {
    // parse fails on "", "x" and "-4"; checked_mul fails on overflow
    s.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(n))
}

fn main() {
    println!("{:?}", " 2".parse::<u64>().is_ok()); // false: no spaces allowed
    println!("{:?}", square(" 2")); // Some(4)
    println!("{:?}", square("-4")); // None
    println!("{:?}", square("")); // None
    println!("{:?}", square("4294967296")); // None: 2^32 squared does not fit in u64
}

// expect-stdout:
// false
// Some(4)
// None
// None
// None
