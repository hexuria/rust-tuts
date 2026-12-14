// Lesson section 7: Builders for tests and fixtures; reusable builders
// expect-error: E0382

#[derive(Debug, Clone, Default)]
struct Fixture { admin: bool }

#[derive(Debug)]
struct User { id: u32, admin: bool }

impl Fixture {
    fn admin(mut self) -> Self { self.admin = true; self }
    fn build(self, id: u32) -> User { User { id, admin: self.admin } }
}

fn main() {
    let f = Fixture::default().admin();
    let a = f.build(1);
    let b = f.build(2);
    println!("{a:?} {b:?}");
}
