// Lesson section 7: `const` vs `static`
// Everything compiles except the last item, which has no type.
// expect-error

const LIMIT: u32 = 3 * 1000;            // computed at compile time
const fn square(n: u32) -> u32 { n * n }
const SQ: u32 = square(12);              // const fn usable in const context: 144
static GREETING: &str = "hi";          // one value at one fixed address, lives for 'static

const MAX = 10;                           // error: missing type for `const` item

fn main() {}
