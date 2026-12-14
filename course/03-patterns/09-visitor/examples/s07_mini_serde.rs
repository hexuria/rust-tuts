// Lesson section 07: serde's Visitor: decoupling the format from the type

use std::marker::PhantomData;

// ---- the data model: what a format can report ----
trait Visitor: Sized {
    type Value;
    fn expecting(&self) -> &'static str;
    fn visit_i64(self, v: i64) -> Result<Self::Value, String> {
        Err(format!("expected {}, got integer {v}", self.expecting()))
    }
    fn visit_str(self, v: &str) -> Result<Self::Value, String> {
        Err(format!("expected {}, got string {v:?}", self.expecting()))
    }
    fn visit_seq<A: SeqAccess>(self, _seq: A) -> Result<Self::Value, String> {
        Err(format!("expected {}, got a sequence", self.expecting()))
    }
}
trait SeqAccess {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String>;
}
trait Deserializer {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String>;
}
trait Deserialize: Sized {
    fn deserialize<D: Deserializer>(d: D) -> Result<Self, String>;
}

// ---- target types: they know what they want, nothing about formats ----
struct I64Visitor;
impl Visitor for I64Visitor {
    type Value = i64;
    fn expecting(&self) -> &'static str { "an integer" }
    fn visit_i64(self, v: i64) -> Result<i64, String> { Ok(v) }
}
impl Deserialize for i64 {
    fn deserialize<D: Deserializer>(d: D) -> Result<i64, String> { d.deserialize_any(I64Visitor) }
}

struct VecVisitor<T>(PhantomData<T>);
impl<T: Deserialize> Visitor for VecVisitor<T> {
    type Value = Vec<T>;
    fn expecting(&self) -> &'static str { "a sequence" }
    fn visit_seq<A: SeqAccess>(self, mut seq: A) -> Result<Vec<T>, String> {
        let mut out = Vec::new();
        while let Some(x) = seq.next_element()? {
            out.push(x);
        }
        Ok(out)
    }
}
impl<T: Deserialize> Deserialize for Vec<T> {
    fn deserialize<D: Deserializer>(d: D) -> Result<Vec<T>, String> {
        d.deserialize_any(VecVisitor(PhantomData))
    }
}

#[derive(Debug, PartialEq)]
struct Point { x: i64, y: i64 }
struct PointVisitor;
impl Visitor for PointVisitor {
    type Value = Point;
    fn expecting(&self) -> &'static str { "a point [x y]" }
    fn visit_seq<A: SeqAccess>(self, mut seq: A) -> Result<Point, String> {
        let x = seq.next_element()?.ok_or("missing x")?;
        let y = seq.next_element()?.ok_or("missing y")?;
        if seq.next_element::<i64>()?.is_some() {
            return Err("too many fields for a point".into());
        }
        Ok(Point { x, y })
    }
}
impl Deserialize for Point {
    fn deserialize<D: Deserializer>(d: D) -> Result<Point, String> { d.deserialize_any(PointVisitor) }
}

// ---- format 1: whitespace-separated text, sequences in [ ] ----
struct Text<'a> { toks: std::iter::Peekable<std::str::SplitWhitespace<'a>> }
impl Deserializer for &mut Text<'_> {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String> {
        match self.toks.next() {
            None => Err("unexpected end of input".to_string()),
            Some("[") => v.visit_seq(TextSeq(self)),
            Some(t) => match t.parse::<i64>() {
                Ok(n) => v.visit_i64(n),
                Err(_) => v.visit_str(t),
            },
        }
    }
}
struct TextSeq<'b, 'a>(&'b mut Text<'a>);
impl SeqAccess for TextSeq<'_, '_> {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String> {
        if self.0.toks.peek() == Some(&"]") {
            self.0.toks.next();
            return Ok(None);
        }
        T::deserialize(&mut *self.0).map(Some)
    }
}
fn from_text<T: Deserialize>(s: &str) -> Result<T, String> {
    T::deserialize(&mut Text { toks: s.split_whitespace().peekable() })
}

// ---- format 2: an in-memory value tree ----
enum Value { Int(i64), Str(String), Seq(Vec<Value>) }
impl Deserializer for Value {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String> {
        match self {
            Value::Int(n) => v.visit_i64(n),
            Value::Str(s) => v.visit_str(&s),
            Value::Seq(items) => v.visit_seq(ValueSeq(items.into_iter())),
        }
    }
}
struct ValueSeq(std::vec::IntoIter<Value>);
impl SeqAccess for ValueSeq {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String> {
        self.0.next().map(T::deserialize).transpose()
    }
}

fn main() {
    let v: Vec<i64> = from_text("[ 1 2 3 ]").unwrap();
    println!("{v:?}");  // [1, 2, 3]
    let ps: Vec<Point> = from_text("[ [ 1 2 ] [ 5 6 ] ]").unwrap();
    println!("{ps:?}"); // [Point { x: 1, y: 2 }, Point { x: 5, y: 6 }]

    // The same Point code, a completely different format:
    let p = Point::deserialize(Value::Seq(vec![Value::Int(1), Value::Int(2)])).unwrap();
    println!("{}", p == ps[0]); // true

    println!("{:?}", from_text::<Vec<i64>>("[ 1 two ]"));      // Err("expected an integer, got string \"two\"")
    println!("{:?}", i64::deserialize(Value::Str("7".into()))); // Err("expected an integer, got string \"7\"")
}

// expect-stdout:
// [1, 2, 3]
// [Point { x: 1, y: 2 }, Point { x: 5, y: 6 }]
// true
// Err("expected an integer, got string \"two\"")
// Err("expected an integer, got string \"7\"")
