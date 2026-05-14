use crate::error::ImageDiffError;
use crate::mse::mse;

/// The maximum representable value for an 8-bit channel.
const MAX_VAL: f64 = 255.0;

/// PSNR is defined as:
///   PSNR = 10*log'10' (MAX² / MSE)
/// where MAX = 255 for 8-bit images.
pub fn psnr(a: &[u8], b: &[u8]) -> Result<f64, ImageDiffError> {
    let mse_val = mse(a, b)?;

    // When the two buffers are identical (MSE = 0) the ratio is undefined;
    // we return `f64::INFINITY` to signal a perfect match
    if mse_val == 0.0 {
        return Ok(f64::INFINITY);
    }

    Ok(10.0 * (MAX_VAL * MAX_VAL / mse_val).log10())
}
