// Lesson section 8: Errors as trait objects, and enum dispatch

// Enum dispatch: a closed set of variants, matched statically.
trait Shape { fn area(&self) -> f64; }

struct Circle { r: f64 }
struct Square { side: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }
impl Shape for Square { fn area(&self) -> f64 { self.side * self.side } }

enum AnyShape {
    Circle(Circle),
    Square(Square),
}

impl Shape for AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(c) => c.area(),
            AnyShape::Square(s) => s.area(),
        }
    }
}

fn main() {
    // stored inline, no Box, no vtable
    let shapes = vec![
        AnyShape::Circle(Circle { r: 1.0 }),
        AnyShape::Square(Square { side: 2.0 }),
    ];
    let total: f64 = shapes.iter().map(Shape::area).sum();
    assert_eq!(total, 7.0);
    println!("{} {}", std::mem::size_of::<AnyShape>(), std::mem::size_of::<Box<dyn Shape>>());
    assert_eq!(std::mem::size_of::<AnyShape>(), 16);
}

// expect-stdout:
// 16 16
