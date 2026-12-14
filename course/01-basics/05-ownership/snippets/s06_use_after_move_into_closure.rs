// expect-error: E0382
// Lesson section 6: rustc: borrow of moved value: `msg`

fn main() {
    let msg = String::from("bye");
    let f = move || msg.len();
    println!("{}", f());
    println!("{msg}");
}
