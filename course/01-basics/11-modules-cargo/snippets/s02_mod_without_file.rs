// Lesson section 2: `mod util;` with no util.rs or util/mod.rs next to this file
// expect-error: E0583

mod util;

fn main() {
    util::help();
}
