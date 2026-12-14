// expect-error: E0425
// Lesson section 5: Hygiene, scoping and export

macro_rules! make_x { () => { let x = 1; }; }
fn main() {
    make_x!();
    println!("{x}");
}
