// Lesson section 4: Closures as strategies
// expect-error: E0525

struct Runner<F: Fn() -> u32> { f: F }
impl<F: Fn() -> u32> Runner<F> {
    fn run(&self) -> u32 { (self.f)() }
}
fn main() {
    let mut n = 0;
    let counter = || { n += 1; n };
    let r = Runner { f: counter };
    println!("{} {}", r.run(), r.run());
}
