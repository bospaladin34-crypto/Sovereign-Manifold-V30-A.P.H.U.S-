#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H14_T420` / Mainline `T438`):
//! Zero-Python Rust TigerStyle + `0xSero` Interleaved `Control A1 -> Candidate B -> Control A2`
//! Bootstrap `95% CI` Benchmark Evaluator, Hardware Roofline Model, and Shingle Loop Detector.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HardwareRooflineProfile {
    pub name: &'static str,
    pub mem_bw_gbps_milli: u64,
    pub peak_int8_gops_milli: u64,
    pub subgroup_size: u32,
}

pub const ROOFLINE_GARLOCK00_RTX3050: HardwareRooflineProfile = HardwareRooflineProfile {
    name: "garlock00_rtx3050_sm86_6gb",
    mem_bw_gbps_milli: 168_000,
    peak_int8_gops_milli: 2_342_000,
    subgroup_size: 32,
};

pub const ROOFLINE_PIXEL10_POWERVR_SG128: HardwareRooflineProfile = HardwareRooflineProfile {
    name: "pixel10_powervr_dxt_48_1536_sg128",
    mem_bw_gbps_milli: 64_000,
    peak_int8_gops_milli: 524_690,
    subgroup_size: 128,
};

pub const ROOFLINE_PIXEL10_BUENOS_TPU: HardwareRooflineProfile = HardwareRooflineProfile {
    name: "pixel10_buenos_edgetpu_36500000",
    mem_bw_gbps_milli: 64_000,
    peak_int8_gops_milli: 4_543_260,
    subgroup_size: 128,
};

pub const ROOFLINE_PIXEL8_MALI_SG16: HardwareRooflineProfile = HardwareRooflineProfile {
    name: "pixel8_mali_g715_mc7_sg16",
    mem_bw_gbps_milli: 51_200,
    peak_int8_gops_milli: 1_213_150,
    subgroup_size: 16,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbaVerdict {
    pub median_ctl_ns: u64,
    pub median_cand_ns: u64,
    pub speedup_milli: u64,
    pub ci95_low_milli: u64,
    pub ci95_high_milli: u64,
    pub aba_win: bool,
    pub hub_server_active: bool,
}

/// Computes analytical roofline bound in nanoseconds (`max(t_mem, t_comp)` at 50% practical compute ceiling).
pub fn compute_roofline_floor_ns(
    profile: &HardwareRooflineProfile,
    bytes_per_step: u64,
    ops_per_step: u64,
) -> (u64, bool) {
    assert!(profile.mem_bw_gbps_milli > 0);
    assert!(profile.peak_int8_gops_milli > 0);
    let t_mem_ns = (bytes_per_step * 1_000) / profile.mem_bw_gbps_milli;
    let half_peak_milli = (profile.peak_int8_gops_milli / 2).max(1);
    let t_comp_ns = (ops_per_step * 1_000) / half_peak_milli;
    let bandwidth_bound = t_mem_ns >= t_comp_ns;
    (t_mem_ns.max(t_comp_ns), bandwidth_bound)
}

fn sort_u64_slice(buf: &mut [u64]) {
    let n = buf.len();
    let mut i = 1usize;
    while i < n {
        let key = buf[i];
        let mut j = i;
        while j > 0 && buf[j - 1] > key {
            buf[j] = buf[j - 1];
            j -= 1;
        }
        buf[j] = key;
        i += 1;
    }
}

/// Evaluates `>= 6` interleaved `(ctl_a1 + ctl_a2)/2` vs `cand_b` samples with deterministic 512-resample bootstrap `95% CI`.
pub fn evaluate_interleaved_aba(
    ctl_a1_ns: &[u64; 7],
    cand_b_ns: &[u64; 7],
    ctl_a2_ns: &[u64; 7],
    hub_server_active: bool,
) -> AbaVerdict {
    let mut ctl_mid = [0u64; 7];
    let mut cand_cp = *cand_b_ns;
    let mut ratios_milli = [0u64; 7];
    let mut i = 0usize;
    while i < 7 {
        assert!(cand_b_ns[i] > 0);
        ctl_mid[i] = (ctl_a1_ns[i] + ctl_a2_ns[i]) / 2;
        ratios_milli[i] = (ctl_mid[i] * 1_000) / cand_b_ns[i];
        i += 1;
    }

    let mut ctl_sorted = ctl_mid;
    sort_u64_slice(&mut ctl_sorted);
    sort_u64_slice(&mut cand_cp);
    let med_ctl = ctl_sorted[3];
    let med_cand = cand_cp[3].max(1);
    let speedup_milli = (med_ctl * 1_000) / med_cand;

    // 512 deterministic SplitMix64 bootstrap resamples of sample medians
    let mut boot = [0u64; 512];
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut b = 0usize;
    while b < 512 {
        let mut pick = [0u64; 7];
        let mut k = 0usize;
        while k < 7 {
            seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            let idx = ((z ^ (z >> 31)) % 7) as usize;
            pick[k] = ratios_milli[idx];
            k += 1;
        }
        sort_u64_slice(&mut pick);
        boot[b] = pick[3];
        b += 1;
    }
    sort_u64_slice(&mut boot);
    let ci_low = boot[12];   // 2.5th percentile
    let ci_high = boot[499]; // 97.5th percentile

    AbaVerdict {
        median_ctl_ns: med_ctl,
        median_cand_ns: med_cand,
        speedup_milli,
        ci95_low_milli: ci_low,
        ci95_high_milli: ci_high,
        aba_win: ci_low > 1_000,
        hub_server_active,
    }
}

/// Detects degenerate token-generation loops via 4-gram shingle uniqueness ratio (`< 350` permille => loop).
pub fn detect_4gram_shingle_loop(tokens: &[u32]) -> (u32, bool) {
    assert!(tokens.len() <= 65_536);
    if tokens.len() < 8 {
        return (1_000, false);
    }
    let total = tokens.len() - 3;
    let mut hashes = vec![0u64; total];
    let mut i = 0usize;
    while i < total {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for off in 0..4 {
            h ^= tokens[i + off] as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        hashes[i] = h;
        i += 1;
    }
    hashes.sort_unstable();
    hashes.dedup();
    let ratio_permille = ((hashes.len() as u64) * 1_000 / (total as u64)) as u32;
    (ratio_permille, ratio_permille < 350)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aba_bootstrap_and_shingle_detector() {
        let a1 = [2000, 2050, 1980, 2010, 2020, 1990, 2030];
        let b = [800, 810, 795, 805, 800, 790, 815];
        let a2 = [2010, 2020, 2000, 1995, 2015, 2005, 2025];
        let v = evaluate_interleaved_aba(&a1, &b, &a2, false);
        assert!(v.aba_win);
        assert!(v.speedup_milli > 2_400);

        let looped = [7u32; 32];
        let (_, caught) = detect_4gram_shingle_loop(&looped);
        assert!(caught);
    }
}
