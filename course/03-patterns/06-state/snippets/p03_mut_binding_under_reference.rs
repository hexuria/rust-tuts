// Primer: Before the exercises
// expect-error
fn total(cents: &Option<u32>) -> u32 {
    match cents {
        Some(mut c) => {
            c += 5;
            c
        }
        None => 0,
    }
}

fn main() {
    println!("{}", total(&Some(10)));
}
