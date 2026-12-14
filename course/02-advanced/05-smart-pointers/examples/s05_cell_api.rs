// Lesson section 5: Cell: mutation without references

use std::cell::Cell;

struct Counter {
    hits: Cell<u32>,
}

impl Counter {
    fn touch(&self) -> u32 {
        // &self, yet we mutate: interior mutability
        self.hits.set(self.hits.get() + 1);
        self.hits.get()
    }
}

fn main() {
    let c = Cell::new(5);
    c.set(6);
    let old = c.replace(10);
    println!("old {old}, now {}", c.get());

    let name = Cell::new(String::from("ferris"));
    let taken = name.take(); // leaves String::default()
    println!("taken {taken:?}, left {:?}", name.take());
    name.set(String::from("crab"));
    println!("into_inner {:?}", name.into_inner());

    let a = Cell::new(1);
    let b = Cell::new(2);
    a.swap(&b);
    println!("a {} b {}", a.get(), b.get());

    let mut owned = Cell::new(3);
    *owned.get_mut() += 1; // &mut Cell gives &mut T: no runtime cost, statically checked
    println!("owned {}", owned.get());

    let counter = Counter { hits: Cell::new(0) };
    counter.touch();
    counter.touch();
    println!("hits {}", counter.touch());

    // Cell::from_mut and as_slice_of_cells: mutate a slice through shared handles
    let mut arr = [1, 2, 3];
    let cells: &[Cell<i32>] = Cell::from_mut(&mut arr[..]).as_slice_of_cells();
    for w in cells.windows(2) {
        w[1].set(w[1].get() + w[0].get());
    }
    println!("{:?}", arr);
}

// expect-stdout:
// old 6, now 10
// taken "ferris", left ""
// into_inner "crab"
// a 2 b 1
// owned 4
// hits 3
// [1, 3, 6]
