// Lesson section 4: Block expressions and the unit type

fn main() {
    let w = {
        let t = 3;                    // t is dropped at the closing brace
        t * t
    };                                // w == 9

    let n = 7;
    let kind  = if n % 2 == 0 { "even" } else { "odd" };
    let label = match n { 0 => "zero", 1..=9 => "digit", _ => "big" };
    // kind == "odd", label == "digit"; all arms/branches must share one type

    // Labelled block (Rust 1.65+): break out of a block with a value.
    let found = 'search: {
        for x in [3, 8, 12] {
            if x > 5 { break 'search Some(x); }
        }
        None
    };                                // found == Some(8)

    println!("{w} {kind} {label} {found:?}"); // 9 odd digit Some(8)
}

// expect-stdout:
// 9 odd digit Some(8)
