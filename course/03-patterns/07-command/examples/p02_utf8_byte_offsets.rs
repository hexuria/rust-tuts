// Primer: Before the exercises
fn main() {
    let mut doc = String::from("héllo");
    println!("{} chars, {} bytes", doc.chars().count(), doc.len()); // 5 chars, 6 bytes
    let pairs: Vec<String> = doc.char_indices().map(|(i, ch)| format!("{i}:{ch}")).collect();
    println!("{}", pairs.join(" ")); // 0:h 1:é 3:l 4:l 5:o
    println!("{} {}", doc.is_char_boundary(1), doc.is_char_boundary(2)); // true false
    doc.insert_str(3, "!"); // byte 3 is where the first `l` starts
    println!("{doc}"); // hé!llo
    doc.replace_range(1..3, "e"); // bytes 1..3 are the two bytes of `é`
    println!("{doc}"); // he!llo
}

// expect-stdout:
// 5 chars, 6 bytes
// 0:h 1:é 3:l 4:l 5:o
// true false
// hé!llo
// he!llo
