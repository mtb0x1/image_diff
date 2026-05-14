use crate::error::ImageDiffError;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{__m128i, __m256i, __m512i};

pub fn mse_simd(a: &[u8], b: &[u8]) -> Result<f64, ImageDiffError> {
    if a.is_empty() {
        return Err(ImageDiffError::EmptyImage);
    }
    if a.len() != b.len() {
        return Err(ImageDiffError::DimensionMismatch {
            expected: a.len(),
            found: b.len(),
        });
    }

    Ok(dispatch_inner(a, b))
}

pub fn dispatch_unchecked(a: &[u8], b: &[u8]) -> f64 {
    dispatch_inner(a, b)
}

fn dispatch_inner(a: &[u8], b: &[u8]) -> f64 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512bw") {
            return unsafe { mse_avx512bw(a, b) };
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            return unsafe { mse_avx2(a, b) };
        }
        return mse_sse2_inner(a, b);
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        let len = a.len();
        let mut sum: u64 = 0;
        for i in 0..len {
            let diff = a[i] as i32 - b[i] as i32;
            sum += (diff * diff) as u64;
        }
        sum as f64 / len as f64
    }
}


#[cfg(target_arch = "x86_64")]
fn mse_sse2_inner(a: &[u8], b: &[u8]) -> f64 {
    use std::arch::x86_64::*;

    let len = a.len();
    let mut i = 0;
    let mut sum: u64 = 0;

    while i + 16 <= len {
        let va = unsafe { _mm_loadu_si128(a.as_ptr().add(i) as *const __m128i) };
        let vb = unsafe { _mm_loadu_si128(b.as_ptr().add(i) as *const __m128i) };

        let zero = unsafe { _mm_setzero_si128() };
        let a_lo = unsafe { _mm_unpacklo_epi8(va, zero) };
        let a_hi = unsafe { _mm_unpackhi_epi8(va, zero) };
        let b_lo = unsafe { _mm_unpacklo_epi8(vb, zero) };
        let b_hi = unsafe { _mm_unpackhi_epi8(vb, zero) };

        let d_lo = unsafe { _mm_sub_epi16(a_lo, b_lo) };
        let d_hi = unsafe { _mm_sub_epi16(a_hi, b_hi) };

        let s_lo = unsafe { _mm_madd_epi16(d_lo, d_lo) };
        let s_hi = unsafe { _mm_madd_epi16(d_hi, d_hi) };

        sum += unsafe { flatten_epi32_sse(_mm_add_epi32(s_lo, s_hi)) };

        i += 16;
    }

    while i < len {
        let diff = a[i] as i32 - b[i] as i32;
        sum += (diff * diff) as u64;
        i += 1;
    }

    sum as f64 / len as f64
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn flatten_epi32_sse(v: __m128i) -> u64 {
    use std::arch::x86_64::*;
    let hi = unsafe { _mm_unpackhi_epi64(v, v) };
    let s = unsafe { _mm_add_epi32(v, hi) };
    let shuf = unsafe { _mm_shuffle_epi32(s, 0b01_01_01_01) };
    let tot = unsafe { _mm_add_epi32(s, shuf) };
    unsafe { _mm_cvtsi128_si32(tot) as u64 }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn mse_avx2(a: &[u8], b: &[u8]) -> f64 {
    use std::arch::x86_64::*;

    let len = a.len();
    let mut i = 0;
    let mut acc = _mm256_setzero_si256();
    let mut sum: u64 = 0;

    while i + 32 <= len {
        let va = unsafe { _mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i) };
        let vb = unsafe { _mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i) };

        let zero = _mm256_setzero_si256();
        let a_lo = _mm256_unpacklo_epi8(va, zero);
        let a_hi = _mm256_unpackhi_epi8(va, zero);
        let b_lo = _mm256_unpacklo_epi8(vb, zero);
        let b_hi = _mm256_unpackhi_epi8(vb, zero);

        let d_lo = _mm256_sub_epi16(a_lo, b_lo);
        let d_hi = _mm256_sub_epi16(a_hi, b_hi);

        let s_lo = _mm256_madd_epi16(d_lo, d_lo);
        let s_hi = _mm256_madd_epi16(d_hi, d_hi);

        acc = _mm256_add_epi32(acc, s_lo);
        acc = _mm256_add_epi32(acc, s_hi);

        i += 32;

        // Flush to u64 every 2048 chunks (64 KB) to avoid i32 overflow.
        if i & 0xFFFF == 0 {
            sum += flatten_epi32_avx(acc);
            acc = _mm256_setzero_si256();
        }
    }

    sum += flatten_epi32_avx(acc);

    while i < len {
        let diff = a[i] as i32 - b[i] as i32;
        sum += (diff * diff) as u64;
        i += 1;
    }

    sum as f64 / len as f64
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn flatten_epi32_avx(v: __m256i) -> u64 {
    use std::arch::x86_64::*;
    let hi = unsafe { _mm256_extracti128_si256(v, 1) };
    let lo = unsafe { _mm256_castsi256_si128(v) };
    let sum = unsafe { _mm_add_epi32(lo, hi) };
    flatten_epi32_sse(sum)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512bw")]
unsafe fn mse_avx512bw(a: &[u8], b: &[u8]) -> f64 {
    use std::arch::x86_64::*;

    let len = a.len();
    let mut i = 0;
    let mut acc = _mm512_setzero_si512();
    let mut sum: u64 = 0;

    while i + 64 <= len {
        let va = unsafe { _mm512_loadu_si512(a.as_ptr().add(i) as *const __m512i) };
        let vb = unsafe { _mm512_loadu_si512(b.as_ptr().add(i) as *const __m512i) };

        let zero = _mm512_setzero_si512();
        let a_lo = _mm512_unpacklo_epi8(va, zero);
        let a_hi = _mm512_unpackhi_epi8(va, zero);
        let b_lo = _mm512_unpacklo_epi8(vb, zero);
        let b_hi = _mm512_unpackhi_epi8(vb, zero);

        let d_lo = _mm512_sub_epi16(a_lo, b_lo);
        let d_hi = _mm512_sub_epi16(a_hi, b_hi);

        let s_lo = _mm512_madd_epi16(d_lo, d_lo);
        let s_hi = _mm512_madd_epi16(d_hi, d_hi);

        acc = _mm512_add_epi32(acc, s_lo);
        acc = _mm512_add_epi32(acc, s_hi);

        i += 64;

        // Flush every 2048 chunks (128 KB) for AVX-512.
        if i & 0x1FFFF == 0 {
            sum += flatten_epi32_512(acc);
            acc = _mm512_setzero_si512();
        }
    }

    sum += flatten_epi32_512(acc);

    while i < len {
        let diff = a[i] as i32 - b[i] as i32;
        sum += (diff * diff) as u64;
        i += 1;
    }

    sum as f64 / len as f64
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn flatten_epi32_512(v: __m512i) -> u64 {
    use std::arch::x86_64::*;
    unsafe { _mm512_reduce_add_epi32(v) as u64 }
}
