// Lesson section 5: literals, ranges, guards, wildcards and @ bindings

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",     // inclusive range pattern
        0 => "zero",                     // literal
        x if x % 2 == 0 => "positive even", // binding + guard
        _ => "positive odd",             // wildcard: matches anything, binds nothing
    }
}

fn age_group(age: u8) -> String {
    match age {
        0 => "newborn".to_string(),
        n @ 1..=12 => format!("child of {n}"),   // @ binds the value AND tests a pattern
        n @ (13..=19) => format!("teen of {n}"),
        _ => "adult".to_string(),
    }
}
// age_group(7) == "child of 7", age_group(15) == "teen of 15", age_group(40) == "adult"

fn main() {
    for n in [-5, 0, 4, 7] {
        println!("{n}: {}", classify(n));
    }
    assert_eq!(age_group(7), "child of 7");
    assert_eq!(age_group(15), "teen of 15");
    assert_eq!(age_group(40), "adult");
    assert_eq!(age_group(0), "newborn");
}

// expect-stdout:
// -5: negative
// 0: zero
// 4: positive even
// 7: positive odd
