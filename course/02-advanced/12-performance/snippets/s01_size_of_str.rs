// Lesson section 1: Size, alignment and size_of_val
// expect-error: E0277

fn main() {
    println!("{}", size_of::<str>());
}
