// Lesson section 3: Uninitialised memory: use MaybeUninit

use std::mem::MaybeUninit;

fn fill(out: &mut MaybeUninit<[u32; 4]>) {
    // Write through a raw pointer; never create &mut [u32; 4] to uninit memory.
    let p = out.as_mut_ptr().cast::<u32>();
    for i in 0..4 {
        // SAFETY: p.add(i) is in bounds of the array; write does not read the old value.
        unsafe { p.add(i).write(i as u32 * 10) };
    }
}

fn main() {
    let mut buf = MaybeUninit::<[u32; 4]>::uninit();
    fill(&mut buf);
    // SAFETY: fill initialised every element.
    let arr = unsafe { buf.assume_init() };
    println!("{arr:?}");

    // Element-wise: an array of MaybeUninit needs no unsafe to create.
    let mut parts = [const { MaybeUninit::<String>::uninit() }; 3];
    for (i, slot) in parts.iter_mut().enumerate() {
        slot.write(format!("s{i}"));
    }
    // SAFETY: all three slots were written above.
    let strings: [String; 3] = parts.map(|m| unsafe { m.assume_init() });
    println!("{strings:?}");

    println!("{} {}", size_of::<MaybeUninit<u64>>(), size_of::<u64>());

    // Safe conversions instead of transmute where they exist.
    let f = 1.0_f32;
    assert_eq!(f.to_bits(), 0x3f80_0000);
    assert_eq!(u32::from_ne_bytes(7_u32.to_ne_bytes()), 7);
    let b: u8 = 2;
    let ok = match b { 0 => Some(false), 1 => Some(true), _ => None };
    assert_eq!(ok, None);
    assert_eq!(0x0102_0304_u32.to_be_bytes(), [1, 2, 3, 4]);
}

// expect-stdout:
// [0, 10, 20, 30]
// ["s0", "s1", "s2"]
// 8 8
