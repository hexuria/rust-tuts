// Lesson section 4 quiz: the E0597 example without the final println! compiles, with warnings
// expect-warning: value assigned to `r` is never read

fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
}
