// Lesson section 2: Enums as state machines
// Quiz: a wildcard arm silently covers a new variant.

#![allow(dead_code)]
#[derive(Debug, Clone, Copy)]
enum Light { Red, Yellow, Green, FlashingYellow }

fn action(l: Light) -> &'static str {
    match l {
        Light::Green => "go",
        Light::Yellow => "slow down",
        _ => "stop",
    }
}

fn main() {
    println!("{}", action(Light::FlashingYellow));
}

// expect-stdout:
// stop
