// Lesson section 1: The GoF shape, then five Rust encodings

#![allow(dead_code)]
trait Discount { fn apply(&self, cents: u64) -> u64; }
struct TenOff;
impl Discount for TenOff { fn apply(&self, c: u64) -> u64 { c - c / 10 } }

enum Rule { None, Percent(u64) }
impl Rule {
    fn apply(&self, c: u64) -> u64 {
        match self { Rule::None => c, Rule::Percent(p) => c - c * p / 100 }
    }
}

struct ByGeneric<D: Discount> { d: D }          // 1. compile time, open set
struct ByObject { d: Box<dyn Discount> }        // 2. runtime, open set
struct ByClosure<F: Fn(u64) -> u64> { f: F }    // 3. ad hoc code + captured config
struct ByEnum { r: Rule }                       // 4. closed set, plain data
struct ByFnPtr { f: fn(u64) -> u64 }            // 5. runtime, open, no captures

fn main() {
    let a = ByGeneric { d: TenOff };
    let b = ByObject { d: Box::new(TenOff) };
    let c = ByClosure { f: |c| c - c / 10 };
    let d = ByEnum { r: Rule::Percent(10) };
    let e = ByFnPtr { f: |c| c - c / 10 };
    println!("{} {} {} {} {}",
        a.d.apply(500), b.d.apply(500), (c.f)(500), d.r.apply(500), (e.f)(500));
    // 450 450 450 450 450
}

// expect-stdout:
// 450 450 450 450 450
