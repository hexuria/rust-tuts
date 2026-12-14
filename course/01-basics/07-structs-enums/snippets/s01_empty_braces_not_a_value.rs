// Lesson section 1 pitfall: `struct Empty {}` defines no value named `Empty`
// expect-error: E0423

struct Empty {}

fn main() {
    let _e = Empty;
}
