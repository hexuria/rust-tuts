// Primer: Before the exercises
// expect-error: E0277
use std::collections::HashMap;
use std::panic;

fn main() {
    let mut map: HashMap<&str, i32> = HashMap::new();
    let r = panic::catch_unwind(|| {
        map.insert("half", 1);
    });
    println!("{} {}", r.is_ok(), map.len());
}
