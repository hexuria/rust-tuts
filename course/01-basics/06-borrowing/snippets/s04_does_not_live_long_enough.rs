// Lesson section 4: E0597, borrowed value does not live long enough
// expect-error: E0597

fn main() {
    let r;
    {
        let x = 5;
        r = &x;           // borrowed value does not live long enough
    }                     // `x` dropped here while still borrowed
    println!("{r}");    // borrow later used here
}
