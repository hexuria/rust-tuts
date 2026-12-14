// Overview section 5: Smart pointers and interior mutability (exercise solution)

struct Noisy(&'static str);
impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    let _ = Noisy("c");
    println!("end of main");
}

// expect-stdout:
// drop c
// end of main
// drop b
// drop a
