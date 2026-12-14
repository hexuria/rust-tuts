// Primer: Before the exercises
// expect-error: E0277
fn make_counter() -> impl FnMut() -> u32 {
    todo!()                       // error[E0277]: expected a `FnMut()` closure, found `!`
}

fn main() {
    let _ = make_counter;
}
