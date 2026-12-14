// Lesson section 2: Capture modes and disjoint fields

struct Player {
    name: String,
    score: u32,
}

fn main() {
    let mut p = Player { name: String::from("ferris"), score: 0 };
    let mut bump = || p.score += 10; // captures only `p.score`, mutably
    println!("{}", p.name);          // `p.name` is still free
    bump();
    assert_eq!(p.score, 10);
}

// expect-stdout:
// ferris
