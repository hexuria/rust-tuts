// Lesson section 8: The limits of Drop
// expect-error: E0040

struct G;

impl Drop for G {
    fn drop(&mut self) {
        println!("drop");
    }
}

fn main() {
    let mut g = G;
    g.drop();
}
