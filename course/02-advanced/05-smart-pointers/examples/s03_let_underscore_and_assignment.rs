// Lesson section 3: Drop: exactly when destructors run

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    {
        let _ = Noisy("underscore");
        let _x = Noisy("named");
        println!("end of block");
    }

    {
        let mut x = Noisy("old");
        x = Noisy("new");
        println!("after assignment");
        let _ = &x;
    }
}

// expect-stdout:
// drop underscore
// end of block
// drop named
// drop old
// after assignment
// drop new
