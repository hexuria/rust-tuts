// Lesson section 1: Size, alignment and size_of_val

fn show<T>(name: &str) {
    // size_of and align_of are in the prelude since Rust 1.80.
    println!("{name:<10} size {:>2}  align {:>2}", size_of::<T>(), align_of::<T>());
}

fn main() {
    show::<u8>("u8");
    show::<u16>("u16");
    show::<u32>("u32");
    show::<u64>("u64");
    show::<u128>("u128");
    show::<usize>("usize");
    show::<f64>("f64");
    show::<bool>("bool");
    show::<char>("char");
    show::<[u16; 3]>("[u16; 3]");
    show::<(u8, u32)>("(u8, u32)");
}

// expect-stdout:
// u8         size  1  align  1
// u16        size  2  align  2
// u32        size  4  align  4
// u64        size  8  align  8
// u128       size 16  align 16
// usize      size  8  align  8
// f64        size  8  align  8
// bool       size  1  align  1
// char       size  4  align  4
// [u16; 3]   size  6  align  2
// (u8, u32)  size  8  align  4
