// Lesson section 6: destructuring and nested patterns

struct Point { x: i32, y: i32 }
enum Shape { Circle { center: Point, radius: f64 }, Line(Point, Point) }

fn main() {
    let Point { x, y: py } = Point { x: 1, y: 2 };   // rename a field with `field: name`
    let (a, (_, c)) = (1, (2, 3));                 // nested tuples, _ ignores
    println!("{x} {py} {a} {c}");                  // 1 2 1 3

    let shape = Shape::Line(Point { x: 0, y: 0 }, Point { x: 3, y: 4 });
    match &shape {
        Shape::Circle { center: Point { x: 0, y: 0 }, radius } => println!("origin circle r={radius}"),
        Shape::Circle { radius, .. } => println!("circle r={radius}"), // .. ignores remaining fields
        Shape::Line(Point { x: x1, y: y1 }, Point { x: x2, y: y2 }) => {
            let len = (((x2 - x1).pow(2) + (y2 - y1).pow(2)) as f64).sqrt();
            println!("line len={len}");                // line len=5
        }
    }

    // Slice patterns
    let v = vec![1, 2, 3];
    match v.as_slice() {
        [] => println!("empty"),
        [one] => println!("one {one}"),
        [head, rest @ ..] => println!("head {head} rest {rest:?}"), // head 1 rest [2, 3]
    }
    let _ = Shape::Circle { center: Point { x: 0, y: 0 }, radius: 1.0 };
}

// expect-stdout:
// 1 2 1 3
// line len=5
// head 1 rest [2, 3]
