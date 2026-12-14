// Lesson section 6: Builders in std

use std::fmt;

struct Secret { user: String, token: Option<String> }

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Secret");
        d.field("user", &self.user);
        if self.token.is_some() {
            d.field("token", &"<redacted>");
        }
        d.finish()
    }
}

fn main() {
    println!("{:?}", Secret { user: "ana".into(), token: Some("abc".into()) });
    println!("{:?}", Secret { user: "bo".into(), token: None });
}

// expect-stdout:
// Secret { user: "ana", token: "<redacted>" }
// Secret { user: "bo" }
