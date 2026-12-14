// Lesson section 5: Casting: `as` vs From / TryFrom (quiz)

fn main() {
    println!("{} {} {}", (-1.5f64) as u8, 300.7f64 as u8, f64::NAN as i32);
}

// expect-stdout:
// 0 255 0
