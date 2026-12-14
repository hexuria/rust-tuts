// Lesson section 2: cfg_attr adds attributes only when a predicate holds

// Debug only in debug builds; every use must be gated the same way.
#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

// One predicate, several attributes; and the opposite predicate for the lint.
#[cfg_attr(feature = "color", derive(Default, PartialEq))]
#[cfg_attr(not(feature = "color"), allow(dead_code))]
struct Theme { accent: u32 }

// Attributes on functions work the same way.
#[cfg_attr(not(debug_assertions), inline)]
fn dist2(p: Point) -> i32 { p.x * p.x + p.y * p.y }

fn main() {
    let p = Point { x: 3, y: 4 };
    println!("{}", dist2(p));

    #[cfg(debug_assertions)]
    println!("{p:?}");                          // Debug exists here

    #[cfg(feature = "color")]
    println!("{}", Theme::default() == Theme { accent: 0 });
}

// expect-stdout:
// 25
// Point { x: 3, y: 4 }
// true
