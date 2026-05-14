use crate::mse::mse;
use crate::psnr::psnr;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = computeMSE)]
pub fn compute_mse(a: &[u8], b: &[u8]) -> Result<f64, JsValue> {
    mse(a, b).map_err(|e| JsValue::from(js_sys::Error::new(&e.to_string())))
}

#[wasm_bindgen(js_name = computePSNR)]
pub fn compute_psnr(a: &[u8], b: &[u8]) -> Result<f64, JsValue> {
    psnr(a, b).map_err(|e| JsValue::from(js_sys::Error::new(&e.to_string())))
}
