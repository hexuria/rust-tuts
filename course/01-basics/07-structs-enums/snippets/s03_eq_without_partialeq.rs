// Lesson section 3: `==` on a type without PartialEq
// expect-error: E0369

struct Point { x: i32 }

fn main() {
    let a = Point { x: 1 };
    let b = Point { x: 1 };
    println!("{}", a == b);
}
