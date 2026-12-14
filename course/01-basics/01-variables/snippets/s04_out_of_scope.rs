// Lesson section 4: Scope, blocks and deferred initialisation
// expect-error: E0425

fn main() {
    {
        let inner = 1;
    }                          // inner goes out of scope here
    println!("{inner}");       // error[E0425]: cannot find value `inner` in this scope
}
