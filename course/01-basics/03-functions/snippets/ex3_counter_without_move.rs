// expect-error: E0373
// Exercise 3: without `move`, the returned closure would borrow a local.

fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    || {
        n += 1;
        n
    }
}
