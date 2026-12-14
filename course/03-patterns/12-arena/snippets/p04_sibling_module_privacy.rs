// Primer: Before the exercises
// expect-error: E0616
mod list {
    pub struct List {
        len: usize, // private: visible in `list` and its child modules only
    }

    impl List {
        pub fn new() -> Self {
            List { len: 0 }
        }
    }
}

mod list_ops {
    use super::list::List;

    // A second impl block for the same type is fine in the same crate,
    // but this module is a sibling of `list`, not a child.
    impl List {
        pub fn push(&mut self) {
            self.len += 1;
        }
    }
}

fn main() {
    let mut l = list::List::new();
    l.push();
}
