// Lesson section 6: `+` takes the left String by value
// expect-error: E0382

fn main() {
    let a = String::from("tic");
    let b = String::from("tac");
    let plus = a + "-" + &b;
    println!("{plus}");
    println!("{a}");
}
