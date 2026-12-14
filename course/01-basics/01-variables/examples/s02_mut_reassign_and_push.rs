// Lesson section 2: `mut`: opting in to change

fn main() {
    let mut count = 0;
    count += 1;               // reassignment via compound assignment
    count = count * 10;      // plain reassignment, same type (i32)

    let mut names = Vec::new();
    names.push("Ferris");     // &mut borrow through the binding
    println!("{count} {names:?}");   // 10 ["Ferris"]
}

// expect-stdout:
// 10 ["Ferris"]
