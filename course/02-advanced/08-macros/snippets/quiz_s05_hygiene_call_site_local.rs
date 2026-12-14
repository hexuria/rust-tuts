// expect-error: E0425
// Lesson section 5: Hygiene, scoping and export

macro_rules! double_y { () => { y * 2 }; }
fn main() {
    let y = 3;
    println!("{}", double_y!());
}
