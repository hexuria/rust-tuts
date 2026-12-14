// Lesson section 4: Scope, blocks and deferred initialisation (quiz)
// expect-error: E0381

fn main() {
    let x: i32;
    let c = std::env::args().count() > 5;
    if c { x = 1; }
    println!("{x}");
}
