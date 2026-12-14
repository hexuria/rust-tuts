// Lesson section 2: Adding, removing and reading elements

fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);                          // [1, 2, 3, 4]
    let last = v.pop();                 // Some(4), v = [1, 2, 3]
    v.insert(0, 0);                     // [0, 1, 2, 3]   shifts everything right
    let removed = v.remove(1);          // 1, v = [0, 2, 3]   shifts left
    println!("{last:?} {removed} {v:?}");  // Some(4) 1 [0, 2, 3]

    let mut w = vec!['a', 'b', 'c', 'd', 'e'];
    let gone = w.swap_remove(1);        // 'b'; the last element 'e' fills the hole
    println!("{gone} {w:?}");           // b ['a', 'e', 'c', 'd']

    let mut n = vec![5, 1, 8, 2, 9, 4];
    n.retain(|&x| x % 2 == 0);          // keep the even ones, in order
    println!("{n:?}");                  // [8, 2, 4]
    n.extend([4, 4, 7]);                // append from any iterable
    n.dedup();                          // drop *consecutive* duplicates only
    println!("{n:?}");                  // [8, 2, 4, 7]
    n.truncate(2);                      // keep the first 2
    println!("{n:?} {}", n.is_empty()); // [8, 2] false
    n.clear();
    println!("{n:?} {}", n.is_empty()); // [] true
}

// expect-stdout:
// Some(4) 1 [0, 2, 3]
// b ['a', 'e', 'c', 'd']
// [8, 2, 4]
// [8, 2, 4, 7]
// [8, 2] false
// [] true
