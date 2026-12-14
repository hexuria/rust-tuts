// Lesson section 8: Collecting, folding and performance

fn main() {
    let inputs = ["1", "2", "x", "4", "y"];
    let mut parsed = 0;
    let r: Result<Vec<i32>, std::num::ParseIntError> = inputs
        .iter()
        .map(|s| {
            parsed += 1;
            s.parse::<i32>()
        })
        .collect();
    println!("parsed = {parsed}");
    assert_eq!(r.unwrap_err().to_string(), "invalid digit found in string");
}

// expect-stdout:
// parsed = 3
