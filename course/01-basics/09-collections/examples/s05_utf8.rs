// Lesson section 5: String, &str and UTF-8

fn main() {
    let s = String::from("héllo");
    println!("{} bytes, {} chars", s.len(), s.chars().count()); // 6 bytes, 5 chars
    println!("{:?}", s.as_bytes());          // [104, 195, 169, 108, 108, 111]

    let chars: Vec<char> = s.chars().collect();
    println!("{chars:?}");                    // ['h', 'é', 'l', 'l', 'o']
    println!("{:?}", s.chars().nth(1));       // Some('é')

    for (i, c) in s.char_indices() {
        print!("{i}:{c} ");                   // 0:h 1:é 3:l 4:l 5:o
    }
    println!();

    let reversed: String = s.chars().rev().collect();
    println!("{reversed}");                   // olléh

    // Slicing takes byte ranges, and they must land on char boundaries
    println!("{}", &s[0..1]);                 // h
    println!("{}", &s[1..3]);                 // é (2 bytes)
    println!("{:?} {:?}", s.get(0..2), s.get(0..3)); // None Some("hé")
    println!("{}", s.is_char_boundary(2));    // false
}

// expect-stdout:
// 6 bytes, 5 chars
// [104, 195, 169, 108, 108, 111]
// ['h', 'é', 'l', 'l', 'o']
// Some('é')
// 0:h 1:é 3:l 4:l 5:o 
// olléh
// h
// é
// None Some("hé")
// false
