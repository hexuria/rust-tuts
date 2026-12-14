// expect-error: E0382
// Lesson section 6: rustc: use of moved value: `s`
// ... value moved here, in previous iteration of loop

fn consume(s: String) { println!("{s}"); }

fn main() {
    let s = String::from("hi");
    for _ in 0..3 {
        consume(s);
    }
}
