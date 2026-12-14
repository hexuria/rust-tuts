// Lesson section 01: Extension traits: the trait must be in scope (quiz)
// expect-error: E0599

trait StrExt {
    fn shout(&self) -> String;
}

impl StrExt for &str {
    fn shout(&self) -> String {
        self.to_uppercase()
    }
}

fn main() {
    println!("{}", "hi".shout());
    let owned = String::from("yo");
    println!("{}", owned.shout());
}
