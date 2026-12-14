// Lesson section 5: a String cannot be indexed by an integer
// expect-error: E0277

fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
