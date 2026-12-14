// Lesson section 4: Unsafe attributes (the bare form is rejected on edition 2024)
// expect-error

#[no_mangle]
pub extern "C" fn answer() -> i32 {
    42
}

fn main() {
    println!("{}", answer());
}
