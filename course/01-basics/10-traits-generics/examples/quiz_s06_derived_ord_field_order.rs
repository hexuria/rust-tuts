// Lesson section 6 quiz: derived Ord compares fields top to bottom

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    name: String,
    points: u32,
}

fn main() {
    let scores = vec![
        Score { name: String::from("ada"), points: 90 },
        Score { name: String::from("bob"), points: 10 },
    ];
    let best = scores.iter().max().unwrap();
    println!("{}", best.name);
}

// expect-stdout:
// bob
