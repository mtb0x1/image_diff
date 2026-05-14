use crate::error::ImageDiffError;

pub fn mse(a: &[u8], b: &[u8]) -> Result<f64, ImageDiffError> {
    if a.is_empty() {
        return Err(ImageDiffError::EmptyImage);
    }

    if a.len() != b.len() {
        return Err(ImageDiffError::DimensionMismatch {
            expected: a.len(),
            found: b.len(),
        });
    }

    let mut sum: u64 = 0;
    for (&pa, &pb) in a.iter().zip(b.iter()) {
        let diff = pa as i32 - pb as i32;
        sum += (diff * diff) as u64;
    }

    Ok(sum as f64 / a.len() as f64)
}
