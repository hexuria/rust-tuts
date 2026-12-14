// Primer: Before the exercises

use std::collections::BTreeMap;

fn main() {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    groups.entry("act".to_string()).or_default().push("cat".to_string());
    println!("{:?}", groups["act"]);              // ["cat"]: a &str looks up a String key
    println!("{}", groups["act"] == vec!["cat"]); // true: Vec<String> == Vec<&str>
    let keys: Vec<&String> = groups.keys().collect();
    println!("{}", keys == vec!["act"]);          // true
    println!("{:?}", groups.get("dog"));          // None, where groups["dog"] would panic
}

// expect-stdout:
// ["cat"]
// true
// true
// None
