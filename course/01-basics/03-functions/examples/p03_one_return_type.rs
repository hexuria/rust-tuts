// Primer: Before the exercises
// One closure, with the choice inside it: a single concrete type.
fn pick(double: bool, k: i32) -> impl Fn(i32) -> i32 {
    move |x| if double { x * k } else { x + k }
}

// Or erase the types behind a pointer (Box is covered in a later lesson).
fn pick_boxed(double: bool, k: i32) -> Box<dyn Fn(i32) -> i32> {
    if double {
        Box::new(move |x| x * k)
    } else {
        Box::new(move |x| x + k)
    }
}

fn main() {
    println!("{} {}", pick(true, 2)(5), pick(false, 2)(5));               // 10 7
    println!("{} {}", pick_boxed(true, 2)(5), pick_boxed(false, 2)(5));   // 10 7
}

// expect-stdout:
// 10 7
// 10 7
