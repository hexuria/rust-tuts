// expect-error: E0040
// Lesson section 4: rustc: explicit use of destructor method

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}

fn main() {
    let x = Noisy("x");
    x.drop();
}
