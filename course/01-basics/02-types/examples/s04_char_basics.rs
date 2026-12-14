// Lesson section 4: bool, char, and a first look at &str vs String

fn main() {
    let c = 'é';                 // char, 4 bytes in memory
    let crab = '🦀';              // still one char
    let b = b'a';                // u8 = 97 (ASCII only)
    let s = "a";                 // &str, not a char
    // let x: char = b'a';         // E0308: expected `char`, found `u8`

    println!("{}", c.len_utf8());                 // 2: bytes it needs inside a UTF-8 string
    println!("{:?}", char::from_u32(0xD800));     // None: a surrogate isn't a scalar value
    println!("{:?}", char::from(65u8));           // 'A'  (From<u8> is lossless)
    println!("{:?}", char::try_from(0x1F980u32)); // Ok('🦀')
    println!("{:?}", '7'.to_digit(10));           // Some(7)
    println!("{}", '7' as u8);                    // 55: the code point, not the digit
    println!("{}", ('a'..='e').count());          // 5: chars form ranges
}

// expect-stdout:
// 2
// None
// 'A'
// Ok('🦀')
// Some(7)
// 55
// 5
