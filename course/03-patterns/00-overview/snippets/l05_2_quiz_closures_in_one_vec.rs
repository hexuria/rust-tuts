// Overview lesson 5: Strategy: traits, closures and enums (quiz)
// expect-error: E0308

fn main() {
    let k = 3;
    let rules = vec![move |x: u32| x + k, move |x: u32| x * k];
    println!("{}", rules.len());
}
