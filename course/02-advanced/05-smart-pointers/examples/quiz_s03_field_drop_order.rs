// Lesson section 3: Drop: exactly when destructors run

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
struct Pair { first: Noisy, second: Noisy }
impl Drop for Pair {
    fn drop(&mut self) { println!("drop Pair"); }
}
fn main() {
    let _p = Pair { second: Noisy("second"), first: Noisy("first") };
}

// expect-stdout:
// drop Pair
// drop first
// drop second
