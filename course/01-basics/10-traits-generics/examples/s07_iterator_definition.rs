// Lesson section 7: the shape of the Iterator trait (a copy named in a module, so it doesn't clash)

mod mine {
    pub trait Iterator {
        type Item;
        fn next(&mut self) -> Option<Self::Item>;
        // ...dozens of default methods: map, filter, zip, sum, count, max, collect, ...
    }
}

struct Once(Option<char>);

impl mine::Iterator for Once {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        self.0.take()
    }
}

fn main() {
    use mine::Iterator;
    let mut it = Once(Some('x'));
    println!("{:?} {:?}", it.next(), it.next());   // Some('x') None
}

// expect-stdout:
// Some('x') None
