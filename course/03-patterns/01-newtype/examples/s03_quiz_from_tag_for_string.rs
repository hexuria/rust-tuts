// Lesson section 3: Getting around the orphan rule

struct Tag(&'static str);

impl From<Tag> for String {
    fn from(t: Tag) -> String {
        format!("#{}", t.0)
    }
}

fn main() {
    let s: String = Tag("rust").into();
    println!("{s}");
}

// expect-stdout:
// #rust
