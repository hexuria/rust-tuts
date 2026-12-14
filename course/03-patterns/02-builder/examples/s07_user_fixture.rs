// Lesson section 7: Builders for tests and fixtures; reusable builders

#![allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
enum Role { Member, Admin }

#[derive(Debug, Clone)]
struct User { id: u32, name: String, email: String, role: Role, active: bool }

fn can_delete_posts(u: &User) -> bool {
    u.active && u.role == Role::Admin
}

// In a real crate: #[cfg(test)] mod fixtures, or behind a "test-util" feature.
#[derive(Debug, Clone)]
struct UserFixture { name: String, role: Role, active: bool }

impl Default for UserFixture {
    fn default() -> Self {
        UserFixture { name: "alice".into(), role: Role::Member, active: true }
    }
}

impl UserFixture {
    fn named(mut self, n: &str) -> Self { self.name = n.into(); self }
    fn admin(mut self) -> Self { self.role = Role::Admin; self }
    fn inactive(mut self) -> Self { self.active = false; self }

    // build(&self): the fixture survives, so one base can produce many users.
    fn build(&self, id: u32) -> User {
        User {
            id,
            name: self.name.clone(),
            email: format!("{}@example.test", self.name), // derived field stays consistent
            role: self.role.clone(),
            active: self.active,
        }
    }
}

fn main() {
    let base = UserFixture::default();
    assert!(!can_delete_posts(&base.build(1)));
    assert!(can_delete_posts(&base.clone().admin().build(2)));
    assert!(!can_delete_posts(&base.clone().admin().inactive().build(3)));

    let admin = base.clone().admin();
    let team: Vec<User> = ["bob", "carol", "dave"]
        .into_iter()
        .zip(10..)
        .map(|(n, id)| admin.clone().named(n).build(id))
        .collect();
    for u in &team {
        println!("{} {} {:?}", u.id, u.email, u.role);
    }
    println!("{}", base.build(4).email); // base itself never changed
}

// expect-stdout:
// 10 bob@example.test Admin
// 11 carol@example.test Admin
// 12 dave@example.test Admin
// alice@example.test
