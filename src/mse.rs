use crate::error::ImageDiffError;

fn validate(a: &[u8], b: &[u8]) -> Result<(), ImageDiffError> {
    if a.is_empty() {
        return Err(ImageDiffError::EmptyImage);
    }
    if a.len() != b.len() {
        return Err(ImageDiffError::DimensionMismatch {
            expected: a.len(),
            found: b.len(),
        });
    }
    Ok(())
}

/// Auto-dispatched MSE : uses SIMD on x86-64, scalar otherwise.
pub fn mse(a: &[u8], b: &[u8]) -> Result<f64, ImageDiffError> {
    validate(a, b)?;

    #[cfg(target_arch = "x86_64")]
    {
        Ok(crate::simd::dispatch_unchecked(a, b))
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        Ok(mse_scalar_unchecked(a, b))
    }
}

pub fn mse_scalar(a: &[u8], b: &[u8]) -> Result<f64, ImageDiffError> {
    validate(a, b)?;
    Ok(mse_scalar_unchecked(a, b))
}

fn mse_scalar_unchecked(a: &[u8], b: &[u8]) -> f64 {
    let len = a.len();
    let mut sum: u64 = 0;
    for i in 0..len {
        let diff = a[i] as i32 - b[i] as i32;
        sum += (diff * diff) as u64;
    }
    sum as f64 / len as f64
}
