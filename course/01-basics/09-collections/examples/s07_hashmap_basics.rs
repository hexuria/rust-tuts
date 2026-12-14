// Lesson section 7: HashMap basics

use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    println!("{:?}", stock.insert("apple".to_string(), 3));  // None: new key
    println!("{:?}", stock.insert("apple".to_string(), 5));  // Some(3): old value back
    stock.insert("pear".to_string(), 2);

    println!("{:?}", stock.get("apple"));        // Some(5)   (look up with a &str)
    println!("{:?}", stock.get("plum"));         // None
    println!("{}", stock.contains_key("pear"));  // true
    println!("{}", stock["pear"]);               // 2 (panics if the key is missing)

    if let Some(n) = stock.get_mut("pear") {
        *n += 10;
    }
    println!("{:?}", stock.remove("pear"));      // Some(12)
    println!("{:?}", stock.remove("pear"));      // None
    println!("{}", stock.len());                 // 1

    let from_pairs: HashMap<&str, i32> = HashMap::from([("a", 1), ("b", 2)]);
    println!("{}", from_pairs["b"]);             // 2
}

// expect-stdout:
// None
// Some(3)
// Some(5)
// None
// true
// 2
// Some(12)
// None
// 1
// 2
