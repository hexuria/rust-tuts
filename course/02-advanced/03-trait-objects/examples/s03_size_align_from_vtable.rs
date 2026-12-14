// Lesson section 3: Inside the vtable

use std::fmt::Debug;
use std::mem::{align_of_val, size_of_val};

#[derive(Debug)]
struct Big { _a: [u64; 4], _b: u8 }

fn main() {
    let items: Vec<Box<dyn Debug>> = vec![
        Box::new(1u8),
        Box::new([0u16; 3]),
        Box::new(Big { _a: [0; 4], _b: 0 }),
        Box::new(String::from("hi")),
    ];
    for it in &items {
        // size and align are read from the vtable at run time
        println!("size {:>2} align {}", size_of_val(&**it), align_of_val(&**it));
    }
    let got: Vec<(usize, usize)> = items
        .iter()
        .map(|it| (size_of_val(&**it), align_of_val(&**it)))
        .collect();
    assert_eq!(got, vec![(1, 1), (6, 2), (40, 8), (24, 8)]);
}

// expect-stdout:
// size  1 align 1
// size  6 align 2
// size 40 align 8
// size 24 align 8
