// Primer: Before the exercises
// expect-error: E0373

fn fixed(ms: u64) -> impl Fn(u32) -> u64 {
    |_| ms
}

fn main() {
    let f = fixed(50);
    println!("{}", f(0));
}
