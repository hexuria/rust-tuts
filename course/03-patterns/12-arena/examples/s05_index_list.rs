// Lesson section 5: A doubly linked list and a tree, by index

struct Node<T> {
    value: T,
    prev: Option<u32>,
    next: Option<u32>,
}

struct List<T> {
    nodes: Vec<Node<T>>,
    head: Option<u32>,
    tail: Option<u32>,
}

impl<T> List<T> {
    fn new() -> Self {
        List { nodes: Vec::new(), head: None, tail: None }
    }

    fn push_back(&mut self, value: T) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(Node { value, prev: self.tail, next: None });
        match self.tail {
            Some(t) => self.nodes[t as usize].next = Some(id),
            None => self.head = Some(id),
        }
        self.tail = Some(id);
        id
    }

    fn insert_after(&mut self, at: u32, value: T) -> u32 {
        let id = self.nodes.len() as u32;
        let next = self.nodes[at as usize].next;
        self.nodes.push(Node { value, prev: Some(at), next });
        self.nodes[at as usize].next = Some(id);
        match next {
            Some(n) => self.nodes[n as usize].prev = Some(id),
            None => self.tail = Some(id),
        }
        id
    }

    fn iter(&self) -> Iter<'_, T> {
        Iter { list: self, cur: self.head }
    }

    fn values_backward(&self) -> Vec<&T> {
        let mut out = Vec::new();
        let mut cur = self.tail;
        while let Some(i) = cur {
            let node = &self.nodes[i as usize];
            out.push(&node.value);
            cur = node.prev;
        }
        out
    }
}

struct Iter<'a, T> {
    list: &'a List<T>,
    cur: Option<u32>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        let node = &self.list.nodes[self.cur? as usize];
        self.cur = node.next;
        Some(&node.value)
    }
}

fn main() {
    let mut list = List::new();
    let one = list.push_back("one");
    list.push_back("three");
    list.insert_after(one, "two");
    let last = list.tail.unwrap();
    list.insert_after(last, "four");

    let forward: Vec<&str> = list.iter().copied().collect();
    println!("{forward:?}");
    println!("{:?}", list.values_backward());
    println!("storage order: {:?}", list.nodes.iter().map(|n| n.value).collect::<Vec<_>>());
}

// expect-stdout:
// ["one", "two", "three", "four"]
// ["four", "three", "two", "one"]
// storage order: ["one", "three", "two", "four"]
