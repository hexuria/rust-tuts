// Lesson section 7: Push vs pull, borrowed vs owned, and deferred notification
// Notifying from inside a loop over self.items.iter_mut(): E0499.
// expect-error: E0499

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
        for (sku, qty) in self.items.iter_mut() {
            *qty += n;
            self.notify(&Change { sku, qty: *qty });
        }
    }
}
