// Lesson section 6: Object lifetimes and auto traits

// Box<dyn Fn() -> usize + 'a> lets the closure borrow locals
fn call_boxed<'a>(f: Box<dyn Fn() -> usize + 'a>) -> usize {
    f()
}

fn main() {
    let name = String::from("ferris");
    let r = &name;
    assert_eq!(call_boxed(Box::new(move || r.len())), 6);
    println!("ok");
}

// expect-stdout:
// ok
