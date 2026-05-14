pub mod error;
pub mod mse;
pub mod psnr;
pub mod simd;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

pub use error::ImageDiffError;
pub use mse::{mse, mse_scalar};
pub use psnr::psnr;
