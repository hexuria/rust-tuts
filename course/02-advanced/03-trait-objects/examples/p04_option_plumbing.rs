// Primer: Before the exercises
use std::collections::HashMap;

fn first_number(words: &[&str]) -> Option<u32> {
    let first = words.first()?; // None if the slice is empty
    first.parse().ok() // parse::<u32>, picked by the return type
}

fn main() {
    println!("{:?}", first_number(&["42", "x"])); // Some(42)
    println!("{:?}", first_number(&["x"])); // None
    println!("{:?}", first_number(&[])); // None

    let mut groups: HashMap<&str, Vec<u32>> = HashMap::new();
    groups.entry("a").or_default().push(1); // inserts an empty Vec first
    groups.entry("a").or_default().push(2);
    let owned: Option<Vec<u32>> = groups.get("a").cloned(); // Option<&V> to Option<V>
    println!("{owned:?}"); // Some([1, 2])

    let name: Option<String> = Some("svc".to_string());
    println!("{}", name.as_deref() == Some("svc")); // true
    println!("{}", name.is_some_and(|n| n.len() == 3)); // true
}

// expect-stdout:
// Some(42)
// None
// None
// Some([1, 2])
// true
// true
