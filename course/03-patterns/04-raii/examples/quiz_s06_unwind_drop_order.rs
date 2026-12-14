// Lesson section 6: Panics and unwinding

use std::panic;

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let _outer = N("outer");
    let r = panic::catch_unwind(|| {
        let _a = N("a");
        let _b = N("b");
        panic!("stop");
    });
    println!("after: {}", r.is_err());
}

// expect-stdout:
// drop b
// drop a
// after: true
// drop outer
