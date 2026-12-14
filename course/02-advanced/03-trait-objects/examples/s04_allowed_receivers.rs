// Lesson section 4: Dyn compatibility

use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

trait Job {
    fn by_ref(&self) -> u32;
    fn by_mut(&mut self) -> u32;
    fn by_box(self: Box<Self>) -> u32;
    fn by_rc(self: Rc<Self>) -> u32;
    fn by_arc(self: Arc<Self>) -> u32;
    fn by_pin(self: Pin<&mut Self>) -> u32;
    fn by_pin_box(self: Pin<Box<Self>>) -> u32;
}

fn _uses_dyn(_j: &dyn Job) {} // proves the trait is dyn compatible

fn main() {}
