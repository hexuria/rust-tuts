// Lesson section 4: Sealed state traits

trait State { const CODE: u8; fn label() -> String { format!("state-{}", Self::CODE) } }
struct A;
struct B;
impl State for A { const CODE: u8 = 1; }
impl State for B { const CODE: u8 = 2; fn label() -> String { "bee".into() } }

fn show<S: State>() -> String { format!("{}:{}", S::CODE, S::label()) }

fn main() {
    println!("{} {}", show::<A>(), show::<B>());
}

// expect-stdout:
// 1:state-1 2:bee
