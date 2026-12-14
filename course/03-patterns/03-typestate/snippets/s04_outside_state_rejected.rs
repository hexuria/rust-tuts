// Lesson section 4: Sealed state traits
// expect-error: E0277

mod conn {
    mod sealed { pub trait Sealed {} }
    pub trait State: sealed::Sealed { const NAME: &'static str; }
    pub struct Closed;
    impl sealed::Sealed for Closed {}
    impl State for Closed { const NAME: &'static str = "closed"; }
}

struct Hacked;
impl conn::State for Hacked { const NAME: &'static str = "hacked"; }

fn main() {}
