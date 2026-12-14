// Lesson section 8: panic! with a formatted message
// Panics with: invariant broken: 3 items, expected 4
// expect: panic

fn main() {
    panic!("invariant broken: {} items, expected {}", 3, 4);
}
