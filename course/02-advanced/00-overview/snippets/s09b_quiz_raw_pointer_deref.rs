// Overview section 9: Unsafe Rust and FFI (quiz)
// expect-error: E0133

fn main() {
    let x = 5;
    let p = &raw const x;
    println!("{}", *p);
}
