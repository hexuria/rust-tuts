// Lesson section 4: Commands as boxed closures
// Quiz: move copies a Copy capture instead of sharing it.

struct Counter {
    n: i32,
}

fn main() {
    let mut ops: Vec<Box<dyn FnMut(&mut Counter)>> = Vec::new();
    let step = 5;
    ops.push(Box::new(move |c| c.n += step));
    let mut calls = 0;
    ops.push(Box::new(move |c| {
        calls += 1;
        c.n *= 2;
        println!("doubling, call {calls}");
    }));
    let mut c = Counter { n: 1 };
    for _round in 0..2 {
        for op in ops.iter_mut() {
            op(&mut c);
        }
    }
    println!("n = {}, outer calls = {calls}", c.n);
}

// expect-stdout:
// doubling, call 1
// doubling, call 2
// n = 34, outer calls = 0
