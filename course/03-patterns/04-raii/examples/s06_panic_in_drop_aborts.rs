// Lesson section 6: Panics and unwinding
// expect: panic

struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        panic!("boom in drop");
    }
}

fn main() {
    let _b = Bomb;
    panic!("first");
}
