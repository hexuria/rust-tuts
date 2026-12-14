// Primer: Before the exercises
// expect-stdout:
// 110
// 233
// Uv, mbé!
// STRASSE
fn rot13(c: char) -> char {
    match c {
        // `c as u8` is the ASCII code; `b'a'` is the byte 97.
        'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char,
        'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char,
        _ => c,
    }
}

fn main() {
    println!("{}", 'n' as u8); // 110
    println!("{}", 'é' as u8); // 233: `as` truncates, it does not check
    let s: String = "Hi, zoé!".chars().map(rot13).collect();
    println!("{s}"); // Uv, mbé!
    println!("{}", "straße".to_uppercase()); // STRASSE
}
