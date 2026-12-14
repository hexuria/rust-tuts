// Lesson section 3: reading this package's features from code
// [features] default = ["color"], color = [], emoji = ["color"], verbose = []

fn main() {
    println!("color   = {}", cfg!(feature = "color"));
    println!("emoji   = {}", cfg!(feature = "emoji"));
    println!("verbose = {}", cfg!(feature = "verbose"));
}

// expect-stdout:
// color   = true
// emoji   = false
// verbose = false
