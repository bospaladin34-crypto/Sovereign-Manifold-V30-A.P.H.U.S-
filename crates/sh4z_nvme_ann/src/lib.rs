#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H14_T419` / Mainline `T437`):
//! `KuroANN` match-count-calibrated IVF partition prober with 4-slot software prefetch
//! lookahead, tombstone delta bitmap filtering, and `MedPsy` sub-2B `>= 4-bit` floor
//! + `300`-token soft reasoning budget clamp.

pub const KUROANN_PARTITIONS: usize = 256;
pub const KUROANN_LOOKAHEAD_SLOTS: usize = 4;
pub const MEDPSY_MIN_SUB2B_BITS: u8 = 4;
pub const MEDPSY_THINK_SOFT_CAP_TOKENS: u32 = 300;
pub const MEDPSY_THINK_HARD_CAP_TOKENS: u32 = 909;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KuroAnnCalibrationPlan {
    pub filter_match_ratio_permille: u32,
    pub calibrated_probes: usize,
    pub early_stop_quantile_pct: u32,
    pub prefetch_lookahead: usize,
    pub io_reduction_x_milli: u32,
}

/// Calibrates IVF partition probe count directly from pre-search filter selectivity (`KuroANN`).
pub fn calibrate_kuroann_probes(total_records: u32, matching_records: u32) -> KuroAnnCalibrationPlan {
    assert!(total_records > 0);
    assert!(matching_records <= total_records);
    let permille = ((matching_records as u64) * 1000 / (total_records as u64)) as u32;
    let (probes, quant_pct) = if permille >= 750 {
        (11usize, 92u32)
    } else if permille >= 250 {
        (16usize, 95u32)
    } else if permille >= 50 {
        (24usize, 97u32)
    } else {
        (32usize, 99u32)
    };
    let io_red_milli = ((KUROANN_PARTITIONS as u32) * 1000) / (probes as u32);
    KuroAnnCalibrationPlan {
        filter_match_ratio_permille: permille,
        calibrated_probes: probes,
        early_stop_quantile_pct: quant_pct,
        prefetch_lookahead: KUROANN_LOOKAHEAD_SLOTS,
        io_reduction_x_milli: io_red_milli,
    }
}

/// Enforces `MedPsy` sub-2B precision cliff (`bits >= 4` on active trunk; `< 4` allowed only on `> 2B` or MoE specialist banks).
#[inline]
pub fn medpsy_precision_admitted(model_params_millions: u32, weight_bits: u8, is_moe_specialist_bank: bool) -> bool {
    assert!(weight_bits > 0 && weight_bits <= 16);
    assert!(model_params_millions > 0);
    if model_params_millions < 2_000 && !is_moe_specialist_bank {
        weight_bits >= MEDPSY_MIN_SUB2B_BITS
    } else {
        weight_bits >= 2
    }
}

/// Soft overlong-response token clamp (`MedPsy` `3.25x` reasoning length compression).
#[inline]
pub fn clamp_edge_reasoning_budget(requested_tokens: u32) -> (u32, u32) {
    assert!(requested_tokens <= 1_048_576);
    let soft = requested_tokens.min(MEDPSY_THINK_SOFT_CAP_TOKENS);
    let hard = requested_tokens.min(MEDPSY_THINK_HARD_CAP_TOKENS);
    (soft, hard)
}

/// Exact INT8 `128D` `SH4Z` top-`K` partition search with tombstone filtering.
pub fn search_sh4z_128d_top10(
    query: &[i8; 128],
    records: &[([i8; 128], bool)],
    max_eval: usize,
) -> ([usize; 10], usize) {
    assert!(!records.is_empty());
    assert!(max_eval > 0);
    let mut best_scores = [i32::MIN; 10];
    let mut best_ids = [usize::MAX; 10];
    let limit = records.len().min(max_eval);
    let mut evaluated = 0usize;

    let mut i = 0usize;
    while i < limit {
        let (ref vec128, tombstoned) = records[i];
        if !tombstoned {
            evaluated += 1;
            let mut dot: i32 = 0;
            let mut d = 0usize;
            while d < 128 {
                dot += (query[d] as i32) * (vec128[d] as i32);
                d += 1;
            }
            if dot > best_scores[9] {
                let mut pos = 9usize;
                while pos > 0 && dot > best_scores[pos - 1] {
                    best_scores[pos] = best_scores[pos - 1];
                    best_ids[pos] = best_ids[pos - 1];
                    pos -= 1;
                }
                best_scores[pos] = dot;
                best_ids[pos] = i;
            }
        }
        i += 1;
    }
    (best_ids, evaluated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kuroann_calibration_and_medpsy_floor() {
        let plan = calibrate_kuroann_probes(32_768, 30_720);
        assert_eq!(plan.calibrated_probes, 11);
        assert!(plan.io_reduction_x_milli >= 23_000);

        assert!(!medpsy_precision_admitted(51, 3, false));
        assert!(medpsy_precision_admitted(51, 4, false));
        assert!(medpsy_precision_admitted(51, 2, true));

        let (soft, hard) = clamp_edge_reasoning_budget(2_953);
        assert_eq!(soft, 300);
        assert_eq!(hard, 909);
    }
}
