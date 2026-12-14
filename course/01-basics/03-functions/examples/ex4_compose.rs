// Exercise 4: function composition (reference solution as a runnable demo)

fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |x| g(f(x))
}

fn main() {
    let offset = 10;
    let h = compose(|x| x * 2, move |x| x + offset);
    println!("{}", h(5));                 // 20

    fn sq(x: i32) -> i32 { x * x }
    println!("{}", compose(sq, sq)(3));   // 81
    // A fn-pointer version would reject the capturing closure
    // `move |x| x + offset` (it can't coerce to fn), and each call would be
    // an indirect call through a pointer instead of a static, inlinable one.
}

// expect-stdout:
// 20
// 81
