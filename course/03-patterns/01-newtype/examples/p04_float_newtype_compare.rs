// Primer: Before the exercises

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);

fn main() {
    let f = 20.1_f64 * 9.0 / 5.0 + 32.0;
    let back = (f - 32.0) * 5.0 / 9.0;
    println!("{f} {back}"); // 68.18 20.100000000000005
    println!("{}", back == 20.1); // false: a round trip is not exact
    println!("{}", (back - 20.1).abs() < 1e-9); // true: compare with a tolerance

    // Derived PartialOrd compares the field, so newtypes compare like their contents.
    println!("{}", Celsius(-0.1) <= Celsius(0.0)); // true
    println!("{:?}", Celsius(f64::NAN).partial_cmp(&Celsius(0.0))); // None
}

// expect-stdout:
// 68.18 20.100000000000005
// false
// true
// true
// None
