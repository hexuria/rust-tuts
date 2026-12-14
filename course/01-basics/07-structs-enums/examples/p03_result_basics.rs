// Primer: Before the exercises

fn halve(n: u32) -> Result<u32, u32> {
    if n % 2 == 0 { Ok(n / 2) } else { Err(n) } // Err hands the input back
}

fn main() {
    println!("{:?}", halve(10));       // Ok(5)
    println!("{:?}", halve(7));        // Err(7)
    println!("{}", halve(7).is_err()); // true
    let n = halve(10).unwrap();        // Ok: take the value out (Err would panic)
    match halve(n) {
        Ok(half) => println!("half is {half}"),
        Err(odd) => println!("{odd} is odd"), // 5 is odd
    }
}

// expect-stdout:
// Ok(5)
// Err(7)
// true
// 5 is odd
