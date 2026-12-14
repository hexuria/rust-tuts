// Lesson section 8: Naming conventions and the underscore (quiz)

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn main() {
    let _a = Noisy("a");
    let _ = Noisy("b");
    let _c = Noisy("c");
    println!("body");
}

// expect-stdout:
// drop b
// body
// drop c
// drop a
