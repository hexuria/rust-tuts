// Overview section 5: Ownership (quiz)
// expect-error: E0382

fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{s1}, {s2}");
}
