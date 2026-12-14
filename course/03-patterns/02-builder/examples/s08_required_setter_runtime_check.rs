// Lesson section 8: Limits, derive macros, and a typestate preview
// expect: panic

#![allow(dead_code)]
#[derive(Debug)]
enum BuildError { MissingField(&'static str) }

#[derive(Debug)]
struct Db { host: String, user: String }

#[derive(Default)]
struct DbBuilder { host: Option<String>, user: Option<String> }

impl DbBuilder {
    fn host(mut self, h: &str) -> Self { self.host = Some(h.into()); self }
    fn user(mut self, u: &str) -> Self { self.user = Some(u.into()); self }
    fn build(self) -> Result<Db, BuildError> {
        Ok(Db {
            host: self.host.ok_or(BuildError::MissingField("host"))?,
            user: self.user.ok_or(BuildError::MissingField("user"))?,
        })
    }
}

fn main() {
    // Compiles fine. Fails only when this line runs.
    let db = DbBuilder::default().host("localhost").build().unwrap();
    println!("{db:?}");
}
