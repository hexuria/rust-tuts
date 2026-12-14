// Overview lesson 4: RAII and guards (exercise solution)

use std::cell::Cell;

struct Active<'a>(&'a Cell<u32>);

impl<'a> Active<'a> {
    fn enter(count: &'a Cell<u32>) -> Self { count.set(count.get() + 1); Active(count) }
}

impl Drop for Active<'_> {
    fn drop(&mut self) { self.0.set(self.0.get() - 1); }
}

fn main() {
    let count = Cell::new(0);
    let outer = Active::enter(&count);
    assert_eq!(count.get(), 1);
    {
        let _inner = Active::enter(&count);
        assert_eq!(count.get(), 2);
    }
    assert_eq!(count.get(), 1);
    drop(outer);
    assert_eq!(count.get(), 0);
    println!("ok");
}

// expect-stdout:
// ok
