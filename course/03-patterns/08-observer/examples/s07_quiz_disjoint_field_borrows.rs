// Lesson section 7: Push vs pull, borrowed vs owned, and deferred notification
// Quiz: borrowing two fields mutably in one function body is fine.

struct Change {
    sku: &'static str,
    qty: u32,
}

struct Inventory {
    items: Vec<(&'static str, u32)>,
    listeners: Vec<Box<dyn FnMut(&Change)>>,
}

impl Inventory {
    fn restock(&mut self, n: u32) {
        for (sku, qty) in self.items.iter_mut() {
            *qty += n;
            for l in &mut self.listeners {
                l(&Change { sku, qty: *qty });
            }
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
