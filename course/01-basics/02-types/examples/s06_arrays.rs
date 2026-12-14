// Lesson section 6: Tuples, unit, arrays and slices

fn main() {
    let a = [1, 2, 3];             // [i32; 3]
    let zeros = [0u8; 5];          // [0, 0, 0, 0, 0]
    let grid = [[0u8; 3]; 2];      // [[0, 0, 0], [0, 0, 0]]
    const N: usize = 3;
    let sevens = [7u8; N];         // the length must be a constant
    // let n = 3; let bad = [0; n];  // E0435: attempt to use a non-constant value in a constant
    // let short: [i32; 3] = [1, 2]; // E0308: expected an array with a size of 3, found one with a size of 2
    println!("{a:?} {zeros:?} {grid:?} {sevens:?}");   // [1, 2, 3] [0, 0, 0, 0, 0] [[0, 0, 0], [0, 0, 0]] [7, 7, 7]
}

// expect-stdout:
// [1, 2, 3] [0, 0, 0, 0, 0] [[0, 0, 0], [0, 0, 0]] [7, 7, 7]
