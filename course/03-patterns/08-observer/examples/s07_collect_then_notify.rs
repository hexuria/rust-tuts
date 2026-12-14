// Lesson section 7: Push vs pull, borrowed vs owned, and deferred notification
// Deferred notify: finish the mutation, then notify.

struct Change {
    sku: &'static str,
    qty: u32,
}

struct Inventory {
    items: Vec<(&'static str, u32)>,
    listeners: Vec<Box<dyn FnMut(&Change)>>,
}

impl Inventory {
    fn notify(&mut self, c: &Change) {
        for l in &mut self.listeners {
            l(c);
        }
    }
    fn restock(&mut self, n: u32) {
        let changes: Vec<Change> = self
            .items
            .iter_mut()
            .map(|(sku, qty)| {
                *qty += n;
                Change { sku, qty: *qty }
            })
            .collect(); // mutation finished, borrow of items ended
        for c in &changes {
            self.notify(c);
        }
    }
}

fn main() {
    let mut inv = Inventory { items: vec![("bolt", 3), ("nut", 0)], listeners: Vec::new() };
    inv.listeners.push(Box::new(|c| println!("{} now {}", c.sku, c.qty)));
    inv.restock(10);
}

// expect-stdout:
// bolt now 13
// nut now 10
