// Lesson section 3 quiz: a relative path starts in the current module, not at the root
// expect-error: E0433

mod billing {
    pub fn invoice() -> u32 {
        42
    }
}

mod orders {
    pub fn checkout() -> u32 {
        billing::invoice()
    }
}

fn main() {
    println!("{}", orders::checkout());
}
