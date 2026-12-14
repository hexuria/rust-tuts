// Lesson section 5: break with a value from a labelled loop or block

fn main() {
    let mut a = 0;
    let res = 'search: loop {
        loop {
            a += 1;
            if a == 4 { break 'search a * 100; }   // value for the outer loop
            if a % 2 == 0 { break; }               // just leaves the inner loop
        }
    };
    println!("{res}");                               // 400

    let size = 'blk: {
        if a > 3 { break 'blk "big"; }
        "small"
    };                                                 // "big"
    println!("{size}");
}

// expect-stdout:
// 400
// big
