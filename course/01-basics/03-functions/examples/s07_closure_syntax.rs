// Lesson section 7: Closures

fn main() {
    let add = |a: i32, b: i32| -> i32 { a + b };  // fully annotated
    let inc = |x| x + 1;                          // inferred from use
    println!("{} {}", add(2, 3), inc(41));            // 5 42
}

// expect-stdout:
// 5 42
