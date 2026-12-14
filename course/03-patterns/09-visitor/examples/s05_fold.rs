// Lesson section 05: Visitors that return values, and Fold: Fold

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }
impl Op {
    fn apply(self, l: f64, r: f64) -> f64 {
        match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r }
    }
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr { Num(f64), Var(String), Bin(Box<Expr>, Op, Box<Expr>) }

fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(s) => s.clone(),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}
fn num(n: f64) -> Expr { Expr::Num(n) }
fn var(s: &str) -> Expr { Expr::Var(s.into()) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }

trait Fold {
    fn fold_expr(&mut self, e: Expr) -> Expr { fold_expr(self, e) }
    fn fold_var(&mut self, name: String) -> Expr { Expr::Var(name) }
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr { fold_bin(self, l, op, r) }
}

fn fold_expr<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
    match e {
        Expr::Num(n) => Expr::Num(n),
        Expr::Var(name) => f.fold_var(name),
        Expr::Bin(l, op, r) => f.fold_bin(*l, op, *r), // move out of the boxes
    }
}
fn fold_bin<F: Fold + ?Sized>(f: &mut F, l: Expr, op: Op, r: Expr) -> Expr {
    bin(f.fold_expr(l), op, f.fold_expr(r))
}

// Replace one variable by a number.
struct Subst<'a> { name: &'a str, value: f64 }
impl Fold for Subst<'_> {
    fn fold_var(&mut self, name: String) -> Expr {
        if name == self.name { Expr::Num(self.value) } else { Expr::Var(name) }
    }
}

// Bottom-up constant folding: fold the children first, then look at them.
struct ConstFold;
impl Fold for ConstFold {
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        let l = self.fold_expr(l);
        let r = self.fold_expr(r);
        match (l, r) {
            (Expr::Num(a), Expr::Num(b)) => Expr::Num(op.apply(a, b)),
            (l, r) => bin(l, op, r),
        }
    }
}

fn main() {
    // (1 + 2) * (x - 8 / 2)
    let e = bin(bin(num(1.0), Op::Add, num(2.0)), Op::Mul,
                bin(var("x"), Op::Sub, bin(num(8.0), Op::Div, num(2.0))));
    let partial = ConstFold.fold_expr(e.clone());
    println!("{}", show(&partial)); // (3 * (x - 4))

    let full = ConstFold.fold_expr(Subst { name: "x", value: 5.0 }.fold_expr(e));
    println!("{}", show(&full));    // 3
}

// expect-stdout:
// (3 * (x - 4))
// 3
