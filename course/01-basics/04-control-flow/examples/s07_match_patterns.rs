// Lesson section 7: match as control flow

fn describe(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "small",            // | : any of these patterns
        x if x < 0 => "negative",        // binding + guard
        x if x % 2 == 0 => "even",
        _ => "odd",                       // wildcard: everything else
    }
}
// 0 2 -5 8 9  ->  zero small negative even odd

fn grade(score: u32) -> char {
    match score {
        90..=100 => 'A',                  // inclusive range pattern
        80..=89 => 'B',
        70..=79 => 'C',
        0..=69 => 'F',
        _ => '?',                         // still needed: 101..=u32::MAX
    }
}

fn main() {
    for n in [0, 2, -5, 8, 9] { print!("{} ", describe(n)); }
    println!();
    for s in [95, 85, 75, 10, 101] { print!("{} ", grade(s)); }
    println!();

    let age = 15u8;
    match age {
        n @ 13..=19 => println!("teen {n}"),  // @ binds the value while testing a range
        n => println!("{n}"),
    }
}

// expect-stdout:
// zero small negative even odd
// A B C F ?
// teen 15
