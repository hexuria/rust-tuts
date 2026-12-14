// Overview section 10: Traits and generics

trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {            // default method
        format!("this is {}", self.name())
    }
}

struct Dog;

impl Describe for Dog {
    fn name(&self) -> String {
        String::from("a dog")
    }
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut best = list[0];
    for &x in list {
        if x > best {
            best = x;
        }
    }
    best
}

fn main() {
    println!("{}", Dog.describe());            // this is a dog
    println!("{}", largest(&[3, 9, 2]));        // 9
    println!("{}", largest(&['a', 'z', 'q']));  // z
}

// expect-stdout:
// this is a dog
// 9
// z
