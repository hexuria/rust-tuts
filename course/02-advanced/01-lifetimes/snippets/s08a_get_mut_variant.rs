// Lesson section 8: Where the borrow checker says no
// expect-error: E0499
// The `get_mut` version of problem case #3: E0499 for `insert` and for the final `get_mut`.

use std::collections::HashMap;

fn get_or_insert(map: &mut HashMap<u32, String>, k: u32) -> &mut String {
    if let Some(v) = map.get_mut(&k) {
        return v;
    }
    map.insert(k, String::from("new"));
    map.get_mut(&k).unwrap()
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", get_or_insert(&mut m, 1));
}
