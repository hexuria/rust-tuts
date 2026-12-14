// Lesson section 10: Recap cheat sheet (quiz)

struct Meters(f64);

impl From<i32> for Meters {
    fn from(v: i32) -> Self {
        Meters(v as f64)
    }
}

impl From<i64> for Meters {
    fn from(v: i64) -> Self {
        Meters(v as f64)
    }
}

fn main() {
    let m: Meters = 5.into();
    println!("{}", m.0);
}

// expect-stdout:
// 5
