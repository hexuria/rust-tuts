// Lesson section 3: Associated types versus generic parameters

trait Shape {
    const SIDES: u32;
    const NAME: &'static str = "polygon";
}

struct Tri;
struct Square;

impl Shape for Tri {
    const SIDES: u32 = 3;
    const NAME: &'static str = "triangle";
}

impl Shape for Square {
    const SIDES: u32 = 4;
}

fn sides<S: Shape>() -> String {
    format!("{} has {} sides", S::NAME, S::SIDES)
}

fn main() {
    println!("{}", sides::<Tri>()); // triangle has 3 sides
    println!("{}", sides::<Square>()); // polygon has 4 sides
}

// expect-stdout:
// triangle has 3 sides
// polygon has 4 sides
