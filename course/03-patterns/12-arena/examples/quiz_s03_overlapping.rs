// Lesson section 3: Borrowing two nodes at once

fn main() {
    let mut v = vec![10, 20, 30];
    match v.get_disjoint_mut([1, 1]) {
        Ok([a, b]) => {
            *a += 1;
            *b += 1;
            println!("{v:?}");
        }
        Err(e) => println!("{e:?}"),
    }
}

// expect-stdout:
// OverlappingIndices
