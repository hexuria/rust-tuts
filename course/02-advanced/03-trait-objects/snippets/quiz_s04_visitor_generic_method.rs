// Lesson section 4: Dyn compatibility
// expect-error: E0038

trait Visitor {
    fn visit<T: std::fmt::Debug>(&self, item: T);
}

fn run(v: &dyn Visitor) {
    v.visit(1);
}
