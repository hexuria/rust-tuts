// Lesson section 2: Enums as state machines
// Quiz: bare variant names are bindings; deny-by-default E0170.
// expect-error: E0170

#[derive(Debug)]
enum Light { Red, Yellow, Green }

fn next(l: Light) -> Light {
    match l {
        Red => Light::Green,
        Green => Light::Yellow,
        Yellow => Light::Red,
    }
}

fn main() {
    println!("{:?}", next(Light::Yellow));
}
