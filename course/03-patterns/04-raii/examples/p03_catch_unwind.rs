// Primer: Before the exercises
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // silence the default "panicked at" message
    let mut map: HashMap<&str, i32> = HashMap::new();
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = Noisy("guard");
        map.insert("half", 1);
        panic!("boom");
    })); // drop guard
    println!("{}", r.is_err()); // true
    println!("{map:?}"); // {"half": 1}
}

// expect-stdout:
// drop guard
// true
// {"half": 1}
