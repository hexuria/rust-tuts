//! Tests for the Visitor lesson exercises.
//! `cargo test -p patterns-09-visitor` runs them against your `src/exercises.rs`;
//! add `--features solutions` to run them against `src/solutions.rs`.

mod ex1 {
    use patterns_09_visitor::exercises::ex1::*;
    use std::collections::HashMap;

    fn b(e: Expr) -> Box<Expr> {
        Box::new(e)
    }
    fn x_env(x: f64) -> HashMap<String, f64> {
        HashMap::from([("x".to_string(), x)])
    }
    /// 2 ^ (x + 1)
    fn sample() -> Expr {
        Expr::Pow(
            b(Expr::Num(2.0)),
            b(Expr::Bin(
                b(Expr::Var("x".into())),
                Op::Add,
                b(Expr::Num(1.0)),
            )),
        )
    }

    #[test]
    fn readme_example() {
        let e = sample();
        assert_eq!(show(&e), "(2 ^ (x + 1))");
        assert_eq!(eval(&e, &x_env(2.0)), Ok(8.0));
        assert_eq!(depth(&e), 3);
    }

    #[test]
    fn pow_inside_other_nodes() {
        // -(x ^ 2) * 3
        let e = Expr::Bin(
            b(Expr::Neg(b(Expr::Pow(
                b(Expr::Var("x".into())),
                b(Expr::Num(2.0)),
            )))),
            Op::Mul,
            b(Expr::Num(3.0)),
        );
        assert_eq!(show(&e), "(-(x ^ 2) * 3)");
        assert_eq!(eval(&e, &x_env(4.0)), Ok(-48.0));
        assert_eq!(depth(&e), 4);
    }

    #[test]
    fn pow_fractional_and_errors() {
        let sqrt = Expr::Pow(b(Expr::Num(9.0)), b(Expr::Num(0.5)));
        assert_eq!(eval(&sqrt, &HashMap::new()), Ok(3.0));
        let unbound = Expr::Pow(b(Expr::Var("y".into())), b(Expr::Num(2.0)));
        assert_eq!(
            eval(&unbound, &x_env(1.0)),
            Err("unbound variable y".to_string())
        );
    }

    #[test]
    fn depth_of_leaves_and_unbalanced_trees() {
        assert_eq!(depth(&Expr::Num(1.0)), 1);
        assert_eq!(depth(&Expr::Var("x".into())), 1);
        let deep_left = Expr::Bin(
            b(Expr::Neg(b(Expr::Neg(b(Expr::Num(1.0)))))),
            Op::Sub,
            b(Expr::Num(2.0)),
        );
        assert_eq!(depth(&deep_left), 4);
    }
}

mod ex2 {
    use patterns_09_visitor::exercises::ex2::*;

    fn v(s: &str) -> Expr {
        Expr::Var(s.into())
    }
    fn call(f: &str, args: Vec<Expr>) -> Expr {
        Expr::Call {
            func: f.into(),
            args,
        }
    }
    fn add(l: Expr, r: Expr) -> Expr {
        Expr::Add(Box::new(l), Box::new(r))
    }

    #[test]
    fn readme_example() {
        // f(b, debug(z, a)) + (a + b) + g(c, 1)
        let e = add(
            add(
                call("f", vec![v("b"), call("debug", vec![v("z"), v("a")])]),
                add(v("a"), v("b")),
            ),
            call("g", vec![v("c"), Expr::Num(1.0)]),
        );
        let names = free_vars(&e);
        assert_eq!(names, vec!["b", "a", "c"]);
        assert!(!names.contains(&"z"));
    }

    #[test]
    fn names_borrow_from_the_tree() {
        let e = add(v("x"), v("y"));
        let names = free_vars(&e);
        let Expr::Add(l, _) = &e else { unreachable!() };
        let Expr::Var(x) = &**l else { unreachable!() };
        // The collected &str points into the tree's String: no clone was made.
        assert!(std::ptr::eq(names[0].as_ptr(), x.as_ptr()));
    }

    #[test]
    fn duplicates_and_nested_calls() {
        // h(x, k(x, debug(y)), y)
        let e = call(
            "h",
            vec![
                v("x"),
                call("k", vec![v("x"), call("debug", vec![v("y")])]),
                v("y"),
            ],
        );
        assert_eq!(free_vars(&e), vec!["x", "y"]);
    }

    #[test]
    fn everything_under_debug_is_ignored() {
        let e = call("debug", vec![v("a"), call("f", vec![v("b")])]);
        assert!(free_vars(&e).is_empty());
        assert_eq!(free_vars(&Expr::Num(3.0)), Vec::<&str>::new());
    }
}

mod ex3 {
    use patterns_09_visitor::exercises::ex3::*;

    #[test]
    fn readme_examples() {
        let e1 = bin(
            bin(var("x"), Op::Mul, bin(num(3.0), Op::Sub, num(2.0))),
            Op::Add,
            bin(var("y"), Op::Mul, bin(num(0.0), Op::Mul, var("z"))),
        );
        assert_eq!(show(&Simplify.fold_expr(e1)), "x");

        let e2 = bin(
            bin(var("x"), Op::Add, num(0.0)),
            Op::Mul,
            bin(num(2.0), Op::Add, num(2.0)),
        );
        assert_eq!(Simplify.fold_expr(e2), bin(var("x"), Op::Mul, num(4.0)));
    }

    #[test]
    fn identities_on_both_sides() {
        assert_eq!(
            Simplify.fold_expr(bin(num(1.0), Op::Mul, var("a"))),
            var("a")
        );
        assert_eq!(
            Simplify.fold_expr(bin(var("a"), Op::Mul, num(1.0))),
            var("a")
        );
        assert_eq!(
            Simplify.fold_expr(bin(num(0.0), Op::Add, var("a"))),
            var("a")
        );
        assert_eq!(
            Simplify.fold_expr(bin(var("a"), Op::Add, num(0.0))),
            var("a")
        );
        assert_eq!(
            Simplify.fold_expr(bin(num(0.0), Op::Mul, var("a"))),
            num(0.0)
        );
        assert_eq!(
            Simplify.fold_expr(bin(var("a"), Op::Mul, num(0.0))),
            num(0.0)
        );
    }

    #[test]
    fn constant_folding_all_ops() {
        let e = bin(
            bin(num(8.0), Op::Div, num(2.0)),
            Op::Sub,
            bin(num(1.5), Op::Mul, num(2.0)),
        );
        assert_eq!(Simplify.fold_expr(e), num(1.0));
    }

    #[test]
    fn rules_apply_after_children_fold() {
        // (a * (2 - 1)) + (b * (3 - 3)) -> a
        let e = bin(
            bin(var("a"), Op::Mul, bin(num(2.0), Op::Sub, num(1.0))),
            Op::Add,
            bin(var("b"), Op::Mul, bin(num(3.0), Op::Sub, num(3.0))),
        );
        assert_eq!(Simplify.fold_expr(e), var("a"));
    }

    #[test]
    fn other_trees_come_back_unchanged() {
        let e3 = bin(var("a"), Op::Div, var("b"));
        assert_eq!(Simplify.fold_expr(e3.clone()), e3);
        // Sub and Div have no identity rules here.
        let e4 = bin(var("a"), Op::Sub, num(0.0));
        assert_eq!(Simplify.fold_expr(e4.clone()), e4);
        let e5 = bin(var("a"), Op::Div, num(1.0));
        assert_eq!(Simplify.fold_expr(e5.clone()), e5);
    }
}

mod ex4 {
    use patterns_09_visitor::exercises::ex4::*;

    fn b(e: Expr) -> Box<Expr> {
        Box::new(e)
    }
    /// (-3 * (1 + --2)), 7 nodes
    fn small() -> Expr {
        Expr::Bin(
            b(Expr::Neg(b(Expr::Num(3)))),
            Op::Mul,
            b(Expr::Bin(
                b(Expr::Num(1)),
                Op::Add,
                b(Expr::Neg(b(Expr::Num(-2)))),
            )),
        )
    }
    /// 100 000 rounds of `e = (-e + 1)`: depth 200 001, 300 001 nodes.
    fn deep() -> Expr {
        let mut e = Expr::Num(7);
        for _ in 0..100_000 {
            e = Expr::Bin(b(Expr::Neg(b(e))), Op::Add, b(Expr::Num(1)));
        }
        e
    }

    #[test]
    fn show_iter_matches_show_on_small_trees() {
        let s = small();
        assert_eq!(show_iter(&s), show(&s));
        assert_eq!(show_iter(&s), "(-3 * (1 + --2))");
        assert_eq!(show_iter(&Expr::Num(5)), "5");
    }

    #[test]
    fn show_iter_on_a_deep_tree() {
        // Fails fast (todo! panic) on an unfinished stub before building the deep tree.
        assert_eq!(show_iter(&small()), show(&small()));
        let tree = Tree(deep());
        let s = show_iter(&tree.0);
        // each level adds "(" "-" " + 1)" = 7 chars around the inner text "7"
        assert_eq!(s.len(), 1 + 7 * 100_000);
        assert!(s.starts_with("(-(-(-") && s.ends_with(" + 1) + 1)"));
        assert!(s.contains("(-7 + 1)"));
    }

    #[test]
    fn dismantle_counts_nodes() {
        assert_eq!(dismantle(small()), 7);
        assert_eq!(dismantle(Expr::Num(0)), 1);
    }

    #[test]
    fn dropping_a_deep_tree_does_not_overflow() {
        // Fails fast on an unfinished stub. A recursive implementation aborts the test
        // binary with a stack overflow here (test threads get a 2 MiB stack by default).
        assert_eq!(dismantle(small()), 7);
        assert_eq!(dismantle(deep()), 300_001);
        let tree = Tree(deep());
        drop(tree);
    }
}
