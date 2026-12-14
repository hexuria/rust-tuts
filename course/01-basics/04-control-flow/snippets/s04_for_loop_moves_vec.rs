// expect-error: E0382
// Lesson section 4: `for s in names` consumes the vector.
// rustc: borrow of moved value: `names`

fn main() {
    let names = vec![String::from("ana"), String::from("bo")];
    for s in names { let owned: String = s; }
    println!("{}", names.len());
}
