// Lesson section 3: keep a Vec sorted with binary_search + insert

fn main() {
    let mut sorted = vec![10, 20, 30];
    for x in [25, 5, 20] {
        let i = match sorted.binary_search(&x) {
            Ok(i) => i,      // already there: insert next to it
            Err(i) => i,     // not there: i is where it belongs
        };
        sorted.insert(i, x);
    }
    println!("{sorted:?}"); // [5, 10, 20, 20, 25, 30]
}

// expect-stdout:
// [5, 10, 20, 20, 25, 30]
