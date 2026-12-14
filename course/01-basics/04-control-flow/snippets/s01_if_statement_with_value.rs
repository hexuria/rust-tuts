// expect-error: E0308
// Lesson section 1: pitfall. An `if` used as a statement must be ()-typed:
// rustc: expected `()`, found integer

fn main() {
    let c = true;
    if c { 5 }
    println!("done");
}
