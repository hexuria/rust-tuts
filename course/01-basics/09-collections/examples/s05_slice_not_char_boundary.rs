// Lesson section 5: slicing inside a multi-byte char panics at run time
// Panics with: end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
// expect: panic

fn main() {
    let s = String::from("héllo");
    let t = &s[0..2];
    println!("{t}");
}
