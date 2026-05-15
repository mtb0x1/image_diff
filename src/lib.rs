pub mod butteraugli;
pub mod error;
pub mod mse;
pub mod psnr;
pub mod simd;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

pub use butteraugli::butteraugli;
pub use error::ImageDiffError;
pub use mse::{mse, mse_scalar};
pub use psnr::psnr;

const MAX_MSE: f64 = 255.0 * 255.0;
const MAX_VAL: f64 = 255.0;

pub fn mse_similarity(mse_val: f64) -> f64 {
    1.0 - (mse_val / MAX_MSE)
}

pub fn psnr_similarity(psnr_val: f64) -> f64 {
    if psnr_val.is_infinite() {
        return 1.0;
    }
    let mse_eq = MAX_VAL * MAX_VAL / 10.0_f64.powf(psnr_val / 10.0);
    1.0 - (mse_eq / MAX_MSE)
}
