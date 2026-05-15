use crate::error::ImageDiffError;

unsafe extern "C" {
    fn butteraugli_compare(
        r0: *const f32,
        g0: *const f32,
        b0: *const f32,
        r1: *const f32,
        g1: *const f32,
        b1: *const f32,
        xsize: usize,
        ysize: usize,
        hf_asymmetry: f32,
        diffvalue: *mut f64,
    ) -> i32;

    fn butteraugli_fuzzy_class(score: f64) -> f64;
}

fn srgb_to_linear(srgb: u8) -> f32 {
    let v = srgb as f32 / 255.0;
    let linear = if v <= 0.04045_f32 {
        v / 12.92_f32
    } else {
        ((v + 0.055_f32) / 1.055_f32).powf(2.4)
    };
    linear * 255.0
}

pub fn butteraugli(
    a: &[u8],
    b: &[u8],
    width: usize,
    height: usize,
    hf_asymmetry: f32,
) -> Result<(f64, f64), ImageDiffError> {
    if a.is_empty() {
        return Err(ImageDiffError::EmptyImage);
    }
    if a.len() != b.len() {
        return Err(ImageDiffError::DimensionMismatch {
            expected: a.len(),
            found: b.len(),
        });
    }

    let num_pixels = width * height;
    if a.len() < num_pixels * 4 {
        return Err(ImageDiffError::DimensionMismatch {
            expected: num_pixels * 4,
            found: a.len(),
        });
    }

    let mut r0 = vec![0.0f32; num_pixels];
    let mut g0 = vec![0.0f32; num_pixels];
    let mut b0 = vec![0.0f32; num_pixels];
    let mut r1 = vec![0.0f32; num_pixels];
    let mut g1 = vec![0.0f32; num_pixels];
    let mut b1 = vec![0.0f32; num_pixels];

    for i in 0..num_pixels {
        let off = i * 4;
        r0[i] = srgb_to_linear(a[off]);
        g0[i] = srgb_to_linear(a[off + 1]);
        b0[i] = srgb_to_linear(a[off + 2]);
        r1[i] = srgb_to_linear(b[off]);
        g1[i] = srgb_to_linear(b[off + 1]);
        b1[i] = srgb_to_linear(b[off + 2]);
    }

    let mut diffvalue: f64 = 0.0;
    let ok = unsafe {
        butteraugli_compare(
            r0.as_ptr(),
            g0.as_ptr(),
            b0.as_ptr(),
            r1.as_ptr(),
            g1.as_ptr(),
            b1.as_ptr(),
            width,
            height,
            hf_asymmetry,
            &mut diffvalue,
        )
    };

    if ok == 0 {
        return Err(ImageDiffError::ButteraugliFailed);
    }

    let fuzzy = unsafe { butteraugli_fuzzy_class(diffvalue) };
    Ok((diffvalue, fuzzy))
}
