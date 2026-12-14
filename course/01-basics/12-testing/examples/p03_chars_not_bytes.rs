// Primer: Before the exercises
// expect-stdout:
// 6 bytes, 5 chars
// C:keep r:keep è:other m:keep e:keep
// e

fn main() {
    let word = "Crème";
    println!("{} bytes, {} chars", word.len(), word.chars().count()); // 6 bytes, 5 chars

    // chars() yields Unicode scalar values; `è` is one char, and it is not ASCII.
    let kinds: Vec<String> = word
        .chars()
        .map(|c| format!("{c}:{}", if c.is_ascii_alphanumeric() { "keep" } else { "other" }))
        .collect();
    println!("{}", kinds.join(" ")); // C:keep r:keep è:other m:keep e:keep

    println!("{}", 'E'.to_ascii_lowercase()); // e
}
