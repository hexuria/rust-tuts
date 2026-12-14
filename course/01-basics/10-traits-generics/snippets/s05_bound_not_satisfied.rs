// Lesson section 5: passing a type that does not implement the bound
// expect-error: E0277

pub trait Summary {
    fn summarize(&self) -> String;
}

pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn main() {
    notify(&5);                    // error[E0277]: the trait bound `{integer}: Summary` is not satisfied
}
