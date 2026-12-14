// Lesson section 09: Backtraces and the panic policy (quiz)

use std::panic;

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep stderr quiet
    let n = 3;
    let payload = panic::catch_unwind(|| panic!("bad item {n}")).unwrap_err();
    println!("{:?}", payload.downcast_ref::<&str>());
}

// expect-stdout:
// None
