// Lesson section 5: Loop labels, 'outer with break and continue

fn main() {
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut hit = None;
    'outer: for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 5 {
                hit = Some((r, c));
                break 'outer;            // leaves both loops
            }
        }
    }
    println!("{hit:?}");                   // Some((1, 1))

    'rows: for row in &grid {
        for &v in row {
            if v % 2 == 0 { continue 'rows; }  // skip the rest of this row
            print!("{v} ");
        }
    }
    println!();
    // 1 7
}

// expect-stdout:
// Some((1, 1))
// 1 7
