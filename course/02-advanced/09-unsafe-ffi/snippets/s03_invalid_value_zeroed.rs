// Lesson section 3: Uninitialised memory (the `invalid_value` lint on `mem::zeroed::<&i32>()`)
// expect-warning: the type `&i32` does not permit zero-initialization

fn main() {
    let r: &i32 = unsafe { std::mem::zeroed() };
    println!("{r}");
}
