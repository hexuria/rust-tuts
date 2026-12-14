// Lesson section 04: Source chains and error reports
// expect-error

use std::error::Error;

fn chain<'a>(e: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(e), |e| e.source())
}

fn main() {
    let e = std::io::Error::other("boom");
    println!("{}", chain(&e).count());
}
