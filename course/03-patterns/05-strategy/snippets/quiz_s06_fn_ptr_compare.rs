// Lesson section 6: Function pointers: the humble strategy
// expect-warning: function pointer comparisons do not produce meaningful results

fn none(c: u64) -> u64 { c }
fn custom(c: u64) -> u64 { c - 1 }
fn main() {
    let rule: fn(u64) -> u64 = custom;
    let builtin: fn(u64) -> u64 = none;
    if rule != builtin {
        println!("custom discount");
    }
}

