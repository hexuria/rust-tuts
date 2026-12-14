// expect-error: E0695
// Lesson section 5: pitfall. rustc: unlabeled `break` inside of a labeled block

fn main() {
    let a = 5;
    let size = 'blk: {
        if a > 3 { break; }
        "small"
    };
}
