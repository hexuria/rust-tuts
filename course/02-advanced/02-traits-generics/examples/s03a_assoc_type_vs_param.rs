// Lesson section 3: Associated types versus generic parameters

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
}

struct Celsius(f64);

impl From<i32> for Celsius {
    fn from(v: i32) -> Self {
        Celsius(v as f64)
    }
}

impl From<f64> for Celsius {
    fn from(v: f64) -> Self {
        Celsius(v)
    }
}

fn main() {
    let total: u32 = Countdown(3).sum();
    let a: Celsius = 20.into();
    let b = Celsius::from(21.5);
    println!("{total} {} {}", a.0, b.0); // 6 20 21.5
}

// expect-stdout:
// 6 20 21.5
