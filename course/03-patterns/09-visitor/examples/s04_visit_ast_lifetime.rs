// Lesson section 04: A Visitor trait for Rust: borrowing from the tree, the 'ast lifetime

#![allow(dead_code)]
enum Expr {
    Num(f64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
}

trait Visit<'ast> {
    fn visit_expr(&mut self, e: &'ast Expr) { walk_expr(self, e) }
    fn visit_var(&mut self, _name: &'ast str) {}
}

fn walk_expr<'ast, V: Visit<'ast> + ?Sized>(v: &mut V, e: &'ast Expr) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(name) => v.visit_var(name),
        Expr::Add(l, r) => {
            v.visit_expr(l);
            v.visit_expr(r);
        }
    }
}

struct Names<'ast> { names: Vec<&'ast str> }

impl<'ast> Visit<'ast> for Names<'ast> {
    fn visit_var(&mut self, name: &'ast str) {
        self.names.push(name); // borrowed from the tree, no clone
    }
}

fn main() {
    let v = |s: &str| Box::new(Expr::Var(s.into()));
    let e = Expr::Add(v("a"), Box::new(Expr::Add(Box::new(Expr::Num(1.0)), v("b"))));
    let mut n = Names { names: vec![] };
    n.visit_expr(&e);
    println!("{:?}", n.names); // ["a", "b"]
}

// expect-stdout:
// ["a", "b"]
