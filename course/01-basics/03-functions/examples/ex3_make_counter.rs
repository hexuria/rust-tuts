// Exercise 3: a stateful counter closure (reference solution as a runnable demo)

fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || {
        n += 1;     // mutates the closure's own copy of n
        n
    }
}

fn main() {
    let mut next = make_counter();       // mut: calling FnMut needs &mut
    println!("{} {} {}", next(), next(), next());   // 1 2 3
    let mut other = make_counter();
    println!("{}", other());              // 1
    // Without `move`, n would be borrowed from a stack frame that has
    // already returned, and the compiler rejects it (E0373).
}

// expect-stdout:
// 1 2 3
// 1
