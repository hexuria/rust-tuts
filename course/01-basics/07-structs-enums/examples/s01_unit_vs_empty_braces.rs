// Lesson section 1 pitfall: `struct Marker;` can be built as `Marker` or `Marker {}`

#[derive(Debug)]
struct Marker;
#[derive(Debug)]
struct Empty {}

fn main() {
    let a = Marker;
    let b = Marker {};
    let c = Empty {};
    println!("{a:?} {b:?} {c:?}");
}

// expect-stdout:
// Marker Marker Empty
