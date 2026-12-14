// Lesson section 1: Integers: sizes, literals and the i32 default

fn main() {
    let a = 42;                 // i32: nothing else constrains it, so the default applies
    let b = 42u8;               // type suffix
    let c: u64 = 42;            // annotation
    let d = 1_000i64;           // underscores are ignored anywhere after the first digit
    let mask = 0b1111_0000u8;   // 240  binary
    let perms = 0o755;          // 493  octal (note: 0o, not a leading 0)
    let red = 0xff;             // 255  hex
    let byte = b'A';            // 65   byte literal, type u8 only
    let e = 2.5e3_f32;          // 2500 a float with exponent and suffix
    println!("{mask} {perms} {red} {byte} {e}");   // 240 493 255 65 2500

    // Inference beats the default: i is used as an index, so it becomes usize.
    let v = [10, 20, 30];
    let i = 2;
    println!("{}", v[i]);          // 30
}

// expect-stdout:
// 240 493 255 65 2500
// 30
