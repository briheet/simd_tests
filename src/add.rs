use std::simd::{Simd, num::SimdUint, u32x8};

/// Scalar addition - prevent auto-vectorization with volatile read
#[inline(never)]
pub fn normal_addition(v: &[u32]) -> u32 {
    let mut ans: u32 = 0;
    for &num in v {
        ans = std::hint::black_box(ans.wrapping_add(num));
    }
    ans
}

/// Explicit SIMD addition using 8-wide vectors
pub fn simd_addition(v: &[u32]) -> u32 {
    let mut ans_simd_arr: u32x8 = Simd::splat(0);

    for chunk in v.chunks_exact(8) {
        let a: u32x8 = Simd::from_slice(chunk);
        ans_simd_arr += a;
    }

    let remainder = v.chunks_exact(8).remainder();
    let remain_sum: u32 = remainder.iter().sum();

    ans_simd_arr.reduce_sum() + remain_sum
}
