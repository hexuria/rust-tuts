// Lesson section 3: Associated types versus generic parameters (quiz)
// expect-error: E0119

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { None }
}

impl Iterator for Countdown {
    type Item = String;
    fn next(&mut self) -> Option<String> { None }
}

fn main() {}
