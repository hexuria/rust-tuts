// Lesson section 8: Where the borrow checker says no

use std::collections::HashMap;

// 1. Look up twice: the first lookup's borrow does not flow into the return value.
fn get_or_insert_twice(map: &mut HashMap<u32, String>, k: u32) -> &String {
    if !map.contains_key(&k) {
        map.insert(k, String::from("new"));
    }
    map.get(&k).unwrap()
}

// 2. Entry API: one lookup, one borrow.
fn get_or_insert_entry(map: &mut HashMap<u32, String>, k: u32) -> &mut String {
    map.entry(k).or_insert_with(|| String::from("new"))
}

// 3. Return an index instead of a reference.
fn find_or_push(v: &mut Vec<String>, s: &str) -> usize {
    if let Some(i) = v.iter().position(|x| x == s) {
        return i;
    }
    v.push(s.to_string());
    v.len() - 1
}

fn main() {
    let mut m = HashMap::new();
    m.insert(1, String::from("old"));
    assert_eq!(get_or_insert_twice(&mut m, 1), "old");
    get_or_insert_entry(&mut m, 3).push('!');
    assert_eq!(m[&3], "new!");
    let mut v = vec![String::from("a")];
    let i = find_or_push(&mut v, "b");
    assert_eq!(v[i], "b");
    println!("ok");
}

// expect-stdout:
// ok
