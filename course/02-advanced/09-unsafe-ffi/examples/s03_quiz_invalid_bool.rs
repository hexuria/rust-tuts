// Lesson section 3: Undefined behaviour (quiz). This program has UB, so the checker only builds it.
// expect: no-run

fn main() {
    let byte: u8 = 2;
    let b: bool = unsafe { std::mem::transmute(byte) };
    if b { println!("true") } else { println!("false") }
}
