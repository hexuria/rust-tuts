// Lesson section 7: Deleting nodes

fn main() {
    let mut v = vec!['a', 'b', 'c', 'd'];
    let x = v.swap_remove(1);
    println!("{x} {v:?}");
}

// expect-stdout:
// b ['a', 'd', 'c']
