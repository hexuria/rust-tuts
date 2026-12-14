// Lesson section 7: std already provides the panic handler
// expect-error: E0152
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

fn main() {}
