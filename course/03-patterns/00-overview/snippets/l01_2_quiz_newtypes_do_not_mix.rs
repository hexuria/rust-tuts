// Overview lesson 1: Newtype (quiz)
// expect-error: E0308

struct Meters(f64);
struct Feet(f64);
fn total(a: Meters, b: Meters) -> f64 { a.0 + b.0 }

fn main() {
    println!("{}", total(Meters(1.0), Feet(2.0)));
}
