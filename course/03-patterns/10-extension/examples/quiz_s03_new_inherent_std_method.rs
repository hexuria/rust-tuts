// Lesson section 03: Method resolution and name conflicts: the future-std hazard (quiz)

trait StrExt {
    fn trim_ascii(&self) -> String;
}

impl StrExt for str {
    fn trim_ascii(&self) -> String {
        format!("[{}]", self.trim())
    }
}

fn main() {
    println!("{:?}", "  hi  ".trim_ascii());
}

// expect-stdout:
// "hi"
