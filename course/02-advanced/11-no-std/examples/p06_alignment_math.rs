// Primer: Before the exercises

use core::alloc::Layout;

fn main() {
    let layout = Layout::new::<u64>();
    println!("{} {}", layout.size(), layout.align()); // 8 8
    println!("{}", Layout::from_size_align(8, 3).is_err()); // true: align must be a power of two

    // Round an address up to the next multiple of the alignment.
    println!("{}", 13usize.next_multiple_of(8)); // 16
    println!("{}", 16usize.next_multiple_of(8)); // 16
    println!("{:?}", (usize::MAX - 2).checked_next_multiple_of(8)); // None: would overflow

    // An array of u8 only promises alignment 1, so its address can be anything.
    let bytes = [0u8; 16];
    let addr = bytes.as_ptr().addr();
    let aligned = addr.next_multiple_of(8);
    println!("{}", aligned - addr < 8); // true: at most 7 bytes of padding
}

// expect-stdout:
// 8 8
// true
// 16
// 16
// None
// true
