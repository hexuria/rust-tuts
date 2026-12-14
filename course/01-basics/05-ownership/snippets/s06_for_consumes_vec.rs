// expect-error: E0382
// Lesson section 6: rustc: borrow of moved value: `v`

fn consume(s: String) { println!("{s}"); }

fn main() {
    let v = vec![String::from("a"), String::from("b")];
    for x in v { consume(x); }
    println!("{}", v.len());
}
