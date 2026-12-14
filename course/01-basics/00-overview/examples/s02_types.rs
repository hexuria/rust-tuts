// Overview section 2: Basic types

fn main() {
    let n = 42;              // i32 (the default integer)
    let x = 2.5;             // f64 (the default float)
    let big: u64 = 1_000_000;
    let crab = '🦀';          // char

    let pair: (i32, bool) = (1, true);
    let (a, b) = pair;       // destructuring
    let first = pair.0;

    let arr = [1, 2, 3];       // [i32; 3], fixed length
    let zeros = [0; 5];       // [0, 0, 0, 0, 0]
    println!("{a} {b} {first} {arr:?} {zeros:?}"); // 1 true 1 [1, 2, 3] [0, 0, 0, 0, 0]
}

// expect-stdout:
// 1 true 1 [1, 2, 3] [0, 0, 0, 0, 0]
