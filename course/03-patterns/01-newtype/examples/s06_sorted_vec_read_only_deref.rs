// Lesson section 6: The Deref temptation

use std::ops::Deref;

pub struct SortedVec<T: Ord>(Vec<T>);

impl<T: Ord> SortedVec<T> {
    pub fn from_vec(mut v: Vec<T>) -> Self {
        v.sort();
        SortedVec(v)
    }
    pub fn insert(&mut self, x: T) {
        let i = self.0.partition_point(|y| y <= &x);
        self.0.insert(i, x);
    }
    // Shadows the slice's linear `contains` with an O(log n) version.
    pub fn contains(&self, x: &T) -> bool {
        self.0.binary_search(x).is_ok()
    }
}

impl<T: Ord> Deref for SortedVec<T> {
    type Target = [T]; // a slice, not Vec: no capacity or allocation details leak
    fn deref(&self) -> &[T] {
        &self.0
    }
}

fn main() {
    let mut s = SortedVec::from_vec(vec![5, 1, 4]);
    s.insert(3);
    println!("{:?} {} {:?} {}", &s[..], s.contains(&4), s.first(), s.len());
    // [1, 3, 4, 5] true Some(1) 4
}

// expect-stdout:
// [1, 3, 4, 5] true Some(1) 4
