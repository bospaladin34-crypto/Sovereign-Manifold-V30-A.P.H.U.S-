#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H14_T421` & `T430` / Mainline `T439` + `v48`/`v57` Autonomy Spine):
//! Two-Gate Read-Back Autonomy Supervisor ("Read-Back Closes Write-Back") implementing:
//! 1. 128-Byte Cache-Line-Aligned Chained `ReceiptV1` 256-Slot Power-of-Two Static Ring,
//! 2. Innovation Residual (`e_t`) + Page's `CUSUM` Cumulative Waste (`S_t = max(0, S_{t-1} + cost(e_t) - drift)`),
//! 3. Lehman & Stanley `128D` `SH4Z` `k-NN` Novelty Trigger,
//! 4. `> 15%` Roofline-Headroom-Gated Stagnation Counter,
//! 5. Two-Mode Gate-2 Boundary (`Gate2Mode::ProposeOnly` vs `Gate2Mode::BoundedRuntimeSimplex`).

pub const RECEIPT_RING_CAP: usize = 256;
pub const MIN_ROOFLINE_HEADROOM_PCT: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate2Mode {
    /// Default for weights, source code, and schemas: logs chained proposal receipts only (`0` live mutation).
    ProposeOnly,
    /// Allowed strictly for reversible runtime knobs (`G-MTP` gamma, `Polymorph` slice, `SubTernary` OOD window, work-steal split).
    BoundedRuntimeSimplex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimplexDecision {
    StayQuietLogOnly,
    NoveltyDiagnosticCheck,
    ProposeCusumPatch,
    ProposeStagnationPatch,
    CommitVerifiedPatch,
    RejectFailedCandidate,
    SimplexRollback,
    HaltSpecTamper,
}

impl SimplexDecision {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StayQuietLogOnly => "stay_quiet_log_only",
            Self::NoveltyDiagnosticCheck => "novelty_diagnostic_ood_check",
            Self::ProposeCusumPatch => "gate1_propose_cusum_patch",
            Self::ProposeStagnationPatch => "gate1_propose_stagnation_patch",
            Self::CommitVerifiedPatch => "gate2_commit_verified_patch",
            Self::RejectFailedCandidate => "gate2_reject_failed_candidate",
            Self::SimplexRollback => "simplex_instant_rollback",
            Self::HaltSpecTamper => "halt_goodhart_spec_tamper",
        }
    }
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiptV1 {
    pub seq_id: u64,
    pub tool_id: u32,
    pub innovation_residual_q16: u32,
    pub cusum_waste_q16: u32,
    pub knn_novelty_q16: u32,
    pub stagnation_cycles: u16,
    pub active_gamma: u8,
    pub decision_code: u8,
    pub prev_chain_digest: [u8; 32],
    pub self_chain_digest: [u8; 32],
    pub reserved_pad: [u8; 36],
}

const _: () = assert!(core::mem::size_of::<ReceiptV1>() == 128);

pub struct SimplexReadbackSupervisor {
    pub ring: [ReceiptV1; RECEIPT_RING_CAP],
    pub head: usize,
    pub tail: usize,
    pub len: usize,
    pub seq_counter: u64,
    pub cusum_s_q16: u32,
    pub drift_allowance_q16: u32,
    pub cusum_threshold_q16: u32,
    pub novelty_threshold_q16: u32,
    pub stagnation_limit: u16,
    pub stagnation_count: u16,
    pub baseline_spec_hash: [u8; 32],
    pub committed_gamma: u8,
    pub safe_fallback_gamma: u8,
    pub trial_active: bool,
}

fn chain_hash32(prev: &[u8; 32], seq: u64, tool_id: u32, cusum: u32, dec: u8) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut lane = 0usize;
    while lane < 4 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325u64 ^ ((lane as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut b = 0usize;
        while b < 32 {
            h ^= prev[b] as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
            b += 1;
        }
        for &v in &[seq, tool_id as u64, cusum as u64, dec as u64] {
            h ^= v;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        let bytes = h.to_le_bytes();
        out[lane * 8..(lane + 1) * 8].copy_from_slice(&bytes);
        lane += 1;
    }
    out
}

impl SimplexReadbackSupervisor {
    pub const fn new(baseline_spec_hash: [u8; 32]) -> Self {
        let zero_rec = ReceiptV1 {
            seq_id: 0,
            tool_id: 0,
            innovation_residual_q16: 0,
            cusum_waste_q16: 0,
            knn_novelty_q16: 0,
            stagnation_cycles: 0,
            active_gamma: 3,
            decision_code: 0,
            prev_chain_digest: [0u8; 32],
            self_chain_digest: [0u8; 32],
            reserved_pad: [0u8; 36],
        };
        Self {
            ring: [zero_rec; RECEIPT_RING_CAP],
            head: 0,
            tail: 0,
            len: 0,
            seq_counter: 0,
            cusum_s_q16: 0,
            drift_allowance_q16: 3_276,     // 0.05 in Q16.16
            cusum_threshold_q16: 32_768,    // 0.50 in Q16.16
            novelty_threshold_q16: 26_214,  // 0.40 in Q16.16
            stagnation_limit: 4,
            stagnation_count: 0,
            baseline_spec_hash,
            committed_gamma: 3,
            safe_fallback_gamma: 1,
            trial_active: false,
        }
    }

    #[inline]
    pub fn update_cusum(&mut self, residual_cost_q16: u32) -> u32 {
        assert!(self.drift_allowance_q16 <= 65_536);
        let sum = (self.cusum_s_q16 as i64) + (residual_cost_q16 as i64) - (self.drift_allowance_q16 as i64);
        self.cusum_s_q16 = if sum <= 0 { 0 } else { sum.min(u32::MAX as i64) as u32 };
        self.cusum_s_q16
    }

    pub fn observe_and_decide(
        &mut self,
        tool_id: u32,
        expected_q16: u32,
        measured_q16: u32,
        knn_novelty_q16: u32,
        roofline_headroom_pct: u32,
        live_spec_hash: &[u8; 32],
        mode: Gate2Mode,
        cow_referee_passed: Option<(bool, u8)>,
    ) -> (SimplexDecision, ReceiptV1) {
        assert!(self.tail < RECEIPT_RING_CAP);
        assert!(self.len <= RECEIPT_RING_CAP);

        let residual_q16 = expected_q16.abs_diff(measured_q16);
        let cusum_now = self.update_cusum(residual_q16);

        if measured_q16 <= expected_q16 {
            self.stagnation_count = self.stagnation_count.saturating_add(1);
        } else {
            self.stagnation_count = 0;
        }

        let decision = if live_spec_hash != &self.baseline_spec_hash {
            self.committed_gamma = self.safe_fallback_gamma;
            self.trial_active = false;
            SimplexDecision::HaltSpecTamper
        } else if self.trial_active && cusum_now >= self.cusum_threshold_q16 {
            self.committed_gamma = self.safe_fallback_gamma;
            self.cusum_s_q16 = 0;
            self.trial_active = false;
            SimplexDecision::SimplexRollback
        } else if let Some((passed, cand_gamma)) = cow_referee_passed {
            match mode {
                Gate2Mode::ProposeOnly => SimplexDecision::ProposeCusumPatch,
                Gate2Mode::BoundedRuntimeSimplex => {
                    if passed && cusum_now < self.cusum_threshold_q16 {
                        self.committed_gamma = cand_gamma;
                        self.trial_active = true;
                        self.stagnation_count = 0;
                        SimplexDecision::CommitVerifiedPatch
                    } else {
                        SimplexDecision::RejectFailedCandidate
                    }
                }
            }
        } else if knn_novelty_q16 >= self.novelty_threshold_q16 {
            SimplexDecision::NoveltyDiagnosticCheck
        } else if cusum_now >= self.cusum_threshold_q16 {
            SimplexDecision::ProposeCusumPatch
        } else if self.stagnation_count >= self.stagnation_limit
            && roofline_headroom_pct > MIN_ROOFLINE_HEADROOM_PCT
        {
            SimplexDecision::ProposeStagnationPatch
        } else {
            SimplexDecision::StayQuietLogOnly
        };

        let prev_digest = if self.len == 0 {
            self.baseline_spec_hash
        } else {
            let last_idx = (self.tail + RECEIPT_RING_CAP - 1) & (RECEIPT_RING_CAP - 1);
            self.ring[last_idx].self_chain_digest
        };

        self.seq_counter += 1;
        let dec_code = decision as u8;
        let self_digest = chain_hash32(&prev_digest, self.seq_counter, tool_id, self.cusum_s_q16, dec_code);
        let rec = ReceiptV1 {
            seq_id: self.seq_counter,
            tool_id,
            innovation_residual_q16: residual_q16,
            cusum_waste_q16: self.cusum_s_q16,
            knn_novelty_q16,
            stagnation_cycles: self.stagnation_count,
            active_gamma: self.committed_gamma,
            decision_code: dec_code,
            prev_chain_digest: prev_digest,
            self_chain_digest: self_digest,
            reserved_pad: [0u8; 36],
        };

        self.ring[self.tail] = rec;
        self.tail = (self.tail + 1) & (RECEIPT_RING_CAP - 1);
        if self.len == RECEIPT_RING_CAP {
            self.head = (self.head + 1) & (RECEIPT_RING_CAP - 1);
        } else {
            self.len += 1;
        }

        (decision, rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_8state_simplex_lifecycle_and_two_gate_modes() {
        let spec = [0x42u8; 32];
        let mut sup = SimplexReadbackSupervisor::new(spec);

        // 1. Quiet inside bounds
        let (d1, _) = sup.observe_and_decide(439, 65_536, 65_500, 1_000, 10, &spec, Gate2Mode::ProposeOnly, None);
        assert_eq!(d1, SimplexDecision::StayQuietLogOnly);

        // 2. k-NN Novelty OOD check
        let (d2, _) = sup.observe_and_decide(439, 65_536, 65_500, 50_000, 25, &spec, Gate2Mode::ProposeOnly, None);
        assert_eq!(d2, SimplexDecision::NoveltyDiagnosticCheck);

        // 3. ProposeOnly blocks mutation even if candidate passed
        let (d3, _) = sup.observe_and_decide(439, 65_536, 65_536, 1_000, 25, &spec, Gate2Mode::ProposeOnly, Some((true, 6)));
        assert_eq!(d3, SimplexDecision::ProposeCusumPatch);
        assert_eq!(sup.committed_gamma, 3);

        // 4. BoundedRuntimeSimplex commits verified CoW patch
        let (d4, _) = sup.observe_and_decide(439, 65_536, 65_536, 1_000, 25, &spec, Gate2Mode::BoundedRuntimeSimplex, Some((true, 6)));
        assert_eq!(d4, SimplexDecision::CommitVerifiedPatch);
        assert_eq!(sup.committed_gamma, 6);

        // 5. Post-commit CUSUM spike triggers instant Simplex rollback to safe_fallback_gamma
        let (d5, _) = sup.observe_and_decide(439, 65_536, 10_000, 1_000, 25, &spec, Gate2Mode::BoundedRuntimeSimplex, None);
        assert_eq!(d5, SimplexDecision::SimplexRollback);
        assert_eq!(sup.committed_gamma, 1);

        // 6. Spec tamper triggers deterministic halt
        let bad_spec = [0xFFu8; 32];
        let (d6, _) = sup.observe_and_decide(439, 65_536, 65_536, 1_000, 25, &bad_spec, Gate2Mode::BoundedRuntimeSimplex, None);
        assert_eq!(d6, SimplexDecision::HaltSpecTamper);
    }
}
