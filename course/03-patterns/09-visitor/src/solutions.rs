//! Reference solutions for the Visitor lesson exercises.
//! Same public API as `exercises.rs`; enable with `--features solutions`.

/// Exercise 1: add a variant and let the compiler guide you.
pub mod ex1 {
    use std::collections::HashMap;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Op {
        Add,
        Sub,
        Mul,
        Div,
    }

    impl Op {
        pub fn apply(self, l: f64, r: f64) -> f64 {
            match self {
                Op::Add => l + r,
                Op::Sub => l - r,
                Op::Mul => l * r,
                Op::Div => l / r,
            }
        }
        pub fn symbol(self) -> &'static str {
            match self {
                Op::Add => "+",
                Op::Sub => "-",
                Op::Mul => "*",
                Op::Div => "/",
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum Expr {
        Num(f64),
        Var(String),
        Neg(Box<Expr>),
        Bin(Box<Expr>, Op, Box<Expr>),
        /// New variant: `base ^ exponent`.
        Pow(Box<Expr>, Box<Expr>),
    }

    /// Evaluate `e`. `Pow` uses `f64::powf`. An unknown variable gives
    /// `Err("unbound variable <name>")`.
    pub fn eval(e: &Expr, env: &HashMap<String, f64>) -> Result<f64, String> {
        Ok(match e {
            Expr::Num(n) => *n,
            Expr::Var(name) => *env
                .get(name)
                .ok_or_else(|| format!("unbound variable {name}"))?,
            Expr::Neg(inner) => -eval(inner, env)?,
            Expr::Bin(l, op, r) => op.apply(eval(l, env)?, eval(r, env)?),
            Expr::Pow(b, x) => eval(b, env)?.powf(eval(x, env)?),
        })
    }

    /// Fully parenthesised text; `Pow` shows as `(a ^ b)`.
    pub fn show(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.to_string(),
            Expr::Var(name) => name.clone(),
            Expr::Neg(inner) => format!("-{}", show(inner)),
            Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
            Expr::Pow(b, x) => format!("({} ^ {})", show(b), show(x)),
        }
    }

    /// Depth of the tree; a leaf has depth 1.
    pub fn depth(e: &Expr) -> usize {
        match e {
            Expr::Num(_) | Expr::Var(_) => 1,
            Expr::Neg(inner) => 1 + depth(inner),
            Expr::Bin(l, _, r) | Expr::Pow(l, r) => 1 + depth(l).max(depth(r)),
        }
    }
}

/// Exercise 2: a pruning visitor that borrows from the tree.
pub mod ex2 {
    pub enum Expr {
        Num(f64),
        Var(String),
        Add(Box<Expr>, Box<Expr>),
        Call { func: String, args: Vec<Expr> },
    }

    pub trait Visit<'ast> {
        fn visit_expr(&mut self, e: &'ast Expr) {
            walk_expr(self, e)
        }
        fn visit_num(&mut self, _n: f64) {}
        fn visit_var(&mut self, _name: &'ast str) {}
        fn visit_call(&mut self, func: &'ast str, args: &'ast [Expr]) {
            walk_call(self, func, args)
        }
    }

    pub fn walk_expr<'ast, V: Visit<'ast> + ?Sized>(v: &mut V, e: &'ast Expr) {
        match e {
            Expr::Num(n) => v.visit_num(*n),
            Expr::Var(name) => v.visit_var(name),
            Expr::Add(l, r) => {
                v.visit_expr(l);
                v.visit_expr(r);
            }
            Expr::Call { func, args } => v.visit_call(func, args),
        }
    }

    pub fn walk_call<'ast, V: Visit<'ast> + ?Sized>(
        v: &mut V,
        _func: &'ast str,
        args: &'ast [Expr],
    ) {
        for a in args {
            v.visit_expr(a);
        }
    }

    /// Collects distinct variable names in first-occurrence order, borrowed from the
    /// tree, ignoring everything inside calls to `debug(...)`.
    #[derive(Default)]
    pub struct FreeVars<'ast> {
        pub names: Vec<&'ast str>,
    }

    impl<'ast> Visit<'ast> for FreeVars<'ast> {
        fn visit_var(&mut self, name: &'ast str) {
            if !self.names.contains(&name) {
                self.names.push(name);
            }
        }
        fn visit_call(&mut self, func: &'ast str, args: &'ast [Expr]) {
            if func == "debug" {
                return; // prune: don't walk the arguments
            }
            walk_call(self, func, args);
        }
    }

    /// Runs `FreeVars` over `e`.
    pub fn free_vars(e: &Expr) -> Vec<&str> {
        let mut fv = FreeVars::default();
        fv.visit_expr(e);
        fv.names
    }
}

/// Exercise 3: an algebraic simplifier as a Fold.
pub mod ex3 {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Op {
        Add,
        Sub,
        Mul,
        Div,
    }

    impl Op {
        pub fn apply(self, l: f64, r: f64) -> f64 {
            match self {
                Op::Add => l + r,
                Op::Sub => l - r,
                Op::Mul => l * r,
                Op::Div => l / r,
            }
        }
        pub fn symbol(self) -> &'static str {
            match self {
                Op::Add => "+",
                Op::Sub => "-",
                Op::Mul => "*",
                Op::Div => "/",
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum Expr {
        Num(f64),
        Var(String),
        Bin(Box<Expr>, Op, Box<Expr>),
    }

    pub fn show(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.to_string(),
            Expr::Var(s) => s.clone(),
            Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
        }
    }
    pub fn num(n: f64) -> Expr {
        Expr::Num(n)
    }
    pub fn var(s: &str) -> Expr {
        Expr::Var(s.into())
    }
    pub fn bin(l: Expr, op: Op, r: Expr) -> Expr {
        Expr::Bin(Box::new(l), op, Box::new(r))
    }

    pub trait Fold {
        fn fold_expr(&mut self, e: Expr) -> Expr {
            fold_expr(self, e)
        }
        fn fold_var(&mut self, name: String) -> Expr {
            Expr::Var(name)
        }
        fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
            fold_bin(self, l, op, r)
        }
    }

    pub fn fold_expr<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
        match e {
            Expr::Num(n) => Expr::Num(n),
            Expr::Var(name) => f.fold_var(name),
            Expr::Bin(l, op, r) => f.fold_bin(*l, op, *r),
        }
    }

    pub fn fold_bin<F: Fold + ?Sized>(f: &mut F, l: Expr, op: Op, r: Expr) -> Expr {
        bin(f.fold_expr(l), op, f.fold_expr(r))
    }

    /// Bottom-up: constant folding, `e * 1` and `1 * e` to `e`, `e + 0` and `0 + e`
    /// to `e`, `e * 0` and `0 * e` to `0`.
    pub struct Simplify;

    impl Fold for Simplify {
        fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
            let l = self.fold_expr(l);
            let r = self.fold_expr(r);
            match (op, l, r) {
                (op, Expr::Num(a), Expr::Num(b)) => Expr::Num(op.apply(a, b)),
                (Op::Mul, e, Expr::Num(1.0)) | (Op::Mul, Expr::Num(1.0), e) => e,
                (Op::Add, e, Expr::Num(0.0)) | (Op::Add, Expr::Num(0.0), e) => e,
                (Op::Mul, _, Expr::Num(0.0)) | (Op::Mul, Expr::Num(0.0), _) => Expr::Num(0.0),
                (op, l, r) => bin(l, op, r),
            }
        }
    }
}

/// Exercise 4: iterative printing and teardown for deep trees.
pub mod ex4 {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Op {
        Add,
        Mul,
    }

    impl Op {
        pub fn text(self) -> &'static str {
            match self {
                Op::Add => " + ",
                Op::Mul => " * ",
            }
        }
    }

    pub enum Expr {
        Num(i64),
        Neg(Box<Expr>),
        Bin(Box<Expr>, Op, Box<Expr>),
    }

    /// The recursive printer (given). Overflows the stack on very deep trees.
    pub fn show(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.to_string(),
            Expr::Neg(i) => format!("-{}", show(i)),
            Expr::Bin(l, op, r) => format!("({}{}{})", show(l), op.text(), show(r)),
        }
    }

    enum Work<'a> {
        Text(&'static str),
        Visit(&'a Expr),
    }

    /// Same output as `show`, using an explicit stack instead of recursion.
    pub fn show_iter(root: &Expr) -> String {
        let mut out = String::new();
        let mut work = vec![Work::Visit(root)];
        while let Some(w) = work.pop() {
            match w {
                Work::Text(t) => out.push_str(t),
                Work::Visit(Expr::Num(n)) => out.push_str(&n.to_string()),
                Work::Visit(Expr::Neg(inner)) => {
                    work.push(Work::Visit(inner));
                    work.push(Work::Text("-"));
                }
                Work::Visit(Expr::Bin(l, op, r)) => {
                    work.push(Work::Text(")"));
                    work.push(Work::Visit(r));
                    work.push(Work::Text(op.text()));
                    work.push(Work::Visit(l));
                    work.push(Work::Text("("));
                }
            }
        }
        out
    }

    /// Frees the tree without recursion and returns how many nodes it freed.
    pub fn dismantle(root: Expr) -> usize {
        let mut freed = 0;
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            match e {
                Expr::Num(_) => {}
                Expr::Neg(inner) => stack.push(*inner),
                Expr::Bin(l, _, r) => {
                    stack.push(*l);
                    stack.push(*r);
                }
            }
            freed += 1; // `e` is dropped here with no boxed children left
        }
        freed
    }

    /// Owns a root and drops it with `dismantle` (given).
    pub struct Tree(pub Expr);

    impl Drop for Tree {
        fn drop(&mut self) {
            dismantle(std::mem::replace(&mut self.0, Expr::Num(0)));
        }
    }
}
