// Lesson section 5: Returning and storing closures

fn len_getter(v: &[i32]) -> impl Fn() -> usize {
    move || v.len() // `move` copies the slice reference in
}

fn main() {
    let data = vec![1, 2, 3];
    let get = len_getter(&data);
    assert_eq!(get(), 3);
}
