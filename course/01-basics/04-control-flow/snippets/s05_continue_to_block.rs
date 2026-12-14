// expect-error: E0696
// Lesson section 5: pitfall. rustc: `continue` pointing to a labeled block

fn main() {
    let a = 5;
    let size = 'blk: {
        if a > 3 { continue 'blk; }
        "small"
    };
}
