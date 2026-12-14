// Lesson section 7: Fn, FnMut, FnOnce

fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }
fn call_twice(mut f: impl FnMut()) { f(); f(); }
fn run_once<F: FnOnce() -> String>(f: F) -> String { f() }
fn make_adder(k: i32) -> impl Fn(i32) -> i32 { move |x| x + k }

fn main() {
    println!("{}", apply(|v| v * 10, 4));   // 40
    let mut log = Vec::new();
    call_twice(|| log.push("x"));          // log == ["x", "x"]
    println!("{log:?}");
    let s = String::from("bye");
    println!("{}", run_once(move || s));   // bye
    println!("{}", make_adder(5)(1));      // 6; `move` needed: k would dangle
}

// expect-stdout:
// 40
// ["x", "x"]
// bye
// 6
