// Lesson section 04: A Visitor trait for Rust: borrowing from the tree, the 'ast lifetime
// expect-error

trait Visitor {
    fn visit_var(&mut self, name: &str);
}

struct Names<'a> { names: Vec<&'a str> }

impl<'a> Visitor for Names<'a> {
    fn visit_var(&mut self, name: &str) {
        self.names.push(name);
    }
}

fn main() {}
