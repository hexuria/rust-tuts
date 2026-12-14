// Lesson section 3 quiz: {:#?} on a one-field tuple variant

#[derive(Debug, Default)]
enum Level { #[default] Low, High }

fn main() {
    println!("{:#?}", Some(Level::High));
    let _ = Level::Low;
}

// expect-stdout:
// Some(
//     High,
// )
