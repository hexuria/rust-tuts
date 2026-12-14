// Primer: Before the exercises
// expect-error: E0308

use std::marker::PhantomData;

struct Draft;
struct Ready;

struct Doc<State> {
    title: Option<String>,
    body: Vec<String>,
    _state: PhantomData<State>,
}

impl Doc<Draft> {
    fn title(self, t: &str) -> Doc<Ready> {
        Doc { title: Some(t.to_string()), ..self } // error[E0308]: mismatched types (expected `Doc<Ready>`, found `Doc<Draft>`)
    }
}

fn main() {
    let d = Doc::<Draft> { title: None, body: Vec::new(), _state: PhantomData };
    let d = d.title("notes");
    println!("{:?} {}", d.title, d.body.len());
}
