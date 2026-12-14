// Lesson section 3 quiz: a newtype is not its inner type
// expect-error: E0308

struct Meters(f64);

fn main() {
    let x: f64 = Meters(1.0);
    println!("{x}");
}
