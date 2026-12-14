// Lesson section 6: Function pointers: the humble strategy
// expect-error: E0308

fn main() {
    let rate = 10;
    let f: fn(u64) -> u64 = |c| c - c * rate / 100;
    println!("{}", f(2000));
}
