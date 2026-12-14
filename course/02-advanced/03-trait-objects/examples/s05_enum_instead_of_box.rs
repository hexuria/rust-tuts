// Lesson section 5: impl Trait or Box<dyn Trait>

use std::fmt;

enum Label {
    Text(String),
    Code(u32),
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Label::Text(s) => write!(f, "{s}"),
            Label::Code(n) => write!(f, "{n}"),
        }
    }
}

fn label(verbose: bool) -> Label {
    if verbose { Label::Text("a long label".into()) } else { Label::Code(42) }
}

fn main() {
    assert_eq!(label(true).to_string(), "a long label");
    assert_eq!(label(false).to_string(), "42");
    assert_eq!(std::mem::size_of::<Label>(), 24);
    println!("{}", std::mem::size_of::<Label>());
}

// expect-stdout:
// 24
