// Lesson section 3: Drop: exactly when destructors run

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let v = Noisy("v1");
    let v = Noisy("v2");
    let _ = Noisy("tmp");
    println!("end");
}

// expect-stdout:
// drop tmp
// end
// drop v2
// drop v1
