// Lesson section 2: Enums as state machines
// Adding a variant makes an explicit match fail with E0004.
// expect-error: E0004

enum Light { Red, Yellow, Green, FlashingRed }

fn next(l: Light) -> Light {
    match l {
        Light::Red => Light::Green,
        Light::Green => Light::Yellow,
        Light::Yellow => Light::Red,
    }
}

fn main() {
    let _ = next(Light::Red);
    let _ = Light::FlashingRed;
}
