// Lesson section 4: Closures as strategies
// expect-error: E0597

struct Checkout {
    discount: Box<dyn Fn(u64) -> u64>,
}
fn main() {
    let vip_ids = vec![7u32, 9];
    let c = Checkout {
        discount: Box::new(|p| if vip_ids.contains(&7) { p * 9 / 10 } else { p }),
    };
    println!("{}", (c.discount)(1000));
}
