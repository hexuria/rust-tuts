// Lesson section 6: The Deref temptation
// expect: panic

use std::ops::{Deref, DerefMut};

pub struct NonEmptyVec<T>(Vec<T>);

impl<T> NonEmptyVec<T> {
    pub fn new(first: T) -> Self {
        NonEmptyVec(vec![first])
    }
    pub fn first(&self) -> &T {
        &self.0[0] // "cannot fail"
    }
}

impl<T> Deref for NonEmptyVec<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> { &self.0 }
}
impl<T> DerefMut for NonEmptyVec<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> { &mut self.0 }
}

fn main() {
    let mut v = NonEmptyVec::new(1);
    v.push(2);
    v.clear();
    println!("{:?}", v.first());
}
