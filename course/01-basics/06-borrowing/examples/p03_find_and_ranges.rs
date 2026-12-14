// Primer: Before the exercises

fn main() {
    let s = "héllo wörld";
    let i = s.find(' ').unwrap();  // a byte offset, not a char count
    println!("{i}");               // 6
    println!("{:?}", &s[..i]);     // "héllo"
    println!("{:?}", &s[i + 1..]); // "wörld"
    println!("{:?}", s.find('z')); // None
}

// expect-stdout:
// 6
// "héllo"
// "wörld"
// None
