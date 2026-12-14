// Lesson section 7: Implementing your own iterators

use std::iter;

fn main() {
    let mut n = 0;
    let evens: Vec<u32> = iter::from_fn(|| {
        n += 2;
        if n <= 8 { Some(n) } else { None }
    })
    .collect();
    assert_eq!(evens, [2, 4, 6, 8]);

    // stops when checked_mul overflows u32 and returns None
    let powers: Vec<u32> = iter::successors(Some(1u32), |&x| x.checked_mul(10)).collect();
    assert_eq!(powers.len(), 10);
    assert_eq!(*powers.last().unwrap(), 1_000_000_000);

    let mut k = 0;
    let squares: Vec<i32> = iter::repeat_with(|| { k += 1; k * k }).take(4).collect();
    assert_eq!(squares, [1, 4, 9, 16]);
}
