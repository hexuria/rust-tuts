// Lesson section 2 quiz: a derive under cfg_attr(test, ...) is missing in a normal build
// expect-error: E0277

#[cfg_attr(test, derive(Debug))]
struct Point { x: i32 }

fn main() {
    println!("{:?}", Point { x: 1 });
}
