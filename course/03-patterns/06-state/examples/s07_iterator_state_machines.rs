// Lesson section 7: Async functions and iterators: state machines rustc writes for you
// Iterators as state machines: a struct, from_fn, successors.

struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.a;
        (self.a, self.b) = (self.b, self.a + self.b);
        Some(out)
    }
}

fn main() {
    let by_hand: Vec<u64> = Fib { a: 0, b: 1 }.take(8).collect();

    // the same machine with the state captured by a closure
    let (mut a, mut b) = (0u64, 1u64);
    let closure: Vec<u64> = std::iter::from_fn(move || {
        let out = a;
        (a, b) = (b, a + b);
        Some(out)
    })
    .take(8)
    .collect();

    // when the next state depends only on the previous item
    let doubling: Vec<u32> = std::iter::successors(Some(1u32), |&n| n.checked_mul(2))
        .take(6)
        .collect();

    println!("{by_hand:?}");
    println!("{closure:?}");
    println!("{doubling:?}");
}

// expect-stdout:
// [0, 1, 1, 2, 3, 5, 8, 13]
// [0, 1, 1, 2, 3, 5, 8, 13]
// [1, 2, 4, 8, 16, 32]
