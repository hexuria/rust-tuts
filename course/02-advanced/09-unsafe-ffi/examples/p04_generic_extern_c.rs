// Primer: Closures cannot be C function pointers
// expect-stdout:
// [1, 4, 8]
extern "C" fn size_of_t<T>() -> usize {
    size_of::<T>()
}

fn main() {
    // Name each instantiation with a turbofish; each one is a distinct C function.
    let table: [extern "C" fn() -> usize; 3] =
        [size_of_t::<u8>, size_of_t::<u32>, size_of_t::<u64>];
    let sizes: Vec<usize> = table.iter().map(|f| f()).collect();
    println!("{sizes:?}"); // [1, 4, 8]
}
