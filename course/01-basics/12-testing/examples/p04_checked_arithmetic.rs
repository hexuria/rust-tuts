// Primer: Before the exercises
// expect-stdout:
// Ok(5400)
// Err("too big")
// Err("too big")

fn hours_plus(total: u64, digits: &str) -> Result<u64, &'static str> {
    // Parsing fails on overflow too: "99999999999999999999" does not fit a u64.
    let n: u64 = digits.parse().map_err(|_| "too big")?;
    n.checked_mul(3600) // Option<u64>: None on overflow
        .and_then(|secs| total.checked_add(secs)) // still None if either step overflowed
        .ok_or("too big") // Option -> Result
}

fn main() {
    println!("{:?}", hours_plus(1800, "1")); // Ok(5400)
    println!("{:?}", hours_plus(0, "99999999999999999999")); // Err("too big")
    println!("{:?}", hours_plus(u64::MAX, "1")); // Err("too big")
}
