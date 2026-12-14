// Lesson section 4: Allocation: Vec, String and boxed slices

fn main() {
    let mut a = vec![1, 2, 3];
    a.reserve(1); // room for at least 1 more; may grow further
    let mut b = vec![1, 2, 3];
    b.reserve_exact(1); // room for exactly 1 more (the allocator may still round)
    println!("reserve: {}  reserve_exact: {}", a.capacity(), b.capacity());

    let mut buf: Vec<u8> = Vec::with_capacity(64);
    buf.extend_from_slice(b"first message");
    buf.clear(); // length 0, the allocation stays
    println!("after clear: len {} cap {}", buf.len(), buf.capacity());
    buf.shrink_to_fit(); // gives the memory back
    println!("after shrink_to_fit: len {} cap {}", buf.len(), buf.capacity());
}

// expect-stdout:
// reserve: 6  reserve_exact: 4
// after clear: len 0 cap 64
// after shrink_to_fit: len 0 cap 0
