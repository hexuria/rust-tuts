// Lesson section 5: impl Trait or Box<dyn Trait>

// impl Trait return is ideal when there is exactly one concrete type, even an unnameable one
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn evens_boxed(limit: u32, rev: bool) -> Box<dyn Iterator<Item = u32>> {
    if rev {
        Box::new((0..limit).rev().filter(|n| n % 2 == 0))
    } else {
        Box::new((0..limit).filter(|n| n % 2 == 0))
    }
}

fn main() {
    assert_eq!(evens(7).collect::<Vec<_>>(), vec![0, 2, 4, 6]);
    assert_eq!(evens_boxed(7, true).collect::<Vec<_>>(), vec![6, 4, 2, 0]);
    println!("ok");
}

// expect-stdout:
// ok
