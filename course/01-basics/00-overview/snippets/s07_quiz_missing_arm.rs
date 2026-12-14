// Overview section 7: Structs, enums and match (quiz: the area function without its `Shape::Dot` arm)
// expect-error: E0004

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Dot,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect { w, h } => w * h,
    }                  // error[E0004]: non-exhaustive patterns: `&Shape::Dot` not covered
}

fn main() {}
