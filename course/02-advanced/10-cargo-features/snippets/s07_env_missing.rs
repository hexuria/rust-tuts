// Lesson section 7: env! fails the build when the variable is not set at compile time
// expect-error

fn main() {
    let v = env!("TUTS_DEFINITELY_UNSET");
    println!("{v}");
}
