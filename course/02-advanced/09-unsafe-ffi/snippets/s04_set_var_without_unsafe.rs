// Lesson section 4: std::env::set_var and remove_var are unsafe (no block on edition 2024)
// expect-error: E0133

fn main() {
    std::env::set_var("MODE", "fast");
    std::env::remove_var("MODE");
}
