// Overview section 4: Closures and iterators (exercise solution)

struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 { return None; }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}
fn main() {
    let v: Vec<u32> = Countdown(3).collect();
    assert_eq!(v, [3, 2, 1]);
    assert_eq!(Countdown(5).filter(|n| n % 2 == 1).sum::<u32>(), 9);
    println!("ok");
}

// expect-stdout:
// ok
