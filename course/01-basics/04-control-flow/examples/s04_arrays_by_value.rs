// Lesson section 4: Arrays iterate by value (edition 2021 and later)

fn main() {
    let arr = [1, 2, 3];
    for x in arr { let y: i32 = x; print!("{y} "); }           // by value (array is Copy, so arr survives)
    for x in arr.iter() { let y: &i32 = x; print!("{y} "); }   // by reference
    for &x in &arr { let y: i32 = x; print!("{y} "); }         // pattern &x copies the i32 out of the &i32
    // In edition 2021+, the method form also yields values:
    for x in arr.into_iter() { let y: i32 = x; print!("{y} "); }
    println!();
}

// expect-stdout:
// 1 2 3 1 2 3 1 2 3 1 2 3
