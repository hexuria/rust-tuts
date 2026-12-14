// Lesson section 4: a pub function that returns a private type compiles, with a warning
// expect-warning: is more private than the item `leak`

mod m {
    struct Secret;

    pub fn leak() -> Secret {
        Secret
    }
}

fn main() {}
