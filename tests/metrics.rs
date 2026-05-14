#[cfg(test)]
mod tests {
    use image_diff::{ImageDiffError, mse, psnr};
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
}
