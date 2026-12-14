// expect-error
// Lesson section 7: Async in traits and closures

fn main() {
    let mut log: Vec<u32> = Vec::new();
    let mut f = || async { log.push(1) };
    let _ = f();
}
