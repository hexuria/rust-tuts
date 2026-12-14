// Lesson section 1: the built-in cfgs of the current target
// The output depends on the target, so this example has no expect-stdout block.
// On x86_64 Linux (the CI target) with `cargo run` it prints the lines shown in the README.

fn main() {
    let os = if cfg!(target_os = "linux") { "linux" }
        else if cfg!(target_os = "macos") { "macos" }
        else if cfg!(target_os = "windows") { "windows" }
        else { "other" };
    let arch = if cfg!(target_arch = "x86_64") { "x86_64" }
        else if cfg!(target_arch = "aarch64") { "aarch64" }
        else { "other" };
    let width = if cfg!(target_pointer_width = "64") { 64 } else { 32 };
    let endian = if cfg!(target_endian = "little") { "little" } else { "big" };

    println!("target_os            = {os}");
    println!("target_arch          = {arch}");
    println!("target_pointer_width = {width}");
    println!("target_endian        = {endian}");
    println!("unix / windows       = {} / {}", cfg!(unix), cfg!(windows));
    println!("debug_assertions     = {}", cfg!(debug_assertions));
    println!("test                 = {}", cfg!(test));
    println!("panic = \"unwind\"     = {}", cfg!(panic = "unwind"));
}
