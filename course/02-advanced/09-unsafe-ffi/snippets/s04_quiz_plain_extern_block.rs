// Lesson section 4: unsafe extern blocks (quiz: plain `extern` on edition 2024)
// expect-error

extern "C" {
    fn abs(x: i32) -> i32;
}

fn main() {
    println!("{}", unsafe { abs(-3) });
}
