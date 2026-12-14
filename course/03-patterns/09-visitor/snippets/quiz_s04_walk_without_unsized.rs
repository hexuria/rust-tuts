// Lesson section 04: A Visitor trait for Rust: why the walk functions say ?Sized (quiz)
// expect-error: E0277

trait Visitor {
    fn visit_num(&mut self, _n: f64) {}
    fn visit_list(&mut self, xs: &[f64]) { walk_list(self, xs) }
}

fn walk_list<V: Visitor>(v: &mut V, xs: &[f64]) {
    for x in xs {
        v.visit_num(*x);
    }
}

fn main() {}
