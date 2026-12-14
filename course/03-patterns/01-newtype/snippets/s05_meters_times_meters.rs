// Lesson section 5: Boilerplate and delegation
// expect-error: E0369

#[derive(Debug, Clone, Copy)]
struct Meters(f64);

fn main() {
    let side = Meters(2.0);
    let _bad = side * side;
}
