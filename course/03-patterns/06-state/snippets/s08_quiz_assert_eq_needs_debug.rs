// Lesson section 8: Testing and debugging state machines
// Quiz: assert_eq! needs Debug as well as PartialEq.
// expect-error: E0277

#[derive(PartialEq)]
enum S { A, B }

fn main() {
    assert_eq!(S::A, S::B);
}
