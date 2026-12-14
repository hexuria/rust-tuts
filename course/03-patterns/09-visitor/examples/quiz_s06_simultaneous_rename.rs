// Lesson section 06: Mutable visitors: VisitMut (quiz)

use std::collections::HashMap;
enum Expr { Var(String), Add(Box<Expr>, Box<Expr>) }
fn show(e: &Expr) -> String {
    match e {
        Expr::Var(s) => s.clone(),
        Expr::Add(l, r) => format!("({} + {})", show(l), show(r)),
    }
}
trait VisitMut {
    fn visit_expr_mut(&mut self, e: &mut Expr) { walk_expr_mut(self, e) }
    fn visit_var_mut(&mut self, _name: &mut String) {}
}
fn walk_expr_mut<V: VisitMut + ?Sized>(v: &mut V, e: &mut Expr) {
    match e {
        Expr::Var(name) => v.visit_var_mut(name),
        Expr::Add(l, r) => { v.visit_expr_mut(l); v.visit_expr_mut(r); }
    }
}
struct Rename<'m> { map: &'m HashMap<&'m str, &'m str>, count: usize }
impl VisitMut for Rename<'_> {
    fn visit_var_mut(&mut self, name: &mut String) {
        if let Some(new) = self.map.get(name.as_str()) {
            *name = new.to_string();
            self.count += 1;
        }
    }
}

fn main() {
    let v = |s: &str| Box::new(Expr::Var(s.into()));
    let mut e = Expr::Add(v("x"), v("a"));
    let map = HashMap::from([("x", "a"), ("a", "b")]);
    let mut r = Rename { map: &map, count: 0 };
    r.visit_expr_mut(&mut e);
    println!("{} {}", show(&e), r.count);
}

// expect-stdout:
// (a + b) 2
