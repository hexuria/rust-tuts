// Overview section 2: Basic types (quiz)
// expect: panic

fn main() {
    let arr = [10, 20, 30];
    let i = std::env::args().count() + 2; // 3 when run with no arguments
    println!("{}", arr[i]);
}
