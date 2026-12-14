// Lesson section 2: Enums as state machines
// The Post as an enum, with two approvals and drafts-only editing.

#[derive(Debug)]
enum Post {
    Draft { text: String },
    PendingReview { text: String, approvals: u8 },
    Published { text: String },
}

impl Post {
    fn new() -> Self {
        Post::Draft { text: String::new() }
    }

    fn add_text(&mut self, more: &str) {
        // only drafts are editable; other states ignore it
        if let Post::Draft { text } = self {
            text.push_str(more);
        }
    }

    fn request_review(self) -> Self {
        match self {
            Post::Draft { text } => Post::PendingReview { text, approvals: 0 },
            other => other,
        }
    }

    fn approve(self) -> Self {
        match self {
            Post::PendingReview { text, approvals } if approvals + 1 >= 2 => {
                Post::Published { text }
            }
            Post::PendingReview { text, approvals } => {
                Post::PendingReview { text, approvals: approvals + 1 }
            }
            other => other,
        }
    }

    fn content(&self) -> &str {
        match self {
            Post::Published { text } => text,
            Post::Draft { .. } | Post::PendingReview { .. } => "",
        }
    }
}

fn main() {
    let mut post = Post::new();
    post.add_text("salad");
    let post = post.request_review().approve();
    println!("{post:?} -> {:?}", post.content());
    let post = post.approve();
    println!("{post:?} -> {:?}", post.content());
}

// expect-stdout:
// PendingReview { text: "salad", approvals: 1 } -> ""
// Published { text: "salad" } -> "salad"
