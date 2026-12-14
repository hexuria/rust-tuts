// Overview section 10: Traits and generics (exercise solution, with the Describe trait it uses)

trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("this is {}", self.name())
    }
}

struct Dog;

impl Describe for Dog {
    fn name(&self) -> String {
        String::from("a dog")
    }
}

struct Cat {
    name: String,
}

impl Describe for Cat {
    fn name(&self) -> String {
        self.name.clone()
    }
}

fn describe_all(items: &[impl Describe]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        out.push(item.describe());
    }
    out
}

fn main() {
    let cats = [Cat { name: String::from("Tom") }, Cat { name: String::from("Kit") }];
    println!("{:?}", describe_all(&cats));   // ["this is Tom", "this is Kit"]
    println!("{:?}", describe_all(&[Dog]));  // ["this is a dog"]
}

// expect-stdout:
// ["this is Tom", "this is Kit"]
// ["this is a dog"]
