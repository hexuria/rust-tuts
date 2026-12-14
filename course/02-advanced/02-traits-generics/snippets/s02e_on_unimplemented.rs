// Lesson section 2: Trait bounds and where clauses
// expect-error: E0277

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot speak",
    label = "this value has no voice",
    note = "implement `Speak` for `{Self}`"
)]
trait Speak {
    fn speak(&self) -> String;
}

fn talk<T: Speak>(t: T) -> String {
    t.speak()
}

fn main() {
    talk(5u8); // error[E0277]: `u8` cannot speak
}
