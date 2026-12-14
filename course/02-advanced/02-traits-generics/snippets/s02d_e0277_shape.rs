// Lesson section 2: Trait bounds and where clauses
// expect-error: E0277

trait Speak {
    fn speak(&self) -> String;
}

fn talk<T: Speak>(t: T) -> String {
    t.speak()
}

fn main() {
    talk(5);
}
