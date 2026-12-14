// Lesson section 5: Trait objects vs enums vs typestate
// The hybrid: per-state structs with typestate methods, wrapped in an enum.

struct Draft { text: String }
struct Review { text: String, reviewers: Vec<String> }
struct Published { text: String, url: String }

impl Draft {
    fn submit(self, reviewer: &str) -> Review {
        Review { text: self.text, reviewers: vec![reviewer.to_string()] }
    }
}
impl Review {
    fn publish(self, slug: &str) -> Published {
        Published { text: self.text, url: format!("/posts/{slug}") }
    }
}

enum Doc {
    Draft(Draft),
    Review(Review),
    Published(Published),
}

impl Doc {
    fn label(&self) -> String {
        match self {
            Doc::Draft(d) => format!("draft, {} chars", d.text.len()),
            Doc::Review(r) => format!("in review by {}", r.reviewers.join(", ")),
            Doc::Published(p) => format!("live at {} ({} chars)", p.url, p.text.len()),
        }
    }
}

fn main() {
    let review = Draft { text: "hello".into() }.submit("ana");
    let live = Draft { text: "state machines".into() }.submit("bo").publish("sm");
    let docs = vec![
        Doc::Draft(Draft { text: "wip".into() }),
        Doc::Review(review),
        Doc::Published(live),
    ];
    for d in &docs {
        println!("{}", d.label());
    }
}

// expect-stdout:
// draft, 3 chars
// in review by ana
// live at /posts/sm (14 chars)
