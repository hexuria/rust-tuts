// Lesson section 7: Strategy in std (and template method)

fn main() {
    let s = "ann,bob;cat dan";
    let a: Vec<&str> = s.split(',').collect();                              // char
    let b: Vec<&str> = s.split([',', ';', ' ']).collect();                  // [char; N]
    let c: Vec<&str> = s.split(|ch: char| !ch.is_alphabetic()).collect();   // closure
    let d = s.find("cat");                                                  // &str
    println!("{a:?}\n{b:?}\n{c:?}\n{d:?}");
}

// expect-stdout:
// ["ann", "bob;cat dan"]
// ["ann", "bob", "cat", "dan"]
// ["ann", "bob", "cat", "dan"]
// Some(8)
