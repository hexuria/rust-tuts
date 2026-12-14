// Lesson section 7: Async functions and iterators: state machines rustc writes for you
// Quiz: a from_fn closure whose state is an Option.

fn main() {
    let mut next = Some(6u32);
    let seq: Vec<u32> = std::iter::from_fn(|| {
        let cur = next?;
        next = match cur {
            1 => None,
            n if n % 2 == 0 => Some(n / 2),
            n => Some(3 * n + 1),
        };
        Some(cur)
    })
    .collect();
    println!("{seq:?}");
}

// expect-stdout:
// [6, 3, 10, 5, 16, 8, 4, 2, 1]
