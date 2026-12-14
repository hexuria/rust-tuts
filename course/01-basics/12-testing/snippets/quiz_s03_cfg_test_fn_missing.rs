// Lesson section 3 quiz: outside `cargo test`, a #[cfg(test)] function does not exist
// expect-error: E0425

#[cfg(test)]
fn only_in_tests() -> u32 {
    42
}

fn main() {
    only_in_tests();
}
