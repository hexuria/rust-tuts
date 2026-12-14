// Lesson section 10: Errors as values: collecting every error

use std::error::Error;
use std::fmt;

pub struct OrderForm<'a> {
    pub sku: &'a str,
    pub quantity: &'a str,
    pub country: &'a str,
}

#[derive(Debug)]
pub struct Order {
    pub sku: String,
    pub quantity: u32,
    pub country: String,
}

#[derive(Debug, PartialEq)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

/// Every problem with the form, in field order.
#[derive(Debug, PartialEq)]
pub struct ValidationErrors(pub Vec<FieldError>);

impl fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.0.len();
        write!(f, "{n} problem{}", if n == 1 { "" } else { "s" })?;
        for (i, e) in self.0.iter().enumerate() {
            let sep = if i == 0 { ": " } else { "; " };
            write!(f, "{sep}{}: {}", e.field, e.message)?;
        }
        Ok(())
    }
}

impl Error for ValidationErrors {}

pub fn validate(form: &OrderForm) -> Result<Order, ValidationErrors> {
    let mut errors = Vec::new();
    let mut fail = |field, message: &str| {
        errors.push(FieldError { field, message: message.to_string() })
    };

    if form.sku.is_empty() || !form.sku.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        fail("sku", "must be uppercase letters and digits");
    }
    // Each check produces an Option, so later code can still run.
    let quantity = match form.quantity.parse::<u32>() {
        Ok(q @ 1..=100) => Some(q),
        Ok(_) => {
            fail("quantity", "must be between 1 and 100");
            None
        }
        Err(_) => {
            fail("quantity", "must be a whole number");
            None
        }
    };
    if !["DE", "FR", "PH", "US"].contains(&form.country) {
        fail("country", "is not a country we ship to");
    }

    match (errors.is_empty(), quantity) {
        (true, Some(quantity)) => Ok(Order {
            sku: form.sku.to_string(),
            quantity,
            country: form.country.to_string(),
        }),
        _ => Err(ValidationErrors(errors)),
    }
}

fn main() {
    let forms = [
        OrderForm { sku: "AB12", quantity: "3", country: "PH" },
        OrderForm { sku: "ab12", quantity: "300", country: "XX" },
        OrderForm { sku: "AB12", quantity: "two", country: "US" },
    ];
    for form in &forms {
        match validate(form) {
            Ok(order) => println!("ok: {} x {} to {}", order.quantity, order.sku, order.country),
            Err(e) => println!("rejected: {e}"),
        }
    }
}

// expect-stdout:
// ok: 3 x AB12 to PH
// rejected: 3 problems: sku: must be uppercase letters and digits; quantity: must be between 1 and 100; country: is not a country we ship to
// rejected: 1 problem: quantity: must be a whole number
