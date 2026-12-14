// Lesson section 03: Method resolution and name conflicts: the future-std hazard (quiz)
// expect-warning: trait `StrExt` is never used
// Same program as examples/quiz_s03_new_inherent_std_method.rs; this file checks the warning.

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
