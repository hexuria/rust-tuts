// Lesson section 6: Function pointers: the humble strategy

fn none(c: u64) -> u64 { c }
fn staff(c: u64) -> u64 { c - c * 30 / 100 }
fn student(c: u64) -> u64 { c - c / 10 }

// A const table of strategies: no allocation, no lazy initialization.
const RULES: &[(&str, fn(u64) -> u64)] = &[
    ("none", none),
    ("staff", staff),
    ("student", student),
    ("loyal", |c| c.saturating_sub(500)), // non-capturing closure coerces
];

fn lookup(name: &str) -> fn(u64) -> u64 {
    RULES.iter().find(|(n, _)| *n == name).map(|&(_, f)| f).unwrap_or(none)
}

#[derive(Clone, Copy)]
struct Price {
    base: u64,
    rule: fn(u64) -> u64, // no type parameter, still Copy
}

fn main() {
    for who in ["staff", "loyal", "nobody"] {
        let p = Price { base: 2000, rule: lookup(who) };
        println!("{who}: {}", (p.rule)(p.base));
    }
    // fn items and fn pointers implement the Fn traits, so they fit closure APIs:
    let totals: Vec<u64> = vec![1000, 2000].into_iter().map(student).collect();
    println!("{totals:?}");
}

// expect-stdout:
// staff: 1400
// loyal: 1500
// nobody: 2000
// [900, 1800]
