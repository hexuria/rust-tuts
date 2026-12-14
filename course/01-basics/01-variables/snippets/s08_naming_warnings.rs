// Lesson section 8: Naming conventions and the underscore
// Compiles, but `fooBar` triggers `non_snake_case` (and, like `x`, `unused_variables`).
// expect-warning: variable `fooBar` should have a snake case name

fn main() {
    let fooBar = 2;      // warning: variable `fooBar` should have a snake case name
    let x = 1;           // warning: unused variable: `x`
    let _x = 1;          // no warning: leading underscore marks it intentionally unused
}
