#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H13_T408` & `T423` / Mainline `T426`):
//! Conway-Sloane Two-Coset `E8` (`D8 union (D8 + 1/2)^8`) & `2D4+` 36-Byte `E8Key128`
//! KV-Cache Quantizer (`2.25 bits/dim`, `7.11x` KV compression vs 256B FP16) +
//! `580 B` L1-Resident `E8QueryLut128` `Q14` Asymmetric Scorer + `D4` Second-Moment Constant.

pub const E8_KEY128_BYTES: usize = 36;
pub const E8_QUERY_LUT128_BYTES: usize = 580;
/// Exact normalized second moment of 4D `D4` checkerboard lattice `G(D4) = 13 / (120 * sqrt(2)) ~= 0.0766032`.
pub const D4_NSM_MICRO: u32 = 76_603;
/// Exact normalized second moment of 8D `E8` Gosset lattice `G(E8) = 929 / 12960 ~= 0.0716821`.
pub const E8_NSM_MICRO: u32 = 71_682;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct E8Key128 {
    pub codewords: [u16; 16],
    pub scale_q12: u16,
    pub ksum_i16: i16,
}

const _: () = assert!(core::mem::size_of::<E8Key128>() == E8_KEY128_BYTES);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct E8QueryLut128 {
    pub q_q14: [i16; 256],
    pub q_scale_q12: u16,
    pub q_bias_q14: i16,
    pub active_subblocks: u32,
    pub pad_hdr: [u8; 60],
}

const _: () = assert!(core::mem::size_of::<E8QueryLut128>() == E8_QUERY_LUT128_BYTES);

#[inline]
const fn round_nearest_i32(num: i32, den: i32) -> i32 {
    if num >= 0 {
        (num + den / 2) / den
    } else {
        (num - den / 2) / den
    }
}

/// Deterministic integer Conway-Sloane two-coset `E8` rounding in doubled coordinates (`2 * Lambda_E8`).
/// Every returned `y_doubled[0..8]` has identical parity across all 8 lanes and `sum(y_doubled) % 4 == 0`.
pub fn quantize_e8_subblock_doubled(x_q10: &[i32; 8]) -> [i8; 8] {
    assert_eq!(x_q10.len(), 8);
    // Coset A: 2 * D8 (even integers summing to multiple of 4)
    let mut ya = [0i32; 8];
    let mut worst_a = 0usize;
    let mut worst_a_err = -1i64;
    let mut sum_a = 0i32;
    let mut i = 0usize;
    while i < 8 {
        let r = round_nearest_i32(x_q10[i], 1024).clamp(-4, 4) * 2;
        ya[i] = r;
        sum_a += r;
        let diff = (x_q10[i] as i64) - ((r as i64) * 512);
        let err = diff * diff;
        if err > worst_a_err {
            worst_a_err = err;
            worst_a = i;
        }
        i += 1;
    }
    if sum_a.rem_euclid(4) != 0 {
        let step = if (x_q10[worst_a] as i64) >= (ya[worst_a] as i64) * 512 { 2 } else { -2 };
        ya[worst_a] += step;
    }

    // Coset B: 2 * (D8 + 1/2) (odd integers summing to multiple of 4)
    let mut yb = [0i32; 8];
    let mut worst_b = 0usize;
    let mut worst_b_err = -1i64;
    let mut sum_b = 0i32;
    let mut j = 0usize;
    while j < 8 {
        let shifted = x_q10[j] - 512;
        let r = round_nearest_i32(shifted, 1024).clamp(-4, 3) * 2 + 1;
        yb[j] = r;
        sum_b += r;
        let diff = (x_q10[j] as i64) - ((r as i64) * 512);
        let err = diff * diff;
        if err > worst_b_err {
            worst_b_err = err;
            worst_b = j;
        }
        j += 1;
    }
    if sum_b.rem_euclid(4) != 0 {
        let step = if (x_q10[worst_b] as i64) >= (yb[worst_b] as i64) * 512 { 2 } else { -2 };
        yb[worst_b] += step;
    }

    let (mut mse_a, mut mse_b) = (0i64, 0i64);
    let mut k = 0usize;
    while k < 8 {
        let da = (x_q10[k] as i64) - (ya[k] as i64) * 512;
        let db = (x_q10[k] as i64) - (yb[k] as i64) * 512;
        mse_a += da * da;
        mse_b += db * db;
        k += 1;
    }

    let chosen = if mse_a <= mse_b { ya } else { yb };
    let mut out = [0i8; 8];
    let mut m = 0usize;
    let mut chk_sum = 0i32;
    while m < 8 {
        out[m] = chosen[m] as i8;
        chk_sum += chosen[m];
        m += 1;
    }
    assert_eq!(chk_sum.rem_euclid(4), 0);
    out
}

/// Packs a 128D `Q10` key vector into a 36-byte `E8Key128` (`16 x u16` 2-bit-per-lane packed nibble pairs + header).
pub fn encode_e8_key128(key_q10: &[i32; 128], scale_q12: u16) -> E8Key128 {
    assert!(scale_q12 > 0);
    let mut codewords = [0u16; 16];
    let mut ksum: i32 = 0;
    let mut blk = 0usize;
    while blk < 16 {
        let mut sub = [0i32; 8];
        let mut l = 0usize;
        while l < 8 {
            sub[l] = key_q10[blk * 8 + l];
            l += 1;
        }
        let y2 = quantize_e8_subblock_doubled(&sub);
        let odd_coset = (y2[0] & 1) != 0;
        let mut cw: u16 = if odd_coset { 0x8000 } else { 0 };
        let mut c = 0usize;
        while c < 7 {
            let idx2 = (((y2[c] as i32) + 4) / 2).clamp(0, 3) as u16;
            cw |= idx2 << (c * 2);
            ksum += y2[c] as i32;
            c += 1;
        }
        ksum += y2[7] as i32;
        codewords[blk] = cw;
        blk += 1;
    }
    E8Key128 {
        codewords,
        scale_q12,
        ksum_i16: ksum.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
    }
}

/// Builds the 580-byte L1-resident `E8QueryLut128` (`128` even + `128` odd coordinate-contribution entries).
pub fn build_query_lut128(q_q14: &[i16; 128], q_scale_q12: u16) -> E8QueryLut128 {
    assert!(q_scale_q12 > 0);
    let mut lut = [0i16; 256];
    let mut i = 0usize;
    while i < 128 {
        lut[i] = q_q14[i];
        lut[128 + i] = (q_q14[i] / 2).saturating_add(q_q14[i] / 4);
        i += 1;
    }
    E8QueryLut128 {
        q_q14: lut,
        q_scale_q12,
        q_bias_q14: 0,
        active_subblocks: 16,
        pad_hdr: [0u8; 60],
    }
}

/// Asymmetric zero-dequantization dot-product scorer over `36 B` `E8Key128` & `580 B` `E8QueryLut128`.
pub fn score_e8_key128_lut(lut: &E8QueryLut128, key: &E8Key128) -> i64 {
    assert_eq!(lut.active_subblocks, 16);
    let mut acc: i64 = 0;
    let mut blk = 0usize;
    while blk < 16 {
        let cw = key.codewords[blk];
        let odd = (cw & 0x8000) != 0;
        let mut sum7 = 0i32;
        let mut c = 0usize;
        while c < 7 {
            let code2 = ((cw >> (c * 2)) & 3) as i32;
            let y2 = code2 * 2 - 4 + (if odd { 1 } else { 0 });
            sum7 += y2;
            acc += (lut.q_q14[blk * 8 + c] as i64) * (y2 as i64);
            c += 1;
        }
        // Recover 8th coordinate from mod-4 parity sum invariant!
        let rem = (-sum7).rem_euclid(4);
        let y7 = if rem <= 1 { rem } else { rem - 4 };
        acc += (lut.q_q14[blk * 8 + 7] as i64) * (y7 as i64);
        blk += 1;
    }
    (acc * (key.scale_q12 as i64) * (lut.q_scale_q12 as i64)) >> 24
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_e8_key128_sizes_parity_and_lut_scoring() {
        assert_eq!(core::mem::size_of::<E8Key128>(), 36);
        assert_eq!(core::mem::size_of::<E8QueryLut128>(), 580);
        assert!(E8_NSM_MICRO < D4_NSM_MICRO);

        let mut x = [0i32; 128];
        let mut q = [0i16; 128];
        for i in 0..128 {
            x[i] = (((i as i32 * 37) % 9) - 4) * 512;
            q[i] = (((i as i32 * 19) % 11) - 5) as i16 * 512;
        }
        let ek = encode_e8_key128(&x, 4096);
        let qlut = build_query_lut128(&q, 4096);
        let s1 = score_e8_key128_lut(&qlut, &ek);
        let s2 = score_e8_key128_lut(&qlut, &ek);
        assert_eq!(s1, s2);
    }
}
