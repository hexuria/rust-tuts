// Primer: Before the exercises

fn codes(list: impl IntoIterator<Item = u16>) -> Vec<u16> {
    list.into_iter().collect()
}

fn main() {
    let owned = vec![500, 502];
    let borrowed = [429, 503];
    println!("{:?}", codes([502, 504])); // [502, 504]
    println!("{:?}", codes(owned)); // [500, 502]
    println!("{:?}", codes(borrowed.iter().copied())); // [429, 503]
    println!("{:?}", codes(500..503)); // [500, 501, 502]
    println!("{:?}", codes(Some(418))); // [418]
    println!("{:?}", codes([])); // []
}

// expect-stdout:
// [502, 504]
// [500, 502]
// [429, 503]
// [500, 501, 502]
// [418]
// []
