// Lesson section 2: Separate types per state vs one generic type with markers

struct Draft { body: String }
struct Review { body: String, reviewer: String }
struct Published { body: String, url: String }

impl Draft {
    fn new(body: &str) -> Self { Draft { body: body.to_string() } }
    fn edit(mut self, more: &str) -> Self { self.body.push_str(more); self }
    fn submit(self, reviewer: &str) -> Review {
        Review { body: self.body, reviewer: reviewer.to_string() }
    }
}

impl Review {
    fn reject(self) -> Draft { Draft { body: self.body } }
    fn approve(self) -> Published {
        let slug = self.body.split_whitespace().next().unwrap_or("post").to_lowercase();
        println!("approved by {}", self.reviewer);
        Published { body: self.body, url: format!("/posts/{slug}") }
    }
}

impl Published {
    fn url(&self) -> &str { &self.url }
    fn body(&self) -> &str { &self.body }
}

fn main() {
    let p = Draft::new("Typestate")
        .edit(" in Rust")
        .submit("ana")
        .reject()
        .edit("!")
        .submit("ben")
        .approve(); // prints "approved by ben"
    println!("{} at {}", p.body(), p.url()); // Typestate in Rust! at /posts/typestate
}

// expect-stdout:
// approved by ben
// Typestate in Rust! at /posts/typestate
