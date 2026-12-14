//! Tests for the Strategy exercises. They fail (todo panic) on the stubs and
//! pass on the reference solutions:
//! `cargo test -p patterns-05-strategy` / `cargo test -p patterns-05-strategy --features solutions`.

use patterns_05_strategy::exercises::*;

// Exercise 1

#[test]
fn ex1_flat_ignores_everything() {
    assert_eq!(shipping::Shipping::Flat(499).cost(10_000, 5_000), 499);
    assert_eq!(shipping::Shipping::Flat(0).cost(0, 0), 0);
}

#[test]
fn ex1_per_started_kilogram() {
    let s = shipping::Shipping::PerKg(200);
    assert_eq!(s.cost(0, 2_500), 600);
    assert_eq!(s.cost(0, 2_000), 400);
    assert_eq!(s.cost(0, 1), 200);
    assert_eq!(s.cost(0, 0), 0);
}

#[test]
fn ex1_free_over_threshold() {
    let free = shipping::Shipping::FreeOver {
        threshold: 5_000,
        otherwise: 699,
    };
    assert_eq!(free.cost(5_000, 100), 0);
    assert_eq!(free.cost(4_999, 100), 699);
    assert_ne!(free, shipping::Shipping::Flat(699)); // plain data: comparable
}

// Exercise 2

#[test]
fn ex2_fixed_and_linear() {
    assert_eq!(backoff::delays(backoff::fixed(50), 3), [50, 50, 50]);
    assert_eq!(
        backoff::delays(backoff::linear(100), 4),
        [100, 200, 300, 400]
    );
    assert!(backoff::delays(backoff::fixed(1), 0).is_empty());
}

#[test]
fn ex2_capped_decorates_any_strategy() {
    let c = backoff::capped(backoff::linear(100), 250);
    assert_eq!(backoff::delays(c, 4), [100, 200, 250, 250]);
    let c = backoff::capped(|n| 10 * u64::from(n), 15);
    assert_eq!(backoff::delays(c, 3), [0, 10, 15]);
}

#[test]
fn ex2_policies_in_one_vec() {
    let policies = backoff::policies();
    let names: Vec<&str> = policies.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, ["fixed", "capped"]);
    let third: Vec<u64> = policies.iter().map(|(_, p)| p(2)).collect();
    assert_eq!(third, [50, 250]);
}

// Exercise 3

#[test]
fn ex3_chain_applies_in_order() {
    let c = chain::Chain(vec![
        Box::new(chain::Percent(10)),
        Box::new(chain::Flat(100)),
    ]);
    assert_eq!(c.apply(2000), 1700);
    let reversed = chain::Chain(vec![
        Box::new(chain::Flat(100)),
        Box::new(chain::Percent(10)),
    ]);
    assert_eq!(reversed.apply(2000), 1710);
    assert_eq!(chain::Chain(Vec::new()).apply(5), 5);
}

#[test]
fn ex3_clone_is_independent() {
    let base = chain::Chain(vec![
        Box::new(chain::Percent(10)),
        Box::new(chain::Flat(100)),
    ]);
    let mut vip = base.clone();
    vip.0.push(Box::new(chain::Percent(50)));
    assert_eq!(base.apply(2000), 1700);
    assert_eq!(vip.apply(2000), 850);
    assert_eq!(base.0.len(), 2);
}

// A strategy written outside the module: deriving Clone must be enough.
#[derive(Clone)]
struct Double;
impl chain::Discount for Double {
    fn apply(&self, c: u64) -> u64 {
        c * 2
    }
}

#[test]
fn ex3_user_strategy_only_needs_derive_clone() {
    let a = chain::Chain(vec![Box::new(Double), Box::new(chain::Flat(1))]);
    let b = a.clone();
    assert_eq!(b.apply(10), 19);
}

// Exercise 4

fn sample_rules() -> Vec<rule::Rule> {
    let threshold = 5_000;
    vec![
        rule::Rule::None,
        rule::Rule::Percent(20),
        rule::Rule::custom("bulk", move |c| if c >= threshold { c - 1_000 } else { c }),
    ]
}

#[test]
fn ex4_apply() {
    let rules = sample_rules();
    let totals: Vec<u64> = rules.iter().map(|r| r.apply(6_000)).collect();
    assert_eq!(totals, [6_000, 4_800, 5_000]);
    assert_eq!(rules[2].apply(4_000), 4_000);
}

#[test]
fn ex4_debug() {
    assert_eq!(
        format!("{:?}", sample_rules()),
        "[None, Percent(20), Custom(bulk)]"
    );
}

#[test]
fn ex4_parallel() {
    assert_eq!(
        rule::apply_parallel(&sample_rules(), 6_000),
        [6_000, 4_800, 5_000]
    );
    assert!(rule::apply_parallel(&[], 1).is_empty());
}

#[test]
fn ex4_clone_shares_the_closure() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let r = rule::Rule::custom("count", move |c| {
        counter.fetch_add(1, Ordering::SeqCst);
        c
    });
    let copy = r.clone();
    assert_eq!(copy.apply(7), 7);
    assert_eq!(r.apply(8), 8);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(format!("{copy:?}"), "Custom(count)");
}

#[test]
fn ex4_rule_is_shareable_across_threads() {
    fn assert_traits<T: Clone + Send + Sync + 'static>() {}
    assert_traits::<rule::Rule>();
    // And the check above is not the whole test: behaviour too.
    assert_eq!(rule::Rule::Percent(50).apply(10), 5);
}
