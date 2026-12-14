// Lesson section 5: Casting: `as` vs From / TryFrom

fn main() {
    let a: u8 = 200;
    let wide = i64::from(7i32);  // explicit target type
    let w: u16 = a.into();       // target from the annotation
    let u = usize::from(5u16);  // ok: usize is at least 16 bits
    // usize::from(5u32)           // E0277: the trait bound `usize: From<u32>` is not satisfied
                                   // (usize might be 16 bits on some targets)
    println!("{wide} {w} {u}");    // 7 200 5
}

// expect-stdout:
// 7 200 5
