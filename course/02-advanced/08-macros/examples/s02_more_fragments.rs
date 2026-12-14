// Lesson section 2: Fragment specifiers and follow sets

macro_rules! lit { ($l:literal) => { stringify!($l) }; }
macro_rules! vis_fn { ($v:vis fn $n:ident) => { $v fn $n() {} }; }
macro_rules! meta_attr { (#[$m:meta] $i:item) => { #[$m] $i }; }
macro_rules! path_ { ($p:path) => { <$p>::default() }; }
mod inner { vis_fn!(pub fn visible); vis_fn!(fn private); pub fn call() { private() } }
meta_attr!(#[derive(Debug, Default)] struct S { a: u8 });
fn main() {
    assert_eq!(lit!(-1), "-1");
    inner::visible();
    let s: S = path_!(S);
    assert_eq!(format!("{s:?}"), "S { a: 0 }");
    let v: Vec<u8> = path_!(std::vec::Vec<u8>);
    assert!(v.is_empty());
}
