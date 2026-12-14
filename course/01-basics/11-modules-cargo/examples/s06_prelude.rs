// Lesson section 6: the prelude (no `use` lines at all in this file)

fn main() {
    let v: Vec<u8> = Vec::from_iter(1..4);          // Vec and FromIterator
    let s: String = v.iter().map(|n| n.to_string()).collect(); // String, ToString, Iterator
    let small = u8::try_from(300_i32).ok();         // TryFrom, Option (2021 prelude and later)
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(|x| x * 2);
    println!("{v:?} {s} {small:?} {}", boxed(21)); // [1, 2, 3] 123 None 42

    // The same items, by their full path:
    let w: std::vec::Vec<u8> = std::prelude::rust_2024::Vec::new();
    println!("{}", w.len());                       // 0
}

// expect-stdout:
// [1, 2, 3] 123 None 42
// 0
