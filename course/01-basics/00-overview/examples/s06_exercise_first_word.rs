// Overview section 6: Borrowing and references (exercise solution, plus a main that calls it)

fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}
// The returned &str borrows from s, so it can't outlive it.

fn main() {
    println!("[{}] [{}] [{}]", first_word("hello world"), first_word("solo"), first_word(""));   // [hello] [solo] []
}

// expect-stdout:
// [hello] [solo] []
