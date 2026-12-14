// Lesson section 3: Drop: exactly when destructors run
// expect-error: E0040

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let mut n = Noisy("n");
    n.drop();
}
