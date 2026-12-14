// Lesson section 3: Uninitialised memory (the runtime check in `mem::zeroed`)
// For a type where zero bytes are invalid, std panics without unwinding and the
// process aborts with "attempted to zero-initialize type `&i32`, which is invalid".
// Most UB has no such check.
// expect: panic

#![allow(invalid_value)]

fn main() {
    let r: &i32 = unsafe { std::mem::zeroed() };
    println!("{r}");
}
