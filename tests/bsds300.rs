use std::fs;
use std::path::Path;

// rng
struct Xorshift64(u64);

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform f64 in [0, 1).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
}

fn add_salt_and_pepper(pixels: &mut [u8], p: f64, rng: &mut Xorshift64) {
    for byte in pixels.iter_mut() {
        if rng.next_f64() < p {
            *byte = if rng.next_f64() < 0.5 { 0 } else { 255 };
        }
    }
}

/// expected MSE For Salt & Pepper Noise, for each byte with original
/// value v at noise probability p:
///   - with probability p/2: set to 0,   squared error = v²
///   - with probability p/2: set to 255, squared error = (255-v)²
///   - with probability 1-p: unchanged,  squared error = 0
///
///   E[MSE] = p / (2*N) * sum (v² + (255-v)²)

fn expected_salt_pepper_mse(pixels: &[u8], p: f64) -> f64 {
    let mut sum_sq: u64 = 0;
    for &byte in pixels {
        let v = byte as u64;
        sum_sq += v * v + (255 - v) * (255 - v);
    }
    p * sum_sq as f64 / (2.0 * pixels.len() as f64)
}

#[test]
fn bsds300_noise_test() -> Result<(), Box<dyn std::error::Error>> {
    let ids_path = Path::new("data/BSDS300/iids_test.txt");
    let ids_content = fs::read_to_string(ids_path)?;

    let mut rng = Xorshift64::new(42);
    let mut results = Vec::new();

    for line in ids_content.lines() {
        let id = line.trim();
        if id.is_empty() {
            continue;
        }

        let img_path = format!("data/BSDS300/images/test/{id}.jpg");
        let img = image::ImageReader::open(&img_path)?.decode()?;
        let original = img.into_rgba8().into_raw();
        let mut noisy = original.clone();

        let noise_pct = rng.next_f64() * 0.20;
        add_salt_and_pepper(&mut noisy, noise_pct, &mut rng);

        let mse_val = image_diff::mse(&original, &noisy)?;
        let psnr_val = image_diff::psnr(&original, &noisy)?;

        let expected_mse = expected_salt_pepper_mse(&original, noise_pct);
        let rel_tol = 0.05;
        let abs_tol = 1.0;
        let abs_err = (mse_val - expected_mse).abs();
        let rel_err = abs_err / expected_mse.max(1.0);
        assert!(
            rel_err <= rel_tol || abs_err <= abs_tol,
            "MSE {mse_val:.4} deviates from expected {expected_mse:.4} by {:.2}% for image {id} at {:.2}% noise",
            rel_err * 100.0,
            noise_pct * 100.0
        );

        if mse_val > 0.0 {
            let expected_psnr = 10.0 * (65025.0 / mse_val).log10();
            assert!(
                (psnr_val - expected_psnr).abs() < 1e-9,
                "PSNR {psnr_val} should equal 10*log'10' (255²/MSE) = {expected_psnr} for image {id}"
            );
        } else {
            assert!(
                psnr_val.is_infinite(),
                "MSE of 0 should give infinite PSNR, got {psnr_val} for image {id}"
            );
        }

        let mse_display = format!("{mse_val:.4}");
        let psnr_display = if psnr_val.is_infinite() {
            "\u{221e}".to_string()
        } else {
            format!("{psnr_val:.4} dB")
        };

        results.push(format!(
            "  {id}: MSE = {mse_display}, PSNR = {psnr_display}, noise = {:.2}%",
            noise_pct * 100.0
        ));
    }

    let snapshot = format!("[BSDS300 Real-Image Noise Test]\n{}\n", results.join("\n"));
    eprintln!("current test results are {:#?}", &snapshot);
    insta::assert_snapshot!(snapshot);

    Ok(())
}
