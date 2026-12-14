// Lesson section 9 quiz: collect into a String

fn main() {
    let s: String = ["a", "b", "c"].iter().rev().map(|x| x.to_uppercase()).collect();
    println!("{s}");
}

// expect-stdout:
// CBA
