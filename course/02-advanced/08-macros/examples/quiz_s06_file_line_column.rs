// Lesson section 6: Built-in macros worth knowing
macro_rules! here { () => { (file!(), line!(), column!()) }; }
fn main() {
    let (f, l, c) = here!();
    assert!(f.ends_with("quiz_s06_file_line_column.rs"));
    println!("line {l}, column {c}");
}
// The call is on line 4 here (line 3 in the lesson text, which has no
// header comment): the location of the invocation, not of the definition.

// expect-stdout:
// line 4, column 21
