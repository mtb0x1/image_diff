#[cfg(test)]
mod tests {
    use image_diff::{ImageDiffError, mse, mse_scalar, psnr};
    use quickcheck::TestResult;
    use quickcheck_macros::quickcheck;

    #[test]
    fn mse_identical_is_zero() {
        let buf = vec![42u8; 256];
        assert_eq!(mse(&buf, &buf).unwrap(), 0.0);
    }

    #[test]
    fn psnr_identical_is_infinity() {
        let buf = vec![128u8; 256];
        assert!(psnr(&buf, &buf).unwrap().is_infinite());
    }

    #[test]
    fn mse_all_black_vs_all_white() {
        // 0 vs 255 everywhere:  MSE = 255² = 65025
        let black = vec![0u8; 1];
        let white = vec![255u8; 1];
        assert_eq!(mse(&black, &white).unwrap(), 65025.0);
    }

    #[test]
    fn psnr_all_black_vs_all_white_is_zero() {
        // 10 * log10(255² / 255²) = 10 * log10(1) = 0
        let black = vec![0u8; 256];
        let white = vec![255u8; 256];
        let result = psnr(&black, &white).unwrap();
        assert!((result - 0.0).abs() < 1e-9, "expected 0 dB, got {result}");
    }

    #[test]
    fn mse_single_pixel_difference() {
        let a = vec![10u8, 10u8, 10u8];
        let b = vec![5u8, 10u8, 10u8];
        let expected = 25.0 / 3.0;
        let result = mse(&a, &b).unwrap();
        assert!(
            (result - expected).abs() < 1e-12,
            "expected {expected}, got {result}"
        );
    }

    #[test]
    fn error_on_empty_buffers() {
        let empty: &[u8] = &[];
        assert_eq!(mse(empty, empty), Err(ImageDiffError::EmptyImage));
        assert_eq!(psnr(empty, empty), Err(ImageDiffError::EmptyImage));
    }

    #[test]
    fn error_on_length_mismatch() {
        let a = vec![0u8; 4];
        let b = vec![0u8; 8];
        assert_eq!(
            mse(&a, &b),
            Err(ImageDiffError::DimensionMismatch {
                expected: 4,
                found: 8
            })
        );
        assert_eq!(
            psnr(&a, &b),
            Err(ImageDiffError::DimensionMismatch {
                expected: 4,
                found: 8
            })
        );
    }

    // MSE is symmetric ? ( mse(a, b) == mse(b, a) )
    #[quickcheck]
    fn prop_mse_symmetric(mut a: Vec<u8>, mut b: Vec<u8>) -> TestResult {
        let len = a.len().min(b.len());
        if len == 0 {
            return TestResult::discard();
        }
        a.truncate(len);
        b.truncate(len);
        let forward = mse(&a, &b).unwrap();
        let backward = mse(&b, &a).unwrap();
        TestResult::from_bool((forward - backward).abs() < 1e-12)
    }

    // MSE is always non-negative.
    #[quickcheck]
    fn prop_mse_non_negative(mut a: Vec<u8>, mut b: Vec<u8>) -> TestResult {
        let len = a.len().min(b.len());
        if len == 0 {
            return TestResult::discard();
        }
        a.truncate(len);
        b.truncate(len);
        TestResult::from_bool(mse(&a, &b).unwrap() >= 0.0)
    }

    // MSE is bounded by 255² = 65025 for 8-bit buffers.
    #[quickcheck]
    fn prop_mse_bounded(mut a: Vec<u8>, mut b: Vec<u8>) -> TestResult {
        let len = a.len().min(b.len());
        if len == 0 {
            return TestResult::discard();
        }
        a.truncate(len);
        b.truncate(len);
        TestResult::from_bool(mse(&a, &b).unwrap() <= 65025.0)
    }

    // PSNR is always >= 0 (or infinity) for valid inputs.
    #[quickcheck]
    fn prop_psnr_non_negative(mut a: Vec<u8>, mut b: Vec<u8>) -> TestResult {
        let len = a.len().min(b.len());
        if len == 0 {
            return TestResult::discard();
        }
        a.truncate(len);
        b.truncate(len);
        let val = psnr(&a, &b).unwrap();
        TestResult::from_bool(val >= 0.0)
    }

    #[test]
    fn snapshot_mse_known_value() {
        let black = vec![0u8; 4];
        let white = vec![255u8; 4];
        let result = mse(&black, &white).unwrap();
        let output = format!("MSE  = {result:.6}");
        insta::assert_snapshot!(output);
    }

    #[test]
    fn snapshot_psnr_known_value() {
        let black = vec![0u8; 4];
        let white = vec![255u8; 4];
        let result = psnr(&black, &white).unwrap();
        let output = if result.is_infinite() {
            "PSNR = ∞  (identical images)".to_string()
        } else {
            format!("PSNR = {result:.4} dB")
        };
        insta::assert_snapshot!(output);
    }

    #[test]
    fn snapshot_psnr_identical() {
        let buf = vec![128u8; 64];
        let result = psnr(&buf, &buf).unwrap();
        let output = if result.is_infinite() {
            "PSNR = ∞  (identical images)".to_string()
        } else {
            format!("PSNR = {result:.4} dB")
        };
        insta::assert_snapshot!(output);
    }

    // =========================================================================
    // Floating-point instability surprises harness
    //
    // Both the scalar and SIMD paths accumulate in u64, so the results should
    // be bit-identical.  These tests verify that the auto-dispatched `mse`
    // (which may use SSE2/AVX2/AVX-512BW at runtime) agrees with the pure-
    // software `mse_scalar` across a range of buffer sizes and patterns.
    // =========================================================================

    /// Check that mse (auto-dispatched) and mse_scalar agree exactly.
    fn assert_simd_matches_scalar(a: &[u8], b: &[u8]) {
        let simd = mse(a, b).unwrap();
        let scalar = mse_scalar(a, b).unwrap();
        assert!(
            (simd - scalar).abs() < 1e-15,
            "SIMD ({simd}) ≠ scalar ({scalar}); diff = {}",
            (simd - scalar).abs()
        );
    }

    // Boundary sizes around SIMD vector widths.
    const BOUNDARY_SIZES: &[usize] = &[
        0, 1, 7, 8, 15, 16, 17, 23, 24, 31, 32, 33, 47, 48, 63, 64, 65, 127, 128, 129, 255, 256,
    ];

    fn fill_pattern(buf: &mut [u8], seed: u8) {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = seed.wrapping_add(i as u8);
        }
    }

    #[test]
    fn simd_vs_scalar_boundary_sizes_identical() {
        for &size in BOUNDARY_SIZES {
            if size == 0 {
                assert_eq!(
                    mse_scalar(&[], &[]),
                    Err(ImageDiffError::EmptyImage),
                    "empty size"
                );
                assert_eq!(mse(&[], &[]), Err(ImageDiffError::EmptyImage), "empty size");
                continue;
            }
            let buf = vec![42u8; size];
            assert_simd_matches_scalar(&buf, &buf);
        }
    }

    #[test]
    fn simd_vs_scalar_boundary_sizes_black_white() {
        for &size in BOUNDARY_SIZES {
            if size == 0 {
                continue;
            }
            let black = vec![0u8; size];
            let white = vec![255u8; size];
            assert_simd_matches_scalar(&black, &white);
        }
    }

    #[test]
    fn simd_vs_scalar_boundary_sizes_pattern() {
        for &size in BOUNDARY_SIZES {
            if size == 0 {
                continue;
            }
            let mut a = vec![0u8; size];
            let mut b = vec![0u8; size];
            fill_pattern(&mut a, 100);
            fill_pattern(&mut b, 200);
            assert_simd_matches_scalar(&a, &b);
        }
    }

    // Randomised harness — runs only on x86-64 where SIMD is active.
    #[quickcheck]
    fn prop_mse_simd_matches_scalar(mut a: Vec<u8>, mut b: Vec<u8>) -> TestResult {
        let len = a.len().min(b.len());
        if len == 0 {
            return TestResult::discard();
        }
        a.truncate(len);
        b.truncate(len);
        let simd = mse(&a, &b).unwrap();
        let scalar = mse_scalar(&a, &b).unwrap();
        TestResult::from_bool((simd - scalar).abs() < 1e-15)
    }

    #[test]
    fn simd_vs_scalar_large_buffer() {
        let size = 1_048_576; // 1 MiB
        let mut a = vec![0u8; size];
        let mut b = vec![0u8; size];
        // Use non-trivial data to exercise the full SIMD pipeline.
        for i in 0..size {
            a[i] = (i & 0xFF) as u8;
            b[i] = (255 - (i & 0xFF)) as u8;
        }
        assert_simd_matches_scalar(&a, &b);
    }

    #[test]
    fn simd_vs_scalar_gradient_vs_flat() {
        let size = 10_000;
        let mut gradient = vec![0u8; size];
        for i in 0..size {
            gradient[i] = (i % 256) as u8;
        }
        let flat = vec![128u8; size];
        assert_simd_matches_scalar(&gradient, &flat);
    }
}
