// Lesson section 7: Phantom-typed IDs

use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

pub struct Id<T> {
    raw: u64,
    _entity: PhantomData<fn() -> T>, // why fn() -> T: see below
}

impl<T> Id<T> {
    pub const fn new(raw: u64) -> Self {
        Id { raw, _entity: PhantomData }
    }
    pub const fn get(self) -> u64 {
        self.raw
    }
}

// Manual impls: no `T: Trait` bounds.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self { *self }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool { self.raw == other.raw }
}
impl<T> Eq for Id<T> {}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, h: &mut H) { self.raw.hash(h) }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // type_name's exact output is unspecified; keep only the last segment.
        let name = std::any::type_name::<T>().rsplit("::").next().unwrap_or("?");
        write!(f, "Id<{name}>({})", self.raw)
    }
}

pub struct User {
    pub name: String,
}
pub struct Order {
    pub owner: Id<User>,
}

pub struct Repo<T> {
    rows: HashMap<Id<T>, T>,
    next: u64,
}

impl<T> Repo<T> {
    pub fn new() -> Self {
        Repo { rows: HashMap::new(), next: 1 }
    }
    pub fn insert(&mut self, row: T) -> Id<T> {
        let id = Id::new(self.next);
        self.next += 1;
        self.rows.insert(id, row);
        id
    }
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.rows.get(&id)
    }
}

fn main() {
    let mut users = Repo::new();
    let mut orders = Repo::new();
    let ada = users.insert(User { name: "Ada".into() });
    let o = orders.insert(Order { owner: ada });

    let owner = orders.get(o).unwrap().owner; // Copy, even though User is not
    println!("{:?} {:?}", o, owner); // Id<Order>(1) Id<User>(1)
    println!("{}", users.get(owner).unwrap().name); // Ada
    // users.get(o) would be E0308: expected `Id<User>`, found `Id<Order>`
}

// expect-stdout:
// Id<Order>(1) Id<User>(1)
// Ada
