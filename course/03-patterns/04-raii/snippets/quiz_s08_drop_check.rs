// Lesson section 8: The limits of Drop
// expect-error: E0597

struct Hold<'a>(&'a String);

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}

fn main() {
    let h;
    let s = String::from("hi");
    h = Hold(&s);
}
