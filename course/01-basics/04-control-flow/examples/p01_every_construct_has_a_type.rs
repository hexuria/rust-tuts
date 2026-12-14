// Primer: Mental model
fn main() {
    let n = 7;
    let kind = match n % 2 {
        0 => "even",
        _ => "odd",
    };                                     // &str: the type of every arm
    let mut i = 1;
    let first_square_over_20 = loop {
        if i * i > 20 {
            break i * i;                   // the loop's value comes from break
        }
        i += 1;
    };
    let unit: () = for _ in 0..3 {};       // for and while are always ()
    println!("{kind} {first_square_over_20} {unit:?}");   // odd 25 ()
}

// expect-stdout:
// odd 25 ()
