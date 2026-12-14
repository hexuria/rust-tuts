// Lesson section 6: core::error::Error requires Debug + Display
// expect-error: E0277
#![no_std]

#[derive(Debug)]
pub enum SensorError {
    Timeout,
    OutOfRange(i16),
}

impl core::error::Error for SensorError {}
