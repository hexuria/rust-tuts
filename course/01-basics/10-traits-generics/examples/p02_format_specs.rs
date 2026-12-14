// Primer: Before the exercises

fn main() {
    let side = 2.0_f64;
    println!("{side}");                      // 2: Display drops a zero fraction
    println!("{side:?}");                    // 2.0: Debug keeps it
    println!("{:.2}", std::f64::consts::PI); // 3.14: two decimals, rounded
    println!("{:.2}", 12.566_f64);           // 12.57
    println!("{:02}", 5);                    // 05: width 2, padded with zeros
    let sign = "-";
    println!("{sign}${}.{:02}", 0, 5);       // -$0.05: `$` is an ordinary character
}

// expect-stdout:
// 2
// 2.0
// 3.14
// 12.57
// 05
// -$0.05
