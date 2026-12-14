// Lesson section 5: Returning and storing closures

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn main() {
    let add5 = make_adder(5);
    assert_eq!(add5(1), 6);

    let mut c = make_counter(); // FnMut: the binding must be mut
    assert_eq!((c(), c(), c()), (1, 2, 3));
    println!("{}", std::mem::size_of_val(&add5)); // 4: one captured i32
}

// expect-stdout:
// 4
