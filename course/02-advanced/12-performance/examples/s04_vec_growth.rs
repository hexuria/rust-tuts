// Lesson section 4: Allocation: Vec, String and boxed slices

fn growth<T: Default>() -> Vec<usize> {
    let mut v: Vec<T> = Vec::new();
    let mut caps = vec![v.capacity()];
    for _ in 0..100 {
        v.push(T::default());
        if v.capacity() != *caps.last().unwrap() {
            caps.push(v.capacity());
        }
    }
    caps
}

fn main() {
    println!("u32: {:?}", growth::<u32>());
    println!("u8:  {:?}", growth::<u8>());

    let mut v: Vec<u32> = Vec::with_capacity(100);
    let start = v.capacity();
    v.extend(0..100);
    println!("with_capacity: {start} -> {}", v.capacity());
}

// expect-stdout:
// u32: [0, 4, 8, 16, 32, 64, 128]
// u8:  [0, 8, 16, 32, 64, 128]
// with_capacity: 100 -> 100
