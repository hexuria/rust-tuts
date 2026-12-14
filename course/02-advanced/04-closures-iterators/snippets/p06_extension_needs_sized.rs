// Primer: Before the exercises
// expect-error: E0277
struct Wrap<I>(I);

// Without `+ Sized`, Self might be unsized, and Wrap<Self> needs a sized field
trait WrapExt: Iterator {
    fn wrap(self) -> Wrap<Self> {
        Wrap(self)
    }
}

fn main() {}
