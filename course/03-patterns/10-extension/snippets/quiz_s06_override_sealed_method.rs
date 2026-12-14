// Lesson section 06: Partially sealed traits and sealed methods (quiz)
// expect-error: E0603

mod storage {
    mod private {
        pub struct Token;
    }
    pub trait Backend {
        fn name(&self) -> String;
        fn audit_line(&self, key: &str, _: private::Token) -> String {
            format!("[{}] get {key}", self.name())
        }
    }
}

struct Quiet;

impl storage::Backend for Quiet {
    fn name(&self) -> String {
        "quiet".into()
    }
    fn audit_line(&self, _key: &str, _: storage::private::Token) -> String {
        String::new()
    }
}

fn main() {}
