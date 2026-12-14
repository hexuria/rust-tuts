// expect-error
// Lesson section 4: Recursion and tt munchers

macro_rules! bad {
    ($($input:tt)*) => { bad!(@munch $($input)*) };
    (@munch) => { 0 };
}
fn main() { let _ = bad!(); }
