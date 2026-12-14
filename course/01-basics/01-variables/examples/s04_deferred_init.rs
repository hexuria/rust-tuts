// Lesson section 4: Scope, blocks and deferred initialisation

fn main() {
    let msg: &str;
    if std::env::args().count() > 5 {
        msg = "many";
    } else {
        msg = "few";
    }
    println!("{msg}");              // "few" when run with no arguments
}

// expect-stdout:
// few
