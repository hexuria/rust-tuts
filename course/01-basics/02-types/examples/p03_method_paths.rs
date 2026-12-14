// Primer: Before the exercises
fn main() {
    let s = "a1٣";
    let a = s.chars().filter(|c| c.is_numeric()).count();     // closure: c is a &char
    let b = s.chars().filter(char::is_ascii_digit).count();   // takes &self: fits filter
    let c = s.bytes().filter(u8::is_ascii_digit).count();     // the same for bytes
    println!("{a} {b} {c}");                                  // 2 1 1
    println!("{:x?}", s.as_bytes());                          // [61, 31, d9, a3]
    println!("{}", b'7' - b'0');                              // 7
}

// expect-stdout:
// 2 1 1
// [61, 31, d9, a3]
// 7
