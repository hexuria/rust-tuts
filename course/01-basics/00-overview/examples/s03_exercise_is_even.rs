// Overview section 3: Functions and expressions (exercise solution, plus a main that calls it)

fn is_even(n: u32) -> bool {
    n % 2 == 0
}

fn main() {
    println!("{} {} {}", is_even(0), is_even(4), is_even(7));   // true true false
}

// expect-stdout:
// true true false
