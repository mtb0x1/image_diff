use crate::mse::mse;
use crate::psnr::psnr;
use crate::{mse_similarity, psnr_similarity};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct MetricResult {
    value: f64,
    similarity: f64,
}

#[wasm_bindgen]
impl MetricResult {
    #[wasm_bindgen(getter)]
    pub fn value(&self) -> f64 {
        self.value
    }
    #[wasm_bindgen(getter)]
    pub fn similarity(&self) -> f64 {
        self.similarity
    }
}

#[wasm_bindgen(js_name = computeMSE)]
pub fn compute_mse(a: &[u8], b: &[u8]) -> Result<MetricResult, JsValue> {
    let v = mse(a, b).map_err(|e| JsValue::from(js_sys::Error::new(&e.to_string())))?;
    let sim = mse_similarity(v);
    Ok(MetricResult {
        value: v,
        similarity: sim,
    })
}

#[wasm_bindgen(js_name = computePSNR)]
pub fn compute_psnr(a: &[u8], b: &[u8]) -> Result<MetricResult, JsValue> {
    let v = psnr(a, b).map_err(|e| JsValue::from(js_sys::Error::new(&e.to_string())))?;
    let sim = psnr_similarity(v);
    Ok(MetricResult {
        value: v,
        similarity: sim,
    })
}
