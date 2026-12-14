// Lesson section 02: In Rust: usually just an enum and a match

#![allow(dead_code)]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, Op, Box<Expr>),
}

impl Op {
    fn apply(self, l: f64, r: f64) -> f64 {
        match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r }
    }
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}

// Small constructors keep test trees readable.
fn num(n: f64) -> Expr { Expr::Num(n) }
fn var(s: &str) -> Expr { Expr::Var(s.to_string()) }
fn neg(e: Expr) -> Expr { Expr::Neg(Box::new(e)) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }

// Operation 1
fn eval(e: &Expr, env: &HashMap<String, f64>) -> Result<f64, String> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(name) => *env.get(name).ok_or_else(|| format!("unbound variable {name}"))?,
        Expr::Neg(inner) => -eval(inner, env)?,
        Expr::Bin(l, op, r) => op.apply(eval(l, env)?, eval(r, env)?),
    })
}

// Operation 2
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => format!("-{}", show(inner)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}

// Operation 3: written later, somewhere else, without touching Expr.
fn count_nodes(e: &Expr) -> usize {
    match e {
        Expr::Num(_) | Expr::Var(_) => 1,
        Expr::Neg(inner) => 1 + count_nodes(inner),
        Expr::Bin(l, _, r) => 1 + count_nodes(l) + count_nodes(r),
    }
}

fn main() {
    let e = bin(var("x"), Op::Mul, bin(num(2.0), Op::Add, num(0.5)));
    let env = HashMap::from([("x".to_string(), 4.0)]);
    println!("{}", show(&e));                       // (x * (2 + 0.5))
    println!("{:?}", eval(&e, &env));               // Ok(10.0)
    println!("{:?}", eval(&var("y"), &env));        // Err("unbound variable y")
    println!("{}", count_nodes(&e));                // 5
    println!("{}", e == bin(var("x"), Op::Mul, bin(num(2.0), Op::Add, num(0.5)))); // true
}

// expect-stdout:
// (x * (2 + 0.5))
// Ok(10.0)
// Err("unbound variable y")
// 5
// true
