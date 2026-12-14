// Primer: Before the exercises
// expect-stdout:
// 2x3 | 1.5x4
// 2.0 | 1.5
// 3.14 | 12.57 | 4.00

fn main() {
    let (w, h, w2, h2) = (2.0_f64, 3.0_f64, 1.5_f64, 4.0_f64);
    // {} prints the shortest text that reads back as the same f64: no ".0".
    println!("{w}x{h} | {w2}x{h2}"); // 2x3 | 1.5x4
    // {:?} always shows that it is a float.
    println!("{w:?} | {w2:?}"); // 2.0 | 1.5
    // {:.2} rounds to two decimals and pads with zeros.
    let pi = std::f64::consts::PI;
    println!("{:.2} | {:.2} | {:.2}", pi, pi * 4.0, 4.0); // 3.14 | 12.57 | 4.00
}
