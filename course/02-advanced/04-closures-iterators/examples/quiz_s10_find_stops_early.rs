// Lesson section 10: Recap cheat sheet

fn main() {
    let mut seen = 0;
    let first_big = (1..=10).map(|x| { seen += 1; x * x }).find(|&sq| sq > 20);
    assert_eq!(first_big, Some(25));
    println!("seen = {seen}");
}

// expect-stdout:
// seen = 5
