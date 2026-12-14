// Lesson section 3: Drop: exactly when destructors run

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let y = Noisy("y");
    let _ = y;
    println!("end");
}

// expect-stdout:
// end
// drop y
