// Lesson section 4: Invariants: parse, don't validate
// expect-error: E0603

mod email {
    pub struct Email(String);
}

fn main() {
    let _forged = email::Email(String::from("not an email"));
}
