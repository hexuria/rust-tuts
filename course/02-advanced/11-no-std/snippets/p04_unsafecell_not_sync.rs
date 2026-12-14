// Primer: Before the exercises
// expect-error: E0277

use core::cell::UnsafeCell;

struct Arena {
    memory: UnsafeCell<[u8; 16]>,
}

static ARENA: Arena = Arena { memory: UnsafeCell::new([0; 16]) };

fn main() {
    let first = unsafe { (*ARENA.memory.get())[0] };
    println!("{first}");
}
