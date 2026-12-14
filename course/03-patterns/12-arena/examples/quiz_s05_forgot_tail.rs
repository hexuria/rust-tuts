// Lesson section 5: A doubly linked list and a tree, by index

struct Node {
    value: i32,
    prev: Option<usize>,
    next: Option<usize>,
}

struct List {
    nodes: Vec<Node>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl List {
    fn insert_after(&mut self, at: usize, value: i32) {
        let id = self.nodes.len();
        let next = self.nodes[at].next;
        self.nodes.push(Node { value, prev: Some(at), next });
        self.nodes[at].next = Some(id);
        if let Some(n) = next {
            self.nodes[n].prev = Some(id);
        }
        // (no update of self.tail)
    }

    fn walk(&self, start: Option<usize>, forward: bool) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cur = start;
        while let Some(i) = cur {
            out.push(self.nodes[i].value);
            cur = if forward { self.nodes[i].next } else { self.nodes[i].prev };
        }
        out
    }
}

fn main() {
    let mut list = List {
        nodes: vec![
            Node { value: 1, prev: None, next: Some(1) },
            Node { value: 2, prev: Some(0), next: None },
        ],
        head: Some(0),
        tail: Some(1),
    };
    list.insert_after(1, 3);
    println!("{:?} {:?}", list.walk(list.head, true), list.walk(list.tail, false));
}

// expect-stdout:
// [1, 2, 3] [2, 1]
