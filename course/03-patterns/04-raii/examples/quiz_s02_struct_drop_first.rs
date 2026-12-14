// Lesson section 2: Drop order, precisely

#![allow(dead_code)]
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }
struct Car {
    engine: N,
    wheels: N,
}
impl Drop for Car {
    fn drop(&mut self) {
        println!("car");
    }
}

fn main() {
    let _a = N("a");
    let _car = Car { engine: N("engine"), wheels: N("wheels") };
    let _b = N("b");
}

// expect-stdout:
// b
// car
// engine
// wheels
// a
