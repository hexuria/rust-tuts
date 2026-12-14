// Lesson section 3: Drop: exactly when destructors run

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    {
        let d = Noisy("dropped early");
        let f = Noisy("forgotten");
        drop(d);
        std::mem::forget(f);
        println!("end of block");
    }
}

// expect-stdout:
// drop dropped early
// end of block
