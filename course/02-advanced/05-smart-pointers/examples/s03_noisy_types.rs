// Lesson section 3: Drop: exactly when destructors run
// The types that make drop order visible. The other section 3 examples repeat these definitions.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    first: Noisy,
    second: Noisy,
}

impl Drop for Pair {
    fn drop(&mut self) {
        println!("drop Pair (fields still alive: {} {})", self.first.0, self.second.0);
    }
}

fn make(name: &'static str) -> Noisy {
    Noisy(name)
}

fn main() {}
