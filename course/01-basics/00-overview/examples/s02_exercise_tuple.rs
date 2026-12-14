// Overview section 2: Basic types

fn main() {
    let me: (&str, u8, bool) = ("Ferris", 8, true);
    let (name, age, likes) = me;
    println!("{name} is {age}, likes Rust: {likes}");
}

// expect-stdout:
// Ferris is 8, likes Rust: true
