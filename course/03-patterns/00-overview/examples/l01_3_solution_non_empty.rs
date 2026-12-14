// Overview lesson 1: Newtype (exercise solution)

struct NonEmpty(Vec<i32>);

impl NonEmpty {
    fn new(v: Vec<i32>) -> Option<NonEmpty> {
        if v.is_empty() { None } else { Some(NonEmpty(v)) }
    }
    fn first(&self) -> i32 { self.0[0] }
    fn max(&self) -> i32 { *self.0.iter().max().expect("never empty") }
}

fn main() {
    assert!(NonEmpty::new(vec![]).is_none());
    let n = NonEmpty::new(vec![4, 9, 2]).unwrap();
    assert_eq!((n.first(), n.max()), (4, 9));
    println!("ok");
}

// expect-stdout:
// ok
