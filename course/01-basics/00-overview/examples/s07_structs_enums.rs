// Overview section 7: Structs, enums and match (the lesson's items, plus a main that uses them)

struct Rect { w: u32, h: u32 }

impl Rect {
    fn area(&self) -> u32 { self.w * self.h }
    fn square(size: u32) -> Self { Self { w: size, h: size } }
}

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Dot,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Dot => 0.0,
    }
}

fn main() {
    let r = Rect { w: 3, h: 4 };
    println!("{} {}", r.area(), Rect::square(5).area());   // 12 25
    let shapes = [Shape::Circle(1.0), Shape::Rect { w: 2.0, h: 3.5 }, Shape::Dot];
    for s in &shapes {
        println!("{:.4}", area(s));
    }
    // 3.1416
    // 7.0000
    // 0.0000
}

// expect-stdout:
// 12 25
// 3.1416
// 7.0000
// 0.0000
