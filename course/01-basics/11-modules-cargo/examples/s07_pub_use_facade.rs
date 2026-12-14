// Lesson section 7: Re-exports: shaping a public API

mod numbers {
    mod parser { // private: an implementation detail
        pub fn parse(s: &str) -> Vec<i64> {
            s.split(',').filter_map(|p| p.trim().parse().ok()).collect()
        }
    }

    mod stats {
        pub fn mean(v: &[i64]) -> Option<f64> {
            if v.is_empty() {
                return None;
            }
            Some(v.iter().sum::<i64>() as f64 / v.len() as f64)
        }
    }

    // The public API: flat, and independent of the file layout above.
    pub use parser::parse;
    pub use stats::mean;

    // A prelude module: one glob import gives users the common items.
    pub mod prelude {
        pub use super::{mean, parse};
    }
}

use numbers::prelude::*;

fn main() {
    let v = parse("3, 4, x, 5");
    println!("{v:?} {:?}", mean(&v));              // [3, 4, 5] Some(4.0)
    println!("{:?}", numbers::mean(&[]));          // None
}

// expect-stdout:
// [3, 4, 5] Some(4.0)
// None
