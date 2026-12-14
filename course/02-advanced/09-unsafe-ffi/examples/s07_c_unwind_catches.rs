// Lesson section 7: Panics must not cross extern "C" (with "C-unwind" the panic can be caught)

extern "C-unwind" fn boom() {
    panic!("boom");
}

fn main() {
    let r = std::panic::catch_unwind(|| boom());
    println!("caught: {}", r.is_err());
}

// expect-stdout:
// caught: true
