// Lesson section 3: every row of the range table, printed.

fn show(label: &str, it: impl Iterator<Item = impl std::fmt::Display>) {
    let items: Vec<String> = it.map(|x| x.to_string()).collect();
    println!("{label:<20} {}", items.join(" "));
}

fn main() {
    show("0..5", 0..5);
    show("0..=5", 0..=5);
    show("(0..5).rev()", (0..5).rev());
    show("(0..10).step_by(3)", (0..10).step_by(3));
    #[allow(clippy::reversed_empty_ranges)]
    show("5..1", 5..1);
    show("'a'..='e'", 'a'..='e');
    // The quizzes:
    show("(1..=9).rev().step_by(4)", (1..=9).rev().step_by(4));
    #[allow(clippy::reversed_empty_ranges)]
    let n = (10..0).count();
    println!("10..0 runs {n} times");
}

// expect-stdout:
// 0..5                 0 1 2 3 4
// 0..=5                0 1 2 3 4 5
// (0..5).rev()         4 3 2 1 0
// (0..10).step_by(3)   0 3 6 9
// 5..1
// 'a'..='e'            a b c d e
// (1..=9).rev().step_by(4) 9 5 1
// 10..0 runs 0 times
