// Lesson section 8: Where the borrow checker says no

use std::collections::HashMap;

fn main() {
    let mut map: HashMap<u32, String> = HashMap::new();
    let k = 1;
    if let Some(v) = map.get(&k) {
        println!("found {v}");
    } else {
        map.insert(k, String::from("new"));
    }
    assert_eq!(map[&k], "new");
}
