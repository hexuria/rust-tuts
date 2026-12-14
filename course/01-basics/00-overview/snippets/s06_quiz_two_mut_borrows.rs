// Overview section 6: Borrowing and references (quiz)
// expect-error: E0499

fn main() {
    let mut s = String::from("hi");
    let r1 = &mut s;
    let r2 = &mut s;
    println!("{r1} {r2}");
}
