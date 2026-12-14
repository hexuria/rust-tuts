// Lesson section 8: Collecting, folding and performance

fn main() {
    let ok: Result<Vec<i32>, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).collect();
    assert_eq!(ok, Ok(vec![1, 2]));

    let firsts: Option<Vec<char>> = ["ab", "", "cd"].iter().map(|s| s.chars().next()).collect();
    assert_eq!(firsts, None);

    // sum and product short-circuit over Result and Option too
    let total: Result<i32, _> = ["3", "4"].iter().map(|s| s.parse::<i32>()).sum();
    assert_eq!(total, Ok(7));
}
