// Overview lesson 3: Typestate

use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S> { body: String, _state: PhantomData<S> }

impl Post<Draft> {
    fn new() -> Self { Post { body: String::new(), _state: PhantomData } }
    fn write(mut self, text: &str) -> Self { self.body.push_str(text); self }
    fn publish(self) -> Post<Published> { Post { body: self.body, _state: PhantomData } }
}

impl Post<Published> { fn body(&self) -> &str { &self.body } }

fn main() {
    let post = Post::new().write("Hello, ").write("typestate").publish();
    println!("{}", post.body()); // Hello, typestate
    println!("{}", std::mem::size_of::<Post<Draft>>() == std::mem::size_of::<String>()); // true
}

// expect-stdout:
// Hello, typestate
// true
