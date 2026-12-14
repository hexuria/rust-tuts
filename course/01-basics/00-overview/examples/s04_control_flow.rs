// Overview section 4: Control flow

fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };

    let mut c = 0;
    let result = loop {
        c += 1;
        if c == 10 { break c * 2; }
    };                      // result == 20

    for i in 1..4 { print!("{i} "); }   // 1 2 3   (end excluded)
    for i in 1..=4 { print!("{i} "); }  // 1 2 3 4 (end included)
    for x in [10, 20] { print!("{x} "); }
    println!("| {kind} {result}");      // ends the line above: 1 2 3 1 2 3 4 10 20 | odd 20
}

// expect-stdout:
// 1 2 3 1 2 3 4 10 20 | odd 20
