// Lesson section 1: Vec: length, capacity and growth

fn main() {
    let a: Vec<i32> = Vec::new();          // empty, no heap allocation yet
    let b = vec![10, 20, 30];              // the vec! macro
    let c = vec![0u8; 4];                  // four zeros
    let d: Vec<char> = "abc".chars().collect();
    println!("{a:?} {b:?} {c:?} {d:?}");   // [] [10, 20, 30] [0, 0, 0, 0] ['a', 'b', 'c']

    println!("len {} cap {}", a.len(), a.capacity());  // len 0 cap 0
    println!("{} bytes", std::mem::size_of::<Vec<i32>>()); // 24 bytes on 64-bit

    let mut v: Vec<i32> = Vec::new();
    let mut caps = vec![v.capacity()];
    for i in 0..20 {
        v.push(i);
        if v.capacity() != *caps.last().unwrap() {
            caps.push(v.capacity());       // record each time it grew
        }
    }
    println!("{caps:?}");                  // [0, 4, 8, 16, 32]

    let mut w: Vec<i32> = Vec::with_capacity(100);
    println!("len {} cap>=100 {}", w.len(), w.capacity() >= 100); // len 0 cap>=100 true
    w.extend([1, 2, 3]);
    w.shrink_to_fit();                     // give back the unused space
    println!("len {} cap {}", w.len(), w.capacity());  // len 3 cap 3
}

// expect-stdout:
// [] [10, 20, 30] [0, 0, 0, 0] ['a', 'b', 'c']
// len 0 cap 0
// 24 bytes
// [0, 4, 8, 16, 32]
// len 0 cap>=100 true
// len 3 cap 3
