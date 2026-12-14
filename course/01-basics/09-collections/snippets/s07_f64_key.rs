// Lesson section 7: keys must be Hash + Eq, and f64 is neither
// expect-error: E0599

use std::collections::HashMap;

fn main() {
    let mut prices: HashMap<f64, &str> = HashMap::new();
    prices.insert(1.5, "tea");
    println!("{}", prices.len());
}
