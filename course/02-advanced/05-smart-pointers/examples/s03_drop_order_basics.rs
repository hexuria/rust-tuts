// Lesson section 3: Drop: exactly when destructors run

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

fn main() {
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        let _c = Noisy("c");
    }
    println!("-- struct fields");
    {
        let _p = Pair { first: Noisy("first"), second: Noisy("second") };
    }
    println!("-- tuple and array");
    {
        let _t = (Noisy("t0"), Noisy("t1"));
        let _arr = [Noisy("e0"), Noisy("e1")];
    }
    println!("-- temporaries");
    {
        let len = make("temp").0.len();
        println!("after let, len = {len}");
    }
}

// expect-stdout:
// drop c
// drop b
// drop a
// -- struct fields
// drop Pair (fields still alive: first second)
// drop first
// drop second
// -- tuple and array
// drop e0
// drop e1
// drop t0
// drop t1
// -- temporaries
// drop temp
// after let, len = 4
