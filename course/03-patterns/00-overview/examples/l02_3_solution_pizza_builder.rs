// Overview lesson 2: Builder (exercise solution)

#[derive(Debug, PartialEq)]
struct Pizza { size: u32, toppings: Vec<String> }
#[derive(Default)]
struct PizzaBuilder { size: Option<u32>, toppings: Vec<String> }

impl PizzaBuilder {
    fn size(mut self, inches: u32) -> Self { self.size = Some(inches); self }
    fn topping(mut self, t: &str) -> Self { self.toppings.push(t.into()); self }
    fn build(self) -> Result<Pizza, String> {
        let size = self.size.ok_or("size is required")?;
        Ok(Pizza { size, toppings: self.toppings })
    }
}

fn main() {
    let p = PizzaBuilder::default().size(12).topping("basil").build().unwrap();
    assert_eq!(p, Pizza { size: 12, toppings: vec!["basil".into()] });
    let err = PizzaBuilder::default().topping("ham").build().unwrap_err();
    assert_eq!(err, "size is required");
    println!("ok");
}

// expect-stdout:
// ok
