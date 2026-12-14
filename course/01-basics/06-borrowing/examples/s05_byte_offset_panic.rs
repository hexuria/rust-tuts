// Lesson section 5: string slice ranges are byte offsets
// Panics with: end byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2 of string)
// expect: panic

fn main() {
    let s = String::from("é");
    let first = &s[0..1];
    println!("{first}");
}
