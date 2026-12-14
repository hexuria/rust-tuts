// Lesson section 08: Choosing, non_exhaustive, and deep trees: explicit stack eval and teardown

#![allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Mul }

enum Expr { Num(f64), Neg(Box<Expr>), Bin(Box<Expr>, Op, Box<Expr>) }

enum Work<'a> { Visit(&'a Expr), Negate, Apply(Op) }

fn eval_iter(root: &Expr) -> f64 {
    let mut work = vec![Work::Visit(root)];
    let mut vals: Vec<f64> = Vec::new();
    while let Some(w) = work.pop() {
        match w {
            Work::Visit(Expr::Num(n)) => vals.push(*n),
            Work::Visit(Expr::Neg(inner)) => {
                work.push(Work::Negate);      // runs after the child
                work.push(Work::Visit(inner));
            }
            Work::Visit(Expr::Bin(l, op, r)) => {
                work.push(Work::Apply(*op));  // runs last
                work.push(Work::Visit(r));    // runs second
                work.push(Work::Visit(l));    // runs first
            }
            Work::Negate => {
                let v = vals.pop().unwrap();
                vals.push(-v);
            }
            Work::Apply(op) => {
                let r = vals.pop().unwrap();
                let l = vals.pop().unwrap();
                vals.push(match op { Op::Add => l + r, Op::Mul => l * r });
            }
        }
    }
    vals.pop().unwrap()
}

// Drop without recursion: detach children onto a heap stack first.
fn dismantle(root: Expr) {
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Num(_) => {}
            Expr::Neg(inner) => stack.push(*inner),
            Expr::Bin(l, _, r) => {
                stack.push(*l);
                stack.push(*r);
            }
        } // the node itself is dropped here, childless
    }
}

fn main() {
    let mut e = Expr::Num(1.0);
    for i in 0..1_000_000 {
        e = if i % 2 == 0 {
            Expr::Neg(Box::new(e))
        } else {
            Expr::Bin(Box::new(e), Op::Add, Box::new(Expr::Num(1.0)))
        };
    }
    println!("{}", eval_iter(&e)); // 1
    dismantle(e);
    println!("done");
}

// expect-stdout:
// 1
// done
