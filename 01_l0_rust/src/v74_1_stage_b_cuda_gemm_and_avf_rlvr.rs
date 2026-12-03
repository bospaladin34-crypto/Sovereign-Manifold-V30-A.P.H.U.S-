// =============================================================================
// ACT-OMEGA NET v74.1.0 -- STAGE B PROLONGED AMPERE sm_86 50M-PARAM TRAINER,
//                          MATRYOSHKA 3-SHELL GQA/MAMBA3/SPARSE-MOE BACKBONE,
//                          DUAL-AVF 17-vCPU /dev/shm RUSTC GRPO RLVR FARM,
//                          & LONGITUDINAL ORGANIC GATE 5 PROGRESSION ENGINE
// Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
// Constitutional Invariant: STRICTLY ZERO SQUARE BRACKETS (0x5B / 0x5D == 0)
// Muse Mandate: 100% Live Hardware, PTX, Compiler & Holdout Measurements Only
// =============================================================================

use rayon::prelude::*;
use crate::ffi::{
    e8_kv_build_head64_lut, e8_kv_encode_256d_pair, e8_kv_score_head64_lut,
    simd_avx2_fma_axpy_offset_f32, simd_avx2_fma_dot_offset_f32, simd_avx2_fma_dual_matvec_into,
    simd_avx2_fma_matvec_into, simd_avx2_fma_sparse_rows_matvec_into,
    stage_b_cuda_causal_gqa_bwd, stage_b_cuda_causal_gqa_fwd, stage_b_cuda_collect_step_metrics,
    stage_b_cuda_colsum_bias_bwd, stage_b_cuda_concat_s0_d1, stage_b_cuda_download_buf,
    stage_b_cuda_download_grads, stage_b_cuda_download_param_range, stage_b_cuda_download_params,
    stage_b_cuda_embed_bwd_staged, stage_b_cuda_embed_fwd_staged, stage_b_cuda_gemm_nn_bwd_dx,
    stage_b_cuda_gemm_nt, stage_b_cuda_gemm_tn_bwd_dw, stage_b_cuda_grad_norm_and_adamw_step,
    stage_b_cuda_mamba3_bwd, stage_b_cuda_mamba3_fwd, stage_b_cuda_masked_ce_fwd_bwd_staged_slot,
    stage_b_cuda_memcpy_dtod, stage_b_cuda_moe_top2_bwd, stage_b_cuda_moe_top2_fwd_async,
    stage_b_cuda_rmsnorm_bwd, stage_b_cuda_rmsnorm_fwd, stage_b_cuda_rope_inplace,
    stage_b_cuda_split_dh_s0_d1, stage_b_cuda_stage_step_inputs, stage_b_cuda_swiglu_bwd_ex,
    stage_b_cuda_swiglu_fwd_ex, stage_b_cuda_upload_param_range, stage_b_cuda_upload_params,
    stage_b_cuda_zero_buf, stage_b_cuda_zero_grads,
};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{OnceLock, RwLock};
use std::time::Instant;
use crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::{
    v72_1_box_muller, v72_1_push_f32_le, v72_1_push_u32_le, v72_1_push_u64_le, v72_1_read_u32_le,
    v72_1_sha256_hex, v72_1_vec_f32, V72_1_BPE_VOCAB_16K, V72_1_DECADIC_CARRIER_HZ,
    V72_1_SHELL0_DIM, V72_1_SHELL1_DIM,
};

// --- Locked SH-XI-v7400-50M Architecture Constants (51,356,816 Exact FP32 Params) ---
pub const V74_1_VOCAB: usize = V72_1_BPE_VOCAB_16K; // 16,384
pub const V74_1_D_MODEL: usize = V72_1_SHELL1_DIM; // 768 (Shell 0 = 0..384, Delta-Shell 1 = 384..768)
pub const V74_1_D_SHELL0: usize = V72_1_SHELL0_DIM; // 384
pub const V74_1_D_FF: usize = 768; // SwiGLU intermediate dim (multiple of 64 & 16)
pub const V74_1_NUM_LAYERS: usize = 7; // 5 Causal RoPE-GQA (L0,L2,L3,L4,L6) + 2 Mamba-3 SSM (L1,L5)
pub const V74_1_Q_HEADS: usize = 12; // 12 * 64 = 768D
pub const V74_1_KV_HEADS: usize = 4; // 4 * 64 = 256D (3:1 GQA head sharing)
pub const V74_1_HEAD_DIM: usize = 64; // 8 * E8
pub const V74_1_KV_DIM: usize = V74_1_KV_HEADS * V74_1_HEAD_DIM; // 256
pub const V74_1_MOE_EXPERTS: usize = 16; // Shell 2 Fine-Grained Domain Experts
pub const V74_1_MOE_TOP_K: usize = 2; // Top-2 active experts per token
pub const V74_1_MOE_EXP_DIM: usize = 64; // Per-expert SwiGLU rank
pub const V74_1_SH4Z_MAGIC_50M: u32 = 0x5348_3530; // "SH50"
pub const V74_1_SH4Z_VERSION_50M: u32 = 7410;

pub const C_STAGE_B_PTX_PATH: &str = "03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx";
pub const E_STAGE_B_PTX_PATH: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\codegen\\rtx3050_sh_xi_v7400_gemm_bwd.ptx";
pub const E_STAGE_B_SCALEUP_DIR: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7400_scaleup";
pub const E_STAGE_B_FINAL_50M_SH4Z: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7400_scaleup\\sh_xi_v7410_50m_final.sh4z";
pub const E_STAGE_B_SHARDS_DIR: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_b_v7400_shards";
pub const C_STAGE_B_PROGRESSION_JSONL: &str =
    "03_vault/receipts/sh_xi_gate5_longitudinal_progression.jsonl";
pub const E_STAGE_B_PROGRESSION_JSONL: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\connectome\\sh_xi_gate5_longitudinal_progression.jsonl";
pub const C_STAGE_B_UNSEEN_HOLDOUTS_JSONL: &str =
    "03_vault/eval/sh_xi_stage_b_unseen_holdouts_v7410.jsonl";

pub fn v74_1_is_mamba_layer(layer_idx: usize) -> bool {
    layer_idx == 1 || layer_idx == 5
}

// Deterministic flat VRAM/RAM parameter slab offset map for all 51,356,816 f32 parameters
pub struct V74_1LayerOffsets {
    pub layer_idx: usize,
    pub is_mamba: bool,
    pub rms1_off: usize,   // 768
    pub w_q_or_in: usize,  // GQA: W_q (768x768) | Mamba: W_in (768x768)
    pub w_k_or_dt: usize,  // GQA: W_k (256x768) | Mamba: W_dt (768x768)
    pub w_v_off: usize,    // GQA: W_v (256x768) | Mamba: unused (0)
    pub b_decay_off: usize,// Mamba: b_decay (768) | GQA: unused (0)
    pub w_o_or_out: usize, // GQA: W_o (768x768) | Mamba: W_out (768x768)
    pub rms2_off: usize,   // 768
    pub w_gate_off: usize, // d_ff x 768
    pub w_up_off: usize,   // d_ff x 768
    pub w_down_off: usize, // 768 x d_ff
}

impl Clone for V74_1LayerOffsets {
    fn clone(&self) -> Self {
        Self {
            layer_idx: self.layer_idx,
            is_mamba: self.is_mamba,
            rms1_off: self.rms1_off,
            w_q_or_in: self.w_q_or_in,
            w_k_or_dt: self.w_k_or_dt,
            w_v_off: self.w_v_off,
            b_decay_off: self.b_decay_off,
            w_o_or_out: self.w_o_or_out,
            rms2_off: self.rms2_off,
            w_gate_off: self.w_gate_off,
            w_up_off: self.w_up_off,
            w_down_off: self.w_down_off,
        }
    }
}

pub struct V74_1ExpertOffsets {
    pub expert_idx: usize,
    pub w_gate_off: usize, // exp_dim x d_model
    pub w_up_off: usize,   // exp_dim x d_model
    pub w_down_off: usize, // d_model x exp_dim
}

impl Clone for V74_1ExpertOffsets {
    fn clone(&self) -> Self {
        Self {
            expert_idx: self.expert_idx,
            w_gate_off: self.w_gate_off,
            w_up_off: self.w_up_off,
            w_down_off: self.w_down_off,
        }
    }
}

pub struct V74_1ModelSpec {
    pub vocab: usize,
    pub d_model: usize,
    pub d_shell0: usize,
    pub d_ff: usize,
    pub num_layers: usize,
    pub q_heads: usize,
    pub kv_heads: usize,
    pub head_dim: usize,
    pub moe_experts: usize,
    pub moe_exp_dim: usize,
    pub tok_emb_off: usize,
    pub layers: Vec<V74_1LayerOffsets>,
    pub rms_final_s0_off: usize,
    pub rms_final_s1_off: usize,
    pub w_router_off: usize,
    pub b_router_off: usize,
    pub experts: Vec<V74_1ExpertOffsets>,
    pub lm_head_off: usize,
    pub lm_bias_off: usize,
    pub total_params: usize,
}

impl Clone for V74_1ModelSpec {
    fn clone(&self) -> Self {
        Self {
            vocab: self.vocab,
            d_model: self.d_model,
            d_shell0: self.d_shell0,
            d_ff: self.d_ff,
            num_layers: self.num_layers,
            q_heads: self.q_heads,
            kv_heads: self.kv_heads,
            head_dim: self.head_dim,
            moe_experts: self.moe_experts,
            moe_exp_dim: self.moe_exp_dim,
            tok_emb_off: self.tok_emb_off,
            layers: self.layers.clone(),
            rms_final_s0_off: self.rms_final_s0_off,
            rms_final_s1_off: self.rms_final_s1_off,
            w_router_off: self.w_router_off,
            b_router_off: self.b_router_off,
            experts: self.experts.clone(),
            lm_head_off: self.lm_head_off,
            lm_bias_off: self.lm_bias_off,
            total_params: self.total_params,
        }
    }
}

impl V74_1ModelSpec {
    pub fn canonical_50m() -> Self {
        Self::custom(
            V74_1_VOCAB,
            V74_1_D_MODEL,
            V74_1_D_SHELL0,
            V74_1_D_FF,
            V74_1_NUM_LAYERS,
            V74_1_Q_HEADS,
            V74_1_KV_HEADS,
            V74_1_HEAD_DIM,
            V74_1_MOE_EXPERTS,
            V74_1_MOE_EXP_DIM,
        )
    }

    pub fn custom(
        vocab: usize,
        d_model: usize,
        d_shell0: usize,
        d_ff: usize,
        num_layers: usize,
        q_heads: usize,
        kv_heads: usize,
        head_dim: usize,
        moe_experts: usize,
        moe_exp_dim: usize,
    ) -> Self {
        let kv_dim = kv_heads * head_dim;
        let mut cur: usize = 0;
        let tok_emb_off = cur;
        cur += vocab * d_model;

        let mut layers: Vec<V74_1LayerOffsets> = Vec::with_capacity(num_layers);
        let mut l: usize = 0;
        while l < num_layers {
            let is_m = v74_1_is_mamba_layer(l);
            let rms1_off = cur;
            cur += d_model;
            let (w_q_or_in, w_k_or_dt, w_v_off, b_decay_off, w_o_or_out) = if is_m {
                let w_in = cur;
                cur += d_model * d_model;
                let w_dt = cur;
                cur += d_model * d_model;
                let b_dec = cur;
                cur += d_model;
                let w_out = cur;
                cur += d_model * d_model;
                (w_in, w_dt, 0usize, b_dec, w_out)
            } else {
                let wq = cur;
                cur += d_model * d_model;
                let wk = cur;
                cur += kv_dim * d_model;
                let wv = cur;
                cur += kv_dim * d_model;
                let wo = cur;
                cur += d_model * d_model;
                (wq, wk, wv, 0usize, wo)
            };
            let rms2_off = cur;
            cur += d_model;
            let w_gate_off = cur;
            cur += d_ff * d_model;
            let w_up_off = cur;
            cur += d_ff * d_model;
            let w_down_off = cur;
            cur += d_model * d_ff;

            layers.push(V74_1LayerOffsets {
                layer_idx: l,
                is_mamba: is_m,
                rms1_off,
                w_q_or_in,
                w_k_or_dt,
                w_v_off,
                b_decay_off,
                w_o_or_out,
                rms2_off,
                w_gate_off,
                w_up_off,
                w_down_off,
            });
            l += 1;
        }

        let rms_final_s0_off = cur;
        cur += d_shell0;
        let rms_final_s1_off = cur;
        cur += d_model - d_shell0;

        let w_router_off = cur;
        cur += moe_experts * d_model;
        let b_router_off = cur;
        cur += moe_experts;

        let mut experts: Vec<V74_1ExpertOffsets> = Vec::with_capacity(moe_experts);
        let mut e: usize = 0;
        while e < moe_experts {
            let wg = cur;
            cur += moe_exp_dim * d_model;
            let wu = cur;
            cur += moe_exp_dim * d_model;
            let wd = cur;
            cur += d_model * moe_exp_dim;
            experts.push(V74_1ExpertOffsets {
                expert_idx: e,
                w_gate_off: wg,
                w_up_off: wu,
                w_down_off: wd,
            });
            e += 1;
        }

        let lm_head_off = cur;
        cur += vocab * d_model;
        let lm_bias_off = cur;
        cur += vocab;

        Self {
            vocab,
            d_model,
            d_shell0,
            d_ff,
            num_layers,
            q_heads,
            kv_heads,
            head_dim,
            moe_experts,
            moe_exp_dim,
            tok_emb_off,
            layers,
            rms_final_s0_off,
            rms_final_s1_off,
            w_router_off,
            b_router_off,
            experts,
            lm_head_off,
            lm_bias_off,
            total_params: cur,
        }
    }

    pub fn initialize_params(&self, seed: u64) -> Vec<f32> {
        let mut p = v72_1_vec_f32(self.total_params, 0.0);
        let mut rng = seed;
        let emb_std = 0.02_f32;
        let proj_std = 1.0_f32 / (self.d_model as f32).sqrt();
        let resid_std = proj_std / ((2 * self.num_layers.max(1)) as f32).sqrt();
        let exp_std = 0.5_f32 / (self.d_model as f32).sqrt();

        let mut fill_gauss = |off: usize, len: usize, std_v: f32, dst: &mut Vec<f32>| {
            let mut i: usize = 0;
            while i < len {
                let g = (v72_1_box_muller(&mut rng) as f32) * std_v;
                if let Some(s) = dst.get_mut(off + i) {
                    *s = g;
                }
                i += 1;
            }
        };
        let fill_const = |off: usize, len: usize, val: f32, dst: &mut Vec<f32>| {
            let mut i: usize = 0;
            while i < len {
                if let Some(s) = dst.get_mut(off + i) {
                    *s = val;
                }
                i += 1;
            }
        };

        fill_gauss(self.tok_emb_off, self.vocab * self.d_model, emb_std, &mut p);
        let kv_dim = self.kv_heads * self.head_dim;
        for lp in self.layers.iter() {
            fill_const(lp.rms1_off, self.d_model, 1.0, &mut p);
            if lp.is_mamba {
                fill_gauss(lp.w_q_or_in, self.d_model * self.d_model, proj_std, &mut p);
                fill_gauss(lp.w_k_or_dt, self.d_model * self.d_model, proj_std * 0.5, &mut p);
                // Initialize Mamba-3 retention bias around +1.4 (~0.80 retention across context)
                fill_const(lp.b_decay_off, self.d_model, 1.4_f32, &mut p);
                fill_gauss(lp.w_o_or_out, self.d_model * self.d_model, resid_std, &mut p);
            } else {
                fill_gauss(lp.w_q_or_in, self.d_model * self.d_model, proj_std, &mut p);
                fill_gauss(lp.w_k_or_dt, kv_dim * self.d_model, proj_std, &mut p);
                fill_gauss(lp.w_v_off, kv_dim * self.d_model, proj_std, &mut p);
                fill_gauss(lp.w_o_or_out, self.d_model * self.d_model, resid_std, &mut p);
            }
            fill_const(lp.rms2_off, self.d_model, 1.0, &mut p);
            fill_gauss(lp.w_gate_off, self.d_ff * self.d_model, proj_std, &mut p);
            fill_gauss(lp.w_up_off, self.d_ff * self.d_model, proj_std, &mut p);
            fill_gauss(lp.w_down_off, self.d_model * self.d_ff, resid_std, &mut p);
        }

        fill_const(self.rms_final_s0_off, self.d_shell0, 1.0, &mut p);
        fill_const(self.rms_final_s1_off, self.d_model - self.d_shell0, 1.0, &mut p);
        fill_gauss(self.w_router_off, self.moe_experts * self.d_model, proj_std, &mut p);
        fill_const(self.b_router_off, self.moe_experts, 0.0, &mut p);

        for ex in self.experts.iter() {
            fill_gauss(ex.w_gate_off, self.moe_exp_dim * self.d_model, exp_std, &mut p);
            fill_gauss(ex.w_up_off, self.moe_exp_dim * self.d_model, exp_std, &mut p);
            fill_gauss(ex.w_down_off, self.d_model * self.moe_exp_dim, resid_std, &mut p);
        }

        fill_gauss(self.lm_head_off, self.vocab * self.d_model, emb_std, &mut p);
        fill_const(self.lm_bias_off, self.vocab, 0.0, &mut p);
        p
    }
}

fn v74_1_rmsnorm_1row_into(
    x: &Vec<f32>,
    x_off: usize,
    params: &Vec<f32>,
    rms_off: usize,
    out: &mut Vec<f32>,
    d: usize,
) {
    let sq = simd_avx2_fma_dot_offset_f32(x, x_off, x, x_off, d);
    let r = 1.0_f32 / (sq / (d.max(1) as f32) + 1e-5_f32).sqrt();
    let mut j: usize = 0;
    while j < d {
        let xv = *x.get(x_off + j).unwrap_or(&0.0);
        let gv = *params.get(rms_off + j).unwrap_or(&1.0);
        if let Some(dst) = out.get_mut(j) {
            *dst = xv * r * gv;
        }
        j += 1;
    }
}

static V74_1_ROPE_SIN_COS_64: OnceLock<Vec<(f32, f32)>> = OnceLock::new();
const V74_1_ROPE_MAX_CACHED_POS: usize = 4096;

fn v74_1_get_rope_table_64() -> &'static Vec<(f32, f32)> {
    V74_1_ROPE_SIN_COS_64.get_or_init(|| {
        let pairs: usize = 32;
        let mut tbl: Vec<(f32, f32)> = Vec::with_capacity(V74_1_ROPE_MAX_CACHED_POS * pairs);
        let carrier_scale = (V72_1_DECADIC_CARRIER_HZ as f32) / 15.965_f32;
        let mut inv_freqs: Vec<f32> = Vec::with_capacity(pairs);
        let mut p_i: usize = 0;
        while p_i < pairs {
            let exp_f = ((2 * p_i) as f32) / 64.0_f32;
            inv_freqs.push((10000.0_f32).powf(-exp_f) * carrier_scale);
            p_i += 1;
        }
        let mut pos: usize = 0;
        while pos < V74_1_ROPE_MAX_CACHED_POS {
            let pf = pos as f32;
            let mut k: usize = 0;
            while k < pairs {
                let theta = pf * (*inv_freqs.get(k).unwrap_or(&0.0));
                tbl.push(theta.sin_cos());
                k += 1;
            }
            pos += 1;
        }
        tbl
    })
}

fn v74_1_rope_angle(pos: usize, pair_idx: usize, head_dim: usize) -> (f32, f32) {
    if head_dim == 64 && pos < V74_1_ROPE_MAX_CACHED_POS && pair_idx < 32 {
        if let Some(sc) = v74_1_get_rope_table_64().get(pos * 32 + pair_idx) {
            return *sc;
        }
    }
    let exp_f = ((2 * pair_idx) as f32) / (head_dim.max(2) as f32);
    let inv_freq = (10000.0_f32).powf(-exp_f) * ((V72_1_DECADIC_CARRIER_HZ as f32) / 15.965_f32);
    let theta = (pos as f32) * inv_freq;
    theta.sin_cos()
}

fn v74_1_sparse_moe_1row_into(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    h_norm: &Vec<f32>,
    ws_r_logits: &mut Vec<f32>,
    ws_g: &mut Vec<f32>,
    ws_u: &mut Vec<f32>,
    ws_swi: &mut Vec<f32>,
    ws_y1: &mut Vec<f32>,
    ws_y2: &mut Vec<f32>,
    ws_delta: &mut Vec<f32>,
) -> (usize, usize) {
    let d = spec.d_model;
    let ne = spec.moe_experts;
    let ed = spec.moe_exp_dim;

    simd_avx2_fma_matvec_into(
        params,
        spec.w_router_off,
        h_norm,
        ws_r_logits,
        ne,
        d,
        d,
        Some((params.as_slice(), spec.b_router_off)),
    );

    let mut max_r: f32 = f32::NEG_INFINITY;
    let mut e: usize = 0;
    while e < ne {
        let rv = *ws_r_logits.get(e).unwrap_or(&f32::NEG_INFINITY);
        if rv > max_r {
            max_r = rv;
        }
        e += 1;
    }
    let mut sum_e: f32 = 0.0;
    let mut e2_i: usize = 0;
    while e2_i < ne {
        let ev = ((*ws_r_logits.get(e2_i).unwrap_or(&0.0)) - max_r).exp();
        if let Some(rp) = ws_r_logits.get_mut(e2_i) {
            *rp = ev;
        }
        sum_e += ev;
        e2_i += 1;
    }
    let inv_s = 1.0_f32 / sum_e.max(1e-12);
    let mut best1: usize = 0;
    let mut best1_p: f32 = -1.0;
    let mut best2: usize = if ne > 1 { 1 } else { 0 };
    let mut best2_p: f32 = -1.0;
    let mut e3_i: usize = 0;
    while e3_i < ne {
        let p_val = (*ws_r_logits.get(e3_i).unwrap_or(&0.0)) * inv_s;
        if p_val > best1_p {
            best2 = best1;
            best2_p = best1_p;
            best1 = e3_i;
            best1_p = p_val;
        } else if p_val > best2_p && e3_i != best1 {
            best2 = e3_i;
            best2_p = p_val;
        }
        e3_i += 1;
    }
    let p_pair = (best1_p.max(0.0) + best2_p.max(0.0)).max(1e-12);
    let g1 = best1_p.max(0.0) / p_pair;
    let g2 = if ne > 1 { best2_p.max(0.0) / p_pair } else { 0.0 };

    if let Some(ex1) = spec.experts.get(best1) {
        simd_avx2_fma_dual_matvec_into(params, ex1.w_gate_off, params, ex1.w_up_off, h_norm, ws_g, ws_u, ed, d);
        let mut r: usize = 0;
        while r < ed {
            let gv = *ws_g.get(r).unwrap_or(&0.0);
            let uv = *ws_u.get(r).unwrap_or(&0.0);
            let sig = 1.0_f32 / (1.0_f32 + (-gv).exp());
            if let Some(sw) = ws_swi.get_mut(r) {
                *sw = (gv * sig) * uv;
            }
            r += 1;
        }
        simd_avx2_fma_matvec_into(params, ex1.w_down_off, ws_swi, ws_y1, d, ed, ed, None);
    } else {
        ws_y1.fill(0.0);
    }

    if ne > 1 {
        if let Some(ex2) = spec.experts.get(best2) {
            simd_avx2_fma_dual_matvec_into(params, ex2.w_gate_off, params, ex2.w_up_off, h_norm, ws_g, ws_u, ed, d);
            let mut r: usize = 0;
            while r < ed {
                let gv = *ws_g.get(r).unwrap_or(&0.0);
                let uv = *ws_u.get(r).unwrap_or(&0.0);
                let sig = 1.0_f32 / (1.0_f32 + (-gv).exp());
                if let Some(sw) = ws_swi.get_mut(r) {
                    *sw = (gv * sig) * uv;
                }
                r += 1;
            }
            simd_avx2_fma_matvec_into(params, ex2.w_down_off, ws_swi, ws_y2, d, ed, ed, None);
        } else {
            ws_y2.fill(0.0);
        }
    } else {
        ws_y2.fill(0.0);
    }

    let mut c_i: usize = 0;
    while c_i < d {
        if let Some(md) = ws_delta.get_mut(c_i) {
            *md = g1 * (*ws_y1.get(c_i).unwrap_or(&0.0)) + g2 * (*ws_y2.get(c_i).unwrap_or(&0.0));
        }
        c_i += 1;
    }
    (best1, best2)
}

// =============================================================================
// FULL BATCHED GPU + RAYON HYBRID FORWARD & EXACT ANALYTICAL BACKWARD STEP
// Joint Matryoshka Multi-Shell Loss:
//   L = w_s0 * CE(Logits_384D) + w_s1 * CE(Logits_768D) + w_s2 * CE(Logits_3Shell_MoE)
// =============================================================================
pub struct V74_1BatchStepStats {
    pub loss_s0: f64,
    pub loss_s1: f64,
    pub loss_s2: f64,
    pub total_weighted_loss: f64,
    pub prompt_grad_norm: f64,
    pub global_grad_norm: f32,
    pub experts_touched_in_batch: usize,
}

pub fn v74_1_sync_gpu_params_to_host(host_params: &mut Vec<f32>) -> Result<(), String> {
    stage_b_cuda_download_params(host_params)
}

pub fn v74_1_gpu_forward_and_backward_step(
    spec: &V74_1ModelSpec,
    host_params: &mut Vec<f32>,
    tok_ids: &Vec<u32>,
    targets: &Vec<u32>,
    mask: &Vec<f32>,
    batch_b: usize,
    seq_t: usize,
    gamma_shell1: f32,
    alpha_moe: f32,
    w_s0: f32,
    w_s1: f32,
    w_s2: f32,
    run_adamw: bool,
    lr: f32,
    step_1based: usize,
    wd: f32,
    out_grads_opt: Option<&mut Vec<f32>>,
) -> Result<V74_1BatchStepStats, String> {
    v74_1_gpu_forward_and_backward_step_ls(
        spec,
        host_params,
        tok_ids,
        targets,
        mask,
        batch_b,
        seq_t,
        gamma_shell1,
        alpha_moe,
        w_s0,
        w_s1,
        w_s2,
        run_adamw,
        lr,
        step_1based,
        wd,
        0.0_f32,
        out_grads_opt,
    )
}

pub fn v74_1_gpu_forward_and_backward_step_ls(
    spec: &V74_1ModelSpec,
    host_params: &mut Vec<f32>,
    tok_ids: &Vec<u32>,
    targets: &Vec<u32>,
    mask: &Vec<f32>,
    batch_b: usize,
    seq_t: usize,
    gamma_shell1: f32,
    alpha_moe: f32,
    w_s0: f32,
    w_s1: f32,
    w_s2: f32,
    run_adamw: bool,
    lr: f32,
    step_1based: usize,
    wd: f32,
    label_smooth: f32,
    out_grads_opt: Option<&mut Vec<f32>>,
) -> Result<V74_1BatchStepStats, String> {
    let m = batch_b * seq_t;
    let d = spec.d_model;
    let d0 = spec.d_shell0;
    let d1 = d - d0;
    let d_ff = spec.d_ff;
    let kv_dim = spec.kv_heads * spec.head_dim;
    let v = spec.vocab;
    let s_stride = m * d.max(d_ff).max(512);

    // Upload full parameter slab ONLY when requested (step 1 or gradcheck); during prolonged training
    // d_params stays 100% resident in RTX 3050 GDDR6 VRAM!
    if step_1based <= 1 || !run_adamw {
        stage_b_cuda_upload_params(host_params)?;
    }
    stage_b_cuda_zero_grads()?;
    stage_b_cuda_stage_step_inputs(tok_ids, targets, mask, m)?;

    // 1. Token Embedding Gather on RTX 3050 -> Buf 0 -> DtoD into layer 0 x_in (saved_acts offset 0)
    stage_b_cuda_embed_fwd_staged(spec.tok_emb_off, 0, m, d, v)?;
    stage_b_cuda_memcpy_dtod(200, 0, 0, 0, m * d)?;

    // 2. 100% GPU-Resident Forward Pass Across All 7 Hybrid Backbone Layers (ZERO PCIe Roundtrips!)
    for lp in spec.layers.iter() {
        let base = lp.layer_idx * 12 * s_stride;
        let x_in_off = base;
        let norm1_off = base + s_stride;
        let s2_off = base + 2 * s_stride;
        let s3_off = base + 3 * s_stride;
        let s4_off = base + 4 * s_stride;
        let s5_off = base + 5 * s_stride;
        let x_mid_off = base + 6 * s_stride;
        let norm2_off = base + 7 * s_stride;
        let gate_off = base + 8 * s_stride;
        let up_off = base + 9 * s_stride;
        let swi_off = base + 10 * s_stride;
        let irms1_off = base + 11 * s_stride;
        let irms2_off = irms1_off + m;
        let lse_off = irms1_off + 2 * m;
        let next_x_off = (lp.layer_idx + 1) * 12 * s_stride;

        stage_b_cuda_rmsnorm_fwd(200, x_in_off, lp.rms1_off, 200, norm1_off, 200, irms1_off, m, d, d, 0, 1.0)?;

        if lp.is_mamba {
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_q_or_in, None, 200, s2_off, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_k_or_dt, None, 1, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_mamba3_fwd(
                200,
                s2_off,
                1,
                0,
                lp.b_decay_off,
                200,
                s3_off,
                200,
                s4_off,
                batch_b,
                seq_t,
                d,
            )?;
            stage_b_cuda_memcpy_dtod(200, x_mid_off, 200, x_in_off, m * d)?;
            stage_b_cuda_gemm_nt(200, s4_off, lp.w_o_or_out, None, 200, x_mid_off, m, d, d, d, d, d, 1.0, 1.0)?;
        } else {
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_q_or_in, None, 200, s2_off, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_k_or_dt, None, 200, s3_off, m, kv_dim, d, d, d, kv_dim, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_v_off, None, 200, s4_off, m, kv_dim, d, d, d, kv_dim, 1.0, 0.0)?;
            stage_b_cuda_rope_inplace(200, s2_off, m, seq_t, spec.q_heads, spec.head_dim, 1.0)?;
            stage_b_cuda_rope_inplace(200, s3_off, m, seq_t, spec.kv_heads, spec.head_dim, 1.0)?;
            stage_b_cuda_causal_gqa_fwd(
                200,
                s2_off,
                200,
                s3_off,
                200,
                s4_off,
                200,
                s5_off,
                200,
                lse_off,
                batch_b,
                seq_t,
                spec.q_heads,
                spec.kv_heads,
                spec.head_dim,
            )?;
            stage_b_cuda_memcpy_dtod(200, x_mid_off, 200, x_in_off, m * d)?;
            stage_b_cuda_gemm_nt(200, s5_off, lp.w_o_or_out, None, 200, x_mid_off, m, d, d, d, d, d, 1.0, 1.0)?;
        }

        stage_b_cuda_rmsnorm_fwd(200, x_mid_off, lp.rms2_off, 200, norm2_off, 200, irms2_off, m, d, d, 0, 1.0)?;
        stage_b_cuda_gemm_nt(200, norm2_off, lp.w_gate_off, None, 200, gate_off, m, d_ff, d, d, d, d_ff, 1.0, 0.0)?;
        stage_b_cuda_gemm_nt(200, norm2_off, lp.w_up_off, None, 200, up_off, m, d_ff, d, d, d, d_ff, 1.0, 0.0)?;
        stage_b_cuda_swiglu_fwd_ex(200, gate_off, 200, up_off, 200, swi_off, m * d_ff)?;
        stage_b_cuda_memcpy_dtod(200, next_x_off, 200, x_mid_off, m * d)?;
        stage_b_cuda_gemm_nt(200, swi_off, lp.w_down_off, None, 200, next_x_off, m, d, d_ff, d_ff, d_ff, d, 1.0, 1.0)?;
    }

    // 3. Final Split Matryoshka RMSNorm + Concat + Top-2 Sparse MoE 100% ON GPU!
    let tail_base = spec.num_layers * 12 * s_stride;
    let tail_x_off = tail_base;
    let tail_hs0_off = tail_base + s_stride;
    let tail_hs1_off = tail_base + 2 * s_stride;
    let tail_irms0_off = tail_base + 3 * s_stride;
    let tail_irms1_off = tail_irms0_off + m;
    let tail_hs2_off = tail_base + 4 * s_stride;
    let tail_y1_off = tail_base + 5 * s_stride;
    let tail_y2_off = tail_base + 6 * s_stride;
    let tail_moe_meta_off = tail_base + 7 * s_stride;

    stage_b_cuda_rmsnorm_fwd(
        200,
        tail_x_off,
        spec.rms_final_s0_off,
        200,
        tail_hs0_off,
        200,
        tail_irms0_off,
        m,
        d0,
        d,
        0,
        1.0,
    )?;
    stage_b_cuda_rmsnorm_fwd(
        200,
        tail_x_off,
        spec.rms_final_s1_off,
        1,
        0,
        200,
        tail_irms1_off,
        m,
        d1,
        d,
        d0,
        gamma_shell1,
    )?;
    stage_b_cuda_concat_s0_d1(200, tail_hs0_off, 1, 0, 200, tail_hs1_off, m, d0, d)?;

    let experts_base_off = spec.experts.first().map(|e| e.w_gate_off).unwrap_or(spec.lm_head_off);
    stage_b_cuda_moe_top2_fwd_async(
        200,
        tail_hs1_off,
        spec.w_router_off,
        spec.b_router_off,
        experts_base_off,
        200,
        tail_hs2_off,
        200,
        tail_y1_off,
        200,
        tail_y2_off,
        200,
        tail_moe_meta_off,
        m,
        d,
        spec.moe_experts,
        spec.moe_exp_dim,
        alpha_moe,
    )?;

    let mut active_denom: f32 = 0.0;
    for mv in mask.iter() {
        if *mv != 0.0 {
            active_denom += mv.abs();
        }
    }
    let inv_active = 1.0_f32 / active_denom.max(1.0);

    // 4. Multi-Shell GPU Output Head GEMMs + Masked Softmax-CE Forward & Backward (0 MB mid-step PCIe stalls!)
    let mut prompt_grad_sq: f64 = 0.0;

    if w_s0 > 0.0 {
        stage_b_cuda_gemm_nt(
            200,
            tail_hs0_off,
            spec.lm_head_off,
            Some(spec.lm_bias_off),
            100,
            0,
            m,
            v,
            d0,
            d0,
            d,
            v,
            1.0,
            0.0,
        )?;
        stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, w_s0 * inv_active, label_smooth, 0)?;

        stage_b_cuda_colsum_bias_bwd(101, spec.lm_bias_off, m, v, v, 1.0, 1.0)?;
        stage_b_cuda_gemm_tn_bwd_dw(101, 0, 200, tail_hs0_off, spec.lm_head_off, m, v, d0, v, d0, d, 1.0, 1.0)?;
        stage_b_cuda_gemm_nn_bwd_dx(101, 0, spec.lm_head_off, 3, 0, m, v, d0, v, d, d0, 1.0, 0.0)?;
    }

    if w_s1 > 0.0 {
        stage_b_cuda_gemm_nt(
            200,
            tail_hs1_off,
            spec.lm_head_off,
            Some(spec.lm_bias_off),
            100,
            0,
            m,
            v,
            d,
            d,
            d,
            v,
            1.0,
            0.0,
        )?;
        stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, w_s1 * inv_active, label_smooth, 1)?;

        stage_b_cuda_colsum_bias_bwd(101, spec.lm_bias_off, m, v, v, 1.0, 1.0)?;
        stage_b_cuda_gemm_tn_bwd_dw(101, 0, 200, tail_hs1_off, spec.lm_head_off, m, v, d, v, d, d, 1.0, 1.0)?;
        stage_b_cuda_gemm_nn_bwd_dx(101, 0, spec.lm_head_off, 4, 0, m, v, d, v, d, d, 1.0, 0.0)?;
    } else {
        stage_b_cuda_zero_buf(4, 0, m * d)?;
    }

    if w_s2 > 0.0 {
        stage_b_cuda_gemm_nt(
            200,
            tail_hs2_off,
            spec.lm_head_off,
            Some(spec.lm_bias_off),
            100,
            0,
            m,
            v,
            d,
            d,
            d,
            v,
            1.0,
            0.0,
        )?;
        stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, w_s2 * inv_active, label_smooth, 2)?;

        stage_b_cuda_colsum_bias_bwd(101, spec.lm_bias_off, m, v, v, 1.0, 1.0)?;
        stage_b_cuda_gemm_tn_bwd_dw(101, 0, 200, tail_hs2_off, spec.lm_head_off, m, v, d, v, d, d, 1.0, 1.0)?;
        stage_b_cuda_gemm_nn_bwd_dx(101, 0, spec.lm_head_off, 5, 0, m, v, d, v, d, d, 1.0, 0.0)?;
    }

    // Verify prompt-masked gradient norm when requested (e.g. gradcheck or SFT verification step 1)
    if step_1based <= 1 || out_grads_opt.is_some() {
        let mut dh_chk = v72_1_vec_f32(m * d, 0.0);
        if w_s2 > 0.0 {
            stage_b_cuda_download_buf(5, &mut dh_chk)?;
        } else if w_s1 > 0.0 {
            stage_b_cuda_download_buf(4, &mut dh_chk)?;
        }
        let mut r_chk: usize = 0;
        while r_chk < m {
            if *mask.get(r_chk).unwrap_or(&0.0) == 0.0 {
                let mut c: usize = 0;
                while c < d {
                    let gv = *dh_chk.get(r_chk * d + c).unwrap_or(&0.0) as f64;
                    prompt_grad_sq += gv * gv;
                    c += 1;
                }
            }
            r_chk += 1;
        }
    }

    if w_s2 > 0.0 {
        stage_b_cuda_moe_top2_bwd(
            5,
            0,
            200,
            tail_hs1_off,
            200,
            tail_y1_off,
            200,
            tail_y2_off,
            200,
            tail_moe_meta_off,
            spec.w_router_off,
            spec.b_router_off,
            experts_base_off,
            4,
            0,
            m,
            d,
            spec.moe_experts,
            spec.moe_exp_dim,
            alpha_moe,
        )?;
    }

    // Split Buf 4 (dh_s1_total) + Buf 3 (dh_s0_only) -> Buf 0 (dh_s0_norm), Buf 1 (dh_d1_unscaled), then RMSNorm Bwd -> Buf 5 (dx_cur)!
    stage_b_cuda_split_dh_s0_d1(4, 0, 3, 0, 0, 0, 1, 0, m, d0, d, w_s0 > 0.0)?;
    stage_b_cuda_rmsnorm_bwd(
        0,
        0,
        200,
        tail_x_off,
        200,
        tail_irms0_off,
        spec.rms_final_s0_off,
        5,
        0,
        spec.rms_final_s0_off,
        m,
        d0,
        d,
        0,
        1.0,
        0.0,
    )?;
    stage_b_cuda_rmsnorm_bwd(
        1,
        0,
        200,
        tail_x_off,
        200,
        tail_irms1_off,
        spec.rms_final_s1_off,
        5,
        0,
        spec.rms_final_s1_off,
        m,
        d1,
        d,
        d0,
        gamma_shell1,
        0.0,
    )?;

    // 5. 100% GPU-Resident Reverse-Mode Backpropagation Across Hybrid Layers L-1 .. 0!
    //    Buf 5 carries dx_cur across every residual block with ZERO PCIe roundtrips!
    let mut l_rev = spec.num_layers;
    while l_rev > 0 {
        l_rev -= 1;
        let Some(lp) = spec.layers.get(l_rev) else { continue };
        let base = l_rev * 12 * s_stride;
        let x_in_off = base;
        let norm1_off = base + s_stride;
        let s2_off = base + 2 * s_stride;
        let s3_off = base + 3 * s_stride;
        let s4_off = base + 4 * s_stride;
        let s5_off = base + 5 * s_stride;
        let x_mid_off = base + 6 * s_stride;
        let norm2_off = base + 7 * s_stride;
        let gate_off = base + 8 * s_stride;
        let up_off = base + 9 * s_stride;
        let swi_off = base + 10 * s_stride;
        let irms1_off = base + 11 * s_stride;
        let irms2_off = irms1_off + m;
        let lse_off = irms1_off + 2 * m;

        // 5a. SwiGLU MLP + RMSNorm 2 Backward (dx_mid accumulated in-place into Buf 5 via beta_dx = 1.0)
        stage_b_cuda_gemm_tn_bwd_dw(5, 0, 200, swi_off, lp.w_down_off, m, d, d_ff, d, d_ff, d_ff, 1.0, 1.0)?;
        stage_b_cuda_gemm_nn_bwd_dx(5, 0, lp.w_down_off, 6, 0, m, d, d_ff, d, d_ff, d_ff, 1.0, 0.0)?;
        stage_b_cuda_swiglu_bwd_ex(6, 0, 200, gate_off, 200, up_off, 7, 0, 8, 0, m * d_ff)?;

        stage_b_cuda_gemm_tn_bwd_dw(7, 0, 200, norm2_off, lp.w_gate_off, m, d_ff, d, d_ff, d, d, 1.0, 1.0)?;
        stage_b_cuda_gemm_tn_bwd_dw(8, 0, 200, norm2_off, lp.w_up_off, m, d_ff, d, d_ff, d, d, 1.0, 1.0)?;

        stage_b_cuda_gemm_nn_bwd_dx(7, 0, lp.w_gate_off, 9, 0, m, d_ff, d, d_ff, d, d, 1.0, 0.0)?;
        stage_b_cuda_gemm_nn_bwd_dx(8, 0, lp.w_up_off, 9, 0, m, d_ff, d, d_ff, d, d, 1.0, 1.0)?;

        stage_b_cuda_rmsnorm_bwd(
            9,
            0,
            200,
            x_mid_off,
            200,
            irms2_off,
            lp.rms2_off,
            5,
            0,
            lp.rms2_off,
            m,
            d,
            d,
            0,
            1.0,
            1.0,
        )?;

        // 5b. Sequence Mixing Backward (Mamba-3 SSM vs FlashAttention LSE Causal RoPE-GQA)
        if lp.is_mamba {
            stage_b_cuda_gemm_tn_bwd_dw(5, 0, 200, s4_off, lp.w_o_or_out, m, d, d, d, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_nn_bwd_dx(5, 0, lp.w_o_or_out, 6, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_mamba3_bwd(
                6,
                0,
                200,
                s2_off,
                200,
                s3_off,
                200,
                s4_off,
                7,
                0,
                8,
                0,
                lp.b_decay_off,
                batch_b,
                seq_t,
                d,
            )?;
            stage_b_cuda_gemm_tn_bwd_dw(7, 0, 200, norm1_off, lp.w_q_or_in, m, d, d, d, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_tn_bwd_dw(8, 0, 200, norm1_off, lp.w_k_or_dt, m, d, d, d, d, d, 1.0, 1.0)?;

            stage_b_cuda_gemm_nn_bwd_dx(7, 0, lp.w_q_or_in, 9, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nn_bwd_dx(8, 0, lp.w_k_or_dt, 9, 0, m, d, d, d, d, d, 1.0, 1.0)?;
        } else {
            stage_b_cuda_gemm_tn_bwd_dw(5, 0, 200, s5_off, lp.w_o_or_out, m, d, d, d, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_nn_bwd_dx(5, 0, lp.w_o_or_out, 6, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_causal_gqa_bwd(
                6,
                0,
                200,
                s5_off,
                200,
                s2_off,
                200,
                s3_off,
                200,
                s4_off,
                200,
                lse_off,
                7,
                0,
                8,
                0,
                10,
                0,
                11,
                batch_b,
                seq_t,
                spec.q_heads,
                spec.kv_heads,
                spec.head_dim,
            )?;
            stage_b_cuda_rope_inplace(7, 0, m, seq_t, spec.q_heads, spec.head_dim, -1.0)?;
            stage_b_cuda_rope_inplace(8, 0, m, seq_t, spec.kv_heads, spec.head_dim, -1.0)?;

            stage_b_cuda_gemm_tn_bwd_dw(7, 0, 200, norm1_off, lp.w_q_or_in, m, d, d, d, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_tn_bwd_dw(8, 0, 200, norm1_off, lp.w_k_or_dt, m, kv_dim, d, kv_dim, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_tn_bwd_dw(10, 0, 200, norm1_off, lp.w_v_off, m, kv_dim, d, kv_dim, d, d, 1.0, 1.0)?;

            stage_b_cuda_gemm_nn_bwd_dx(7, 0, lp.w_q_or_in, 9, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nn_bwd_dx(8, 0, lp.w_k_or_dt, 9, 0, m, kv_dim, d, kv_dim, d, d, 1.0, 1.0)?;
            stage_b_cuda_gemm_nn_bwd_dx(10, 0, lp.w_v_off, 9, 0, m, kv_dim, d, kv_dim, d, d, 1.0, 1.0)?;
        }

        // RMSNorm 1 Backward accumulated in-place into Buf 5 (dx_cur = dx_mid + dx_from_seq)
        stage_b_cuda_rmsnorm_bwd(
            9,
            0,
            200,
            x_in_off,
            200,
            irms1_off,
            lp.rms1_off,
            5,
            0,
            lp.rms1_off,
            m,
            d,
            d,
            0,
            1.0,
            1.0,
        )?;
    }

    // 6. Token Embedding Scatter-Add on RTX 3050 directly from Buf 5!
    stage_b_cuda_embed_bwd_staged(5, spec.tok_emb_off, m, d, v)?;

    if let Some(out_g) = out_grads_opt {
        *out_g = v72_1_vec_f32(spec.total_params, 0.0);
        stage_b_cuda_download_grads(out_g)?;
    }

    let (l0_sum, l1_sum, l2_sum, expert_counts) = stage_b_cuda_collect_step_metrics(spec.moe_experts)?;
    let denom_f64 = active_denom.max(1.0) as f64;
    let loss_s0 = if w_s0 > 0.0 { l0_sum / denom_f64 } else { 0.0 };
    let loss_s1 = if w_s1 > 0.0 { l1_sum / denom_f64 } else { 0.0 };
    let loss_s2 = if w_s2 > 0.0 { l2_sum / denom_f64 } else { 0.0 };

    let mut global_gnorm: f32 = 0.0;
    if run_adamw {
        global_gnorm = stage_b_cuda_grad_norm_and_adamw_step(
            lr,
            0.9_f32,
            0.95_f32,
            step_1based,
            1e-8_f32,
            wd,
            1.0_f32,
            spec.total_params,
        )?;

        // Auxiliary-loss-free DeepSeek-V3 style router bias balancing (64 bytes only!)
        if alpha_moe > 0.0 && spec.moe_experts > 1 {
            stage_b_cuda_download_param_range(spec.b_router_off, host_params, spec.moe_experts)?;
            let target_cnt = ((m * V74_1_MOE_TOP_K) as f32) / (spec.moe_experts as f32);
            let bias_step = 0.001_f32;
            let mut mean_b: f32 = 0.0;
            let mut e_i: usize = 0;
            while e_i < spec.moe_experts {
                let cnt = *expert_counts.get(e_i).unwrap_or(&0) as f32;
                if let Some(bs) = host_params.get_mut(spec.b_router_off + e_i) {
                    if cnt < target_cnt * 0.85 {
                        *bs += bias_step;
                    } else if cnt > target_cnt * 1.15 {
                        *bs -= bias_step;
                    }
                    mean_b += *bs;
                }
                e_i += 1;
            }
            mean_b /= spec.moe_experts as f32;
            let mut e_j: usize = 0;
            while e_j < spec.moe_experts {
                if let Some(bs) = host_params.get_mut(spec.b_router_off + e_j) {
                    *bs -= mean_b;
                }
                e_j += 1;
            }
            stage_b_cuda_upload_param_range(spec.b_router_off, host_params, spec.moe_experts)?;
        }
    }

    let touched = expert_counts.iter().filter(|c| **c > 0).count();
    let total_w = (w_s0 as f64) * loss_s0 + (w_s1 as f64) * loss_s1 + (w_s2 as f64) * loss_s2;

    Ok(V74_1BatchStepStats {
        loss_s0,
        loss_s1,
        loss_s2,
        total_weighted_loss: total_w,
        prompt_grad_norm: prompt_grad_sq.sqrt(),
        global_grad_norm: global_gnorm,
        experts_touched_in_batch: touched,
    })
}

// =============================================================================
// INCREMENTAL O(1)-STEP KV-CACHE + MAMBA-STATE AUTOREGRESSIVE INFERENCE ENGINE
// Bit-equivalent to batched forward pass, enabling <2ms/token generation!
// =============================================================================
pub struct V74_1KvInferenceState {
    pub cur_pos: usize,
    pub use_e8_kv_cache: bool,
    pub k_cache: Vec<Vec<f32>>, // per layer: seq_cap * kv_dim (FP32 exact mode)
    pub e8_k_cache: Vec<Vec<(sh4z_e8_kv_lut::E8Key128, sh4z_e8_kv_lut::E8Key128, f32, f32)>>, // 80B/tok/layer E8 LUT mode
    pub v_cache: Vec<Vec<f32>>, // per layer: seq_cap * kv_dim
    pub mamba_state: Vec<Vec<f32>>, // per layer: d_model
    // Reusable zero-allocation single-token workspace buffers (`0` heap allocs per layer per token!)
    ws_x: Vec<f32>,
    ws_norm: Vec<f32>,
    ws_q: Vec<f32>,
    ws_k: Vec<f32>,
    ws_v: Vec<f32>,
    ws_attn: Vec<f32>,
    ws_sub1: Vec<f32>,
    ws_gate: Vec<f32>,
    ws_up: Vec<f32>,
    ws_swi: Vec<f32>,
    ws_scores: Vec<f32>,
    ws_hs0: Vec<f32>,
    ws_hd1: Vec<f32>,
    ws_hs1: Vec<f32>,
    ws_hs2: Vec<f32>,
    ws_moe_logits: Vec<f32>,
    ws_moe_g: Vec<f32>,
    ws_moe_u: Vec<f32>,
    ws_moe_swi: Vec<f32>,
    ws_moe_y1: Vec<f32>,
    ws_moe_y2: Vec<f32>,
    ws_moe_delta: Vec<f32>,
}

impl Clone for V74_1KvInferenceState {
    fn clone(&self) -> Self {
        Self {
            cur_pos: self.cur_pos,
            use_e8_kv_cache: self.use_e8_kv_cache,
            k_cache: self.k_cache.clone(),
            e8_k_cache: self.e8_k_cache.clone(),
            v_cache: self.v_cache.clone(),
            mamba_state: self.mamba_state.clone(),
            ws_x: self.ws_x.clone(),
            ws_norm: self.ws_norm.clone(),
            ws_q: self.ws_q.clone(),
            ws_k: self.ws_k.clone(),
            ws_v: self.ws_v.clone(),
            ws_attn: self.ws_attn.clone(),
            ws_sub1: self.ws_sub1.clone(),
            ws_gate: self.ws_gate.clone(),
            ws_up: self.ws_up.clone(),
            ws_swi: self.ws_swi.clone(),
            ws_scores: self.ws_scores.clone(),
            ws_hs0: self.ws_hs0.clone(),
            ws_hd1: self.ws_hd1.clone(),
            ws_hs1: self.ws_hs1.clone(),
            ws_hs2: self.ws_hs2.clone(),
            ws_moe_logits: self.ws_moe_logits.clone(),
            ws_moe_g: self.ws_moe_g.clone(),
            ws_moe_u: self.ws_moe_u.clone(),
            ws_moe_swi: self.ws_moe_swi.clone(),
            ws_moe_y1: self.ws_moe_y1.clone(),
            ws_moe_y2: self.ws_moe_y2.clone(),
            ws_moe_delta: self.ws_moe_delta.clone(),
        }
    }
}

impl V74_1KvInferenceState {
    pub fn new(spec: &V74_1ModelSpec) -> Self {
        Self::new_with_mode(spec, false)
    }

    pub fn new_e8_quantized(spec: &V74_1ModelSpec) -> Self {
        Self::new_with_mode(spec, true)
    }

    fn new_with_mode(spec: &V74_1ModelSpec, use_e8_kv: bool) -> Self {
        let kv_dim = spec.kv_heads * spec.head_dim;
        let d = spec.d_model;
        let d0 = spec.d_shell0;
        let d1 = d.saturating_sub(d0);
        let mut kc = Vec::with_capacity(spec.num_layers);
        let mut ekc = Vec::with_capacity(spec.num_layers);
        let mut vc = Vec::with_capacity(spec.num_layers);
        let mut ms = Vec::with_capacity(spec.num_layers);
        let mut l: usize = 0;
        while l < spec.num_layers {
            let is_m = v74_1_is_mamba_layer(l);
            if is_m {
                kc.push(Vec::new());
                ekc.push(Vec::new());
                vc.push(Vec::new());
                ms.push(v72_1_vec_f32(d, 0.0));
            } else {
                kc.push(if use_e8_kv { Vec::new() } else { Vec::with_capacity(256 * kv_dim) });
                ekc.push(if use_e8_kv { Vec::with_capacity(256) } else { Vec::new() });
                vc.push(Vec::with_capacity(256 * kv_dim));
                ms.push(Vec::new());
            }
            l += 1;
        }
        Self {
            cur_pos: 0,
            use_e8_kv_cache: use_e8_kv,
            k_cache: kc,
            e8_k_cache: ekc,
            v_cache: vc,
            mamba_state: ms,
            ws_x: v72_1_vec_f32(d, 0.0),
            ws_norm: v72_1_vec_f32(d, 0.0),
            ws_q: v72_1_vec_f32(d, 0.0),
            ws_k: v72_1_vec_f32(kv_dim.max(d), 0.0),
            ws_v: v72_1_vec_f32(kv_dim, 0.0),
            ws_attn: v72_1_vec_f32(d, 0.0),
            ws_sub1: v72_1_vec_f32(d, 0.0),
            ws_gate: v72_1_vec_f32(spec.d_ff, 0.0),
            ws_up: v72_1_vec_f32(spec.d_ff, 0.0),
            ws_swi: v72_1_vec_f32(spec.d_ff, 0.0),
            ws_scores: Vec::with_capacity(512),
            ws_hs0: v72_1_vec_f32(d0, 0.0),
            ws_hd1: v72_1_vec_f32(d1, 0.0),
            ws_hs1: v72_1_vec_f32(d, 0.0),
            ws_hs2: v72_1_vec_f32(d, 0.0),
            ws_moe_logits: v72_1_vec_f32(spec.moe_experts, 0.0),
            ws_moe_g: v72_1_vec_f32(spec.moe_exp_dim, 0.0),
            ws_moe_u: v72_1_vec_f32(spec.moe_exp_dim, 0.0),
            ws_moe_swi: v72_1_vec_f32(spec.moe_exp_dim, 0.0),
            ws_moe_y1: v72_1_vec_f32(d, 0.0),
            ws_moe_y2: v72_1_vec_f32(d, 0.0),
            ws_moe_delta: v72_1_vec_f32(d, 0.0),
        }
    }

    pub fn per_layer_workspace_ptrs_and_caps(&self) -> Vec<(usize, usize)> {
        let mut snap = Vec::with_capacity(20);
        snap.push((self.ws_x.as_ptr() as usize, self.ws_x.capacity()));
        snap.push((self.ws_norm.as_ptr() as usize, self.ws_norm.capacity()));
        snap.push((self.ws_q.as_ptr() as usize, self.ws_q.capacity()));
        snap.push((self.ws_k.as_ptr() as usize, self.ws_k.capacity()));
        snap.push((self.ws_v.as_ptr() as usize, self.ws_v.capacity()));
        snap.push((self.ws_attn.as_ptr() as usize, self.ws_attn.capacity()));
        snap.push((self.ws_sub1.as_ptr() as usize, self.ws_sub1.capacity()));
        snap.push((self.ws_gate.as_ptr() as usize, self.ws_gate.capacity()));
        snap.push((self.ws_up.as_ptr() as usize, self.ws_up.capacity()));
        snap.push((self.ws_swi.as_ptr() as usize, self.ws_swi.capacity()));
        snap.push((self.ws_hs0.as_ptr() as usize, self.ws_hs0.capacity()));
        snap.push((self.ws_hd1.as_ptr() as usize, self.ws_hd1.capacity()));
        snap.push((self.ws_hs1.as_ptr() as usize, self.ws_hs1.capacity()));
        snap.push((self.ws_hs2.as_ptr() as usize, self.ws_hs2.capacity()));
        snap.push((self.ws_moe_logits.as_ptr() as usize, self.ws_moe_logits.capacity()));
        snap.push((self.ws_moe_g.as_ptr() as usize, self.ws_moe_g.capacity()));
        snap.push((self.ws_moe_u.as_ptr() as usize, self.ws_moe_u.capacity()));
        snap.push((self.ws_moe_swi.as_ptr() as usize, self.ws_moe_swi.capacity()));
        snap.push((self.ws_moe_y1.as_ptr() as usize, self.ws_moe_y1.capacity()));
        snap.push((self.ws_moe_y2.as_ptr() as usize, self.ws_moe_y2.capacity()));
        snap.push((self.ws_moe_delta.as_ptr() as usize, self.ws_moe_delta.capacity()));
        snap
    }
}

pub struct V74_1StepOut {
    pub h_s0_384: Vec<f32>,
    pub h_s1_768: Vec<f32>,
    pub logits_s0: Vec<f32>,
    pub logits_s1: Vec<f32>,
    pub logits_s2_moe: Vec<f32>,
    pub top1_expert: usize,
    pub top2_expert: usize,
}

// =============================================================================
// WAVE D: K=512 SPHERICAL K-MEANS CLUSTERED LM_HEAD INDEX
// =============================================================================
pub struct V74_1ClusteredLmHeadIndex {
    pub num_clusters: usize,
    pub d_model: usize,
    pub centroids: Vec<f32>, // num_clusters * d_model
    pub cluster_members: Vec<Vec<u16>>,
    pub pinned_tokens: Vec<u16>,
}

static V74_1_K512_HEAD_CACHE: RwLock<Option<(String, std::sync::Arc<V74_1ClusteredLmHeadIndex>)>> =
    RwLock::new(None);

pub fn v74_1_build_k512_lm_head_index(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    num_clusters: usize,
) -> V74_1ClusteredLmHeadIndex {
    let v = spec.vocab;
    let d = spec.d_model;
    let k_cl = num_clusters.max(1).min(v.max(1));

    // L2-normalize vocabulary rows for spherical cosine clustering
    let mut norm_rows = v72_1_vec_f32(v * d, 0.0);
    let mut r: usize = 0;
    while r < v {
        let base = spec.lm_head_off + r * d;
        let sq = simd_avx2_fma_dot_offset_f32(params, base, params, base, d);
        let inv_n = 1.0_f32 / sq.max(1e-12_f32).sqrt();
        let dst_b = r * d;
        let mut c: usize = 0;
        while c < d {
            if let Some(slot) = norm_rows.get_mut(dst_b + c) {
                *slot = (*params.get(base + c).unwrap_or(&0.0)) * inv_n;
            }
            c += 1;
        }
        r += 1;
    }

    // Deterministic strided seed centroids across vocabulary
    let mut centroids = v72_1_vec_f32(k_cl * d, 0.0);
    let mut ci: usize = 0;
    while ci < k_cl {
        let seed_r = ((ci * v) / k_cl).min(v.saturating_sub(1));
        let mut c: usize = 0;
        while c < d {
            if let Some(slot) = centroids.get_mut(ci * d + c) {
                *slot = *norm_rows.get(seed_r * d + c).unwrap_or(&0.0);
            }
            c += 1;
        }
        ci += 1;
    }

    let mut assignments: Vec<usize> = (0..v).map(|_| 0usize).collect();
    let mut iter: usize = 0;
    while iter < 3 {
        if rayon::current_thread_index().is_none() {
            assignments = (0..v)
                .into_par_iter()
                .map(|ri| {
                    let rb = ri * d;
                    let mut best_c = 0usize;
                    let mut best_s = f32::NEG_INFINITY;
                    let mut cj: usize = 0;
                    while cj < k_cl {
                        let s = simd_avx2_fma_dot_offset_f32(&norm_rows, rb, &centroids, cj * d, d);
                        if s > best_s {
                            best_s = s;
                            best_c = cj;
                        }
                        cj += 1;
                    }
                    best_c
                })
                .collect();
        } else {
            let mut ri: usize = 0;
            while ri < v {
                let rb = ri * d;
                let mut best_c = 0usize;
                let mut best_s = f32::NEG_INFINITY;
                let mut cj: usize = 0;
                while cj < k_cl {
                    let s = simd_avx2_fma_dot_offset_f32(&norm_rows, rb, &centroids, cj * d, d);
                    if s > best_s {
                        best_s = s;
                        best_c = cj;
                    }
                    cj += 1;
                }
                if let Some(a_slot) = assignments.get_mut(ri) {
                    *a_slot = best_c;
                }
                ri += 1;
            }
        }

        centroids.fill(0.0);
        let mut counts: Vec<usize> = (0..k_cl).map(|_| 0usize).collect();
        let mut r2: usize = 0;
        while r2 < v {
            let cl = *assignments.get(r2).unwrap_or(&0);
            if let Some(cnt) = counts.get_mut(cl) {
                *cnt += 1;
            }
            simd_avx2_fma_axpy_offset_f32(&mut centroids, cl * d, &norm_rows, r2 * d, 1.0, d);
            r2 += 1;
        }
        let mut cj: usize = 0;
        while cj < k_cl {
            let cnt = *counts.get(cj).unwrap_or(&0);
            if cnt == 0 {
                let fb = ((cj * v) / k_cl).min(v.saturating_sub(1));
                let mut c: usize = 0;
                while c < d {
                    if let Some(slot) = centroids.get_mut(cj * d + c) {
                        *slot = *norm_rows.get(fb * d + c).unwrap_or(&0.0);
                    }
                    c += 1;
                }
            } else {
                let sq = simd_avx2_fma_dot_offset_f32(&centroids, cj * d, &centroids, cj * d, d);
                let inv_n = 1.0_f32 / sq.max(1e-12_f32).sqrt();
                let mut c: usize = 0;
                while c < d {
                    if let Some(slot) = centroids.get_mut(cj * d + c) {
                        *slot *= inv_n;
                    }
                    c += 1;
                }
            }
            cj += 1;
        }
        iter += 1;
    }

    let mut cluster_members: Vec<Vec<u16>> = Vec::with_capacity(k_cl);
    let mut cj: usize = 0;
    while cj < k_cl {
        cluster_members.push(Vec::new());
        cj += 1;
    }
    let mut ri: usize = 0;
    while ri < v {
        let cl = *assignments.get(ri).unwrap_or(&0);
        if let Some(mem) = cluster_members.get_mut(cl) {
            mem.push(ri as u16);
        }
        ri += 1;
    }

    // Always pin raw byte tokens + ChatML control tokens (0..272) for guaranteed byte/EOS reachability
    let pin_lim = 272usize.min(v);
    let mut pinned_tokens: Vec<u16> = Vec::with_capacity(pin_lim);
    let mut pi: usize = 0;
    while pi < pin_lim {
        pinned_tokens.push(pi as u16);
        pi += 1;
    }

    V74_1ClusteredLmHeadIndex {
        num_clusters: k_cl,
        d_model: d,
        centroids,
        cluster_members,
        pinned_tokens,
    }
}

pub fn v74_1_get_or_build_k512_lm_head_index(
    ckpt: &V74_1Loaded50mCheckpoint,
) -> std::sync::Arc<V74_1ClusteredLmHeadIndex> {
    if let Ok(rg) = V74_1_K512_HEAD_CACHE.read() {
        if let Some((ref sha, ref arc_idx)) = *rg {
            if sha == &ckpt.sha256 {
                return std::sync::Arc::clone(arc_idx);
            }
        }
    }
    let built = std::sync::Arc::new(v74_1_build_k512_lm_head_index(&ckpt.spec, &ckpt.params, 512));
    if let Ok(mut wg) = V74_1_K512_HEAD_CACHE.write() {
        *wg = Some((ckpt.sha256.clone(), std::sync::Arc::clone(&built)));
    }
    built
}

pub fn v74_1_eval_clustered_lm_head_top_c(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    idx: &V74_1ClusteredLmHeadIndex,
    h_in: &Vec<f32>,
    top_clusters: usize,
) -> Vec<f32> {
    let k_cl = idx.num_clusters;
    let d = spec.d_model;
    let take_c = top_clusters.max(1).min(k_cl);
    if take_c >= k_cl {
        let mut full_out = v72_1_vec_f32(spec.vocab, 0.0);
        simd_avx2_fma_matvec_into(
            params,
            spec.lm_head_off,
            h_in,
            &mut full_out,
            spec.vocab,
            d,
            d,
            Some((params.as_slice(), spec.lm_bias_off)),
        );
        return full_out;
    }

    let mut c_scores = v72_1_vec_f32(k_cl, 0.0);
    simd_avx2_fma_matvec_into(&idx.centroids, 0, h_in, &mut c_scores, k_cl, d, d, None);
    let mut order: Vec<(usize, f32)> = Vec::with_capacity(k_cl);
    let mut ci: usize = 0;
    while ci < k_cl {
        order.push((ci, *c_scores.get(ci).unwrap_or(&f32::NEG_INFINITY)));
        ci += 1;
    }
    order.select_nth_unstable_by(take_c.saturating_sub(1), |a, b| {
        b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut out = v72_1_vec_f32(spec.vocab, f32::NEG_INFINITY);
    simd_avx2_fma_sparse_rows_matvec_into(
        params,
        spec.lm_head_off,
        h_in,
        &idx.pinned_tokens,
        &mut out,
        d,
        d,
        Some((params.as_slice(), spec.lm_bias_off)),
    );
    let mut sel_i: usize = 0;
    while sel_i < take_c {
        if let Some((cid, _)) = order.get(sel_i) {
            if let Some(members) = idx.cluster_members.get(*cid) {
                simd_avx2_fma_sparse_rows_matvec_into(
                    params,
                    spec.lm_head_off,
                    h_in,
                    members,
                    &mut out,
                    d,
                    d,
                    Some((params.as_slice(), spec.lm_bias_off)),
                );
            }
        }
        sel_i += 1;
    }
    out
}

pub fn v74_1_step_single_token_kv(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    state: &mut V74_1KvInferenceState,
    tok: u16,
    gamma_shell1: f32,
    alpha_moe: f32,
    compute_all_3_shell_logits: bool,
) -> V74_1StepOut {
    v74_1_step_single_token_kv_ex(
        spec,
        params,
        state,
        tok,
        gamma_shell1,
        alpha_moe,
        compute_all_3_shell_logits,
        true,
    )
}

pub fn v74_1_step_single_token_kv_clustered(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    state: &mut V74_1KvInferenceState,
    tok: u16,
    gamma_shell1: f32,
    alpha_moe: f32,
    cluster_idx: &V74_1ClusteredLmHeadIndex,
    top_clusters: usize,
    need_output_logits: bool,
) -> V74_1StepOut {
    v74_1_step_single_token_kv_core(
        spec,
        params,
        state,
        tok,
        gamma_shell1,
        alpha_moe,
        false,
        need_output_logits,
        Some((cluster_idx, top_clusters)),
    )
}

pub fn v74_1_step_single_token_kv_ex(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    state: &mut V74_1KvInferenceState,
    tok: u16,
    gamma_shell1: f32,
    alpha_moe: f32,
    compute_all_3_shell_logits: bool,
    need_output_logits: bool,
) -> V74_1StepOut {
    v74_1_step_single_token_kv_core(
        spec,
        params,
        state,
        tok,
        gamma_shell1,
        alpha_moe,
        compute_all_3_shell_logits,
        need_output_logits,
        None,
    )
}

fn v74_1_step_single_token_kv_core(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    state: &mut V74_1KvInferenceState,
    tok: u16,
    gamma_shell1: f32,
    alpha_moe: f32,
    compute_all_3_shell_logits: bool,
    need_output_logits: bool,
    clustered_opt: Option<(&V74_1ClusteredLmHeadIndex, usize)>,
) -> V74_1StepOut {
    let d = spec.d_model;
    let d0 = spec.d_shell0;
    let d1 = d - d0;
    let kv_dim = spec.kv_heads * spec.head_dim;
    let pos = state.cur_pos;

    let tok_idx = (tok as usize).min(spec.vocab.saturating_sub(1));
    let emb_base = spec.tok_emb_off + tok_idx * d;
    let mut i: usize = 0;
    while i < d {
        if let Some(s) = state.ws_x.get_mut(i) {
            *s = *params.get(emb_base + i).unwrap_or(&0.0);
        }
        i += 1;
    }

    let group_sz = (spec.q_heads / spec.kv_heads.max(1)).max(1);
    let scale = 1.0_f32 / (spec.head_dim as f32).sqrt();
    let e8_active = state.use_e8_kv_cache && kv_dim == 256 && spec.head_dim == 64;

    for lp in spec.layers.iter() {
        v74_1_rmsnorm_1row_into(&state.ws_x, 0, params, lp.rms1_off, &mut state.ws_norm, d);
        if lp.is_mamba {
            simd_avx2_fma_dual_matvec_into(
                params,
                lp.w_q_or_in,
                params,
                lp.w_k_or_dt,
                &state.ws_norm,
                &mut state.ws_q,
                &mut state.ws_k,
                d,
                d,
            );
            if let Some(ms) = state.mamba_state.get_mut(lp.layer_idx) {
                let mut c: usize = 0;
                while c < d {
                    let z = (*state.ws_k.get(c).unwrap_or(&0.0))
                        + (*params.get(lp.b_decay_off + c).unwrap_or(&1.4));
                    let al = 1.0_f32 / (1.0_f32 + (-z).exp());
                    let prev = *ms.get(c).unwrap_or(&0.0);
                    let nxt = al * prev + (1.0_f32 - al) * (*state.ws_q.get(c).unwrap_or(&0.0));
                    if let Some(m_slot) = ms.get_mut(c) {
                        *m_slot = nxt;
                    }
                    if let Some(s_slot) = state.ws_attn.get_mut(c) {
                        *s_slot = nxt;
                    }
                    c += 1;
                }
            }
            simd_avx2_fma_matvec_into(
                params,
                lp.w_o_or_out,
                &state.ws_attn,
                &mut state.ws_sub1,
                d,
                d,
                d,
                None,
            );
        } else {
            simd_avx2_fma_matvec_into(params, lp.w_q_or_in, &state.ws_norm, &mut state.ws_q, d, d, d, None);
            simd_avx2_fma_dual_matvec_into(
                params,
                lp.w_k_or_dt,
                params,
                lp.w_v_off,
                &state.ws_norm,
                &mut state.ws_k,
                &mut state.ws_v,
                kv_dim,
                d,
            );

            let mut p_i: usize = 0;
            while p_i * 2 + 1 < spec.head_dim {
                let (sin_t, cos_t) = v74_1_rope_angle(pos, p_i, spec.head_dim);
                let c0 = p_i * 2;
                let c1 = c0 + 1;
                let mut hq: usize = 0;
                while hq < spec.q_heads {
                    let off = hq * spec.head_dim;
                    let q0 = *state.ws_q.get(off + c0).unwrap_or(&0.0);
                    let q1 = *state.ws_q.get(off + c1).unwrap_or(&0.0);
                    if let Some(s0) = state.ws_q.get_mut(off + c0) {
                        *s0 = q0 * cos_t - q1 * sin_t;
                    }
                    if let Some(s1) = state.ws_q.get_mut(off + c1) {
                        *s1 = q0 * sin_t + q1 * cos_t;
                    }
                    hq += 1;
                }
                let mut hk: usize = 0;
                while hk < spec.kv_heads {
                    let off = hk * spec.head_dim;
                    let k0 = *state.ws_k.get(off + c0).unwrap_or(&0.0);
                    let k1 = *state.ws_k.get(off + c1).unwrap_or(&0.0);
                    if let Some(s0) = state.ws_k.get_mut(off + c0) {
                        *s0 = k0 * cos_t - k1 * sin_t;
                    }
                    if let Some(s1) = state.ws_k.get_mut(off + c1) {
                        *s1 = k0 * sin_t + k1 * cos_t;
                    }
                    hk += 1;
                }
                p_i += 1;
            }

            if e8_active {
                let encoded = e8_kv_encode_256d_pair(&state.ws_k);
                if let Some(ekc) = state.e8_k_cache.get_mut(lp.layer_idx) {
                    ekc.push(encoded);
                }
            } else if let Some(kc) = state.k_cache.get_mut(lp.layer_idx) {
                let mut ki: usize = 0;
                while ki < kv_dim {
                    kc.push(*state.ws_k.get(ki).unwrap_or(&0.0));
                    ki += 1;
                }
            }
            if let Some(vc) = state.v_cache.get_mut(lp.layer_idx) {
                let mut vi: usize = 0;
                while vi < kv_dim {
                    vc.push(*state.ws_v.get(vi).unwrap_or(&0.0));
                    vi += 1;
                }
            }

            let seq_len = pos + 1;
            if state.ws_scores.len() < seq_len {
                state.ws_scores.resize(seq_len, 0.0);
            }
            state.ws_attn.fill(0.0);

            if e8_active {
                if let (Some(ekc), Some(vc)) = (
                    state.e8_k_cache.get(lp.layer_idx),
                    state.v_cache.get(lp.layer_idx),
                ) {
                    let mut hq: usize = 0;
                    while hq < spec.q_heads {
                        let hk = (hq / group_sz).min(spec.kv_heads.saturating_sub(1));
                        let q_off = hq * spec.head_dim;
                        let (qlut, sq) = e8_kv_build_head64_lut(&state.ws_q, q_off, (hk & 1) == 1);
                        let mut max_s: f32 = f32::NEG_INFINITY;
                        let mut s_i: usize = 0;
                        while s_i < seq_len {
                            let dot = if let Some((ek0, ek1, sk0, sk1)) = ekc.get(s_i) {
                                if hk < 2 {
                                    e8_kv_score_head64_lut(&qlut, sq, ek0, *sk0)
                                } else {
                                    e8_kv_score_head64_lut(&qlut, sq, ek1, *sk1)
                                }
                            } else {
                                0.0_f32
                            };
                            let sc = dot * scale;
                            if sc > max_s {
                                max_s = sc;
                            }
                            if let Some(ss) = state.ws_scores.get_mut(s_i) {
                                *ss = sc;
                            }
                            s_i += 1;
                        }
                        let mut sum_e: f32 = 0.0;
                        let mut s2: usize = 0;
                        while s2 < seq_len {
                            let ev = ((*state.ws_scores.get(s2).unwrap_or(&0.0)) - max_s).exp();
                            if let Some(ss) = state.ws_scores.get_mut(s2) {
                                *ss = ev;
                            }
                            sum_e += ev;
                            s2 += 1;
                        }
                        let inv_sum = 1.0_f32 / sum_e.max(1e-12);
                        let mut s3: usize = 0;
                        while s3 < seq_len {
                            let pw = (*state.ws_scores.get(s3).unwrap_or(&0.0)) * inv_sum;
                            let v_off = s3 * kv_dim + hk * spec.head_dim;
                            simd_avx2_fma_axpy_offset_f32(&mut state.ws_attn, q_off, vc, v_off, pw, spec.head_dim);
                            s3 += 1;
                        }
                        hq += 1;
                    }
                }
            } else if let (Some(kc), Some(vc)) = (
                state.k_cache.get(lp.layer_idx),
                state.v_cache.get(lp.layer_idx),
            ) {
                let mut hq: usize = 0;
                while hq < spec.q_heads {
                    let hk = (hq / group_sz).min(spec.kv_heads.saturating_sub(1));
                    let q_off = hq * spec.head_dim;
                    let mut max_s: f32 = f32::NEG_INFINITY;
                    let mut s_i: usize = 0;
                    while s_i < seq_len {
                        let k_off = s_i * kv_dim + hk * spec.head_dim;
                        let dot = simd_avx2_fma_dot_offset_f32(&state.ws_q, q_off, kc, k_off, spec.head_dim);
                        let sc = dot * scale;
                        if sc > max_s {
                            max_s = sc;
                        }
                        if let Some(ss) = state.ws_scores.get_mut(s_i) {
                            *ss = sc;
                        }
                        s_i += 1;
                    }
                    let mut sum_e: f32 = 0.0;
                    let mut s2: usize = 0;
                    while s2 < seq_len {
                        let ev = ((*state.ws_scores.get(s2).unwrap_or(&0.0)) - max_s).exp();
                        if let Some(ss) = state.ws_scores.get_mut(s2) {
                            *ss = ev;
                        }
                        sum_e += ev;
                        s2 += 1;
                    }
                    let inv_sum = 1.0_f32 / sum_e.max(1e-12);
                    let mut s3: usize = 0;
                    while s3 < seq_len {
                        let pw = (*state.ws_scores.get(s3).unwrap_or(&0.0)) * inv_sum;
                        let v_off = s3 * kv_dim + hk * spec.head_dim;
                        simd_avx2_fma_axpy_offset_f32(&mut state.ws_attn, q_off, vc, v_off, pw, spec.head_dim);
                        s3 += 1;
                    }
                    hq += 1;
                }
            }
            simd_avx2_fma_matvec_into(
                params,
                lp.w_o_or_out,
                &state.ws_attn,
                &mut state.ws_sub1,
                d,
                d,
                d,
                None,
            );
        }

        simd_avx2_fma_axpy_offset_f32(&mut state.ws_x, 0, &state.ws_sub1, 0, 1.0, d);

        v74_1_rmsnorm_1row_into(&state.ws_x, 0, params, lp.rms2_off, &mut state.ws_norm, d);
        simd_avx2_fma_dual_matvec_into(
            params,
            lp.w_gate_off,
            params,
            lp.w_up_off,
            &state.ws_norm,
            &mut state.ws_gate,
            &mut state.ws_up,
            spec.d_ff,
            d,
        );
        let mut fi: usize = 0;
        while fi < spec.d_ff {
            let gv = *state.ws_gate.get(fi).unwrap_or(&0.0);
            let uv = *state.ws_up.get(fi).unwrap_or(&0.0);
            let sig = 1.0_f32 / (1.0_f32 + (-gv).exp());
            if let Some(sw) = state.ws_swi.get_mut(fi) {
                *sw = (gv * sig) * uv;
            }
            fi += 1;
        }
        simd_avx2_fma_matvec_into(
            params,
            lp.w_down_off,
            &state.ws_swi,
            &mut state.ws_sub1,
            d,
            spec.d_ff,
            spec.d_ff,
            None,
        );
        simd_avx2_fma_axpy_offset_f32(&mut state.ws_x, 0, &state.ws_sub1, 0, 1.0, d);
    }

    state.cur_pos += 1;

    if !need_output_logits {
        return V74_1StepOut {
            h_s0_384: Vec::new(),
            h_s1_768: Vec::new(),
            logits_s0: Vec::new(),
            logits_s1: Vec::new(),
            logits_s2_moe: Vec::new(),
            top1_expert: 0,
            top2_expert: 1,
        };
    }

    v74_1_rmsnorm_1row_into(&state.ws_x, 0, params, spec.rms_final_s0_off, &mut state.ws_hs0, d0);
    v74_1_rmsnorm_1row_into(&state.ws_x, d0, params, spec.rms_final_s1_off, &mut state.ws_hd1, d1);

    let mut ck: usize = 0;
    while ck < d0 {
        if let Some(s) = state.ws_hs1.get_mut(ck) {
            *s = *state.ws_hs0.get(ck).unwrap_or(&0.0);
        }
        ck += 1;
    }
    let mut cl: usize = 0;
    while cl < d1 {
        if let Some(s) = state.ws_hs1.get_mut(d0 + cl) {
            *s = gamma_shell1 * (*state.ws_hd1.get(cl).unwrap_or(&0.0));
        }
        cl += 1;
    }

    let (top1_expert, top2_expert) = v74_1_sparse_moe_1row_into(
        spec,
        params,
        &state.ws_hs1,
        &mut state.ws_moe_logits,
        &mut state.ws_moe_g,
        &mut state.ws_moe_u,
        &mut state.ws_moe_swi,
        &mut state.ws_moe_y1,
        &mut state.ws_moe_y2,
        &mut state.ws_moe_delta,
    );
    let mut cm: usize = 0;
    while cm < d {
        if let Some(s) = state.ws_hs2.get_mut(cm) {
            *s = (*state.ws_hs1.get(cm).unwrap_or(&0.0))
                + alpha_moe * (*state.ws_moe_delta.get(cm).unwrap_or(&0.0));
        }
        cm += 1;
    }

    let logits_s2_moe = if let Some((c_idx, top_c)) = clustered_opt {
        v74_1_eval_clustered_lm_head_top_c(spec, params, c_idx, &state.ws_hs2, top_c)
    } else {
        let mut out_s2 = v72_1_vec_f32(spec.vocab, 0.0);
        simd_avx2_fma_matvec_into(
            params,
            spec.lm_head_off,
            &state.ws_hs2,
            &mut out_s2,
            spec.vocab,
            d,
            d,
            Some((params.as_slice(), spec.lm_bias_off)),
        );
        out_s2
    };

    let (logits_s0, logits_s1) = if compute_all_3_shell_logits {
        let mut out_s0 = v72_1_vec_f32(spec.vocab, 0.0);
        let mut out_s1 = v72_1_vec_f32(spec.vocab, 0.0);
        simd_avx2_fma_matvec_into(
            params,
            spec.lm_head_off,
            &state.ws_hs0,
            &mut out_s0,
            spec.vocab,
            d0,
            d,
            Some((params.as_slice(), spec.lm_bias_off)),
        );
        let k_s1 = if gamma_shell1 == 0.0 { d0 } else { d };
        simd_avx2_fma_matvec_into(
            params,
            spec.lm_head_off,
            &state.ws_hs1,
            &mut out_s1,
            spec.vocab,
            k_s1,
            d,
            Some((params.as_slice(), spec.lm_bias_off)),
        );
        (out_s0, out_s1)
    } else {
        (Vec::new(), Vec::new())
    };

    V74_1StepOut {
        h_s0_384: if compute_all_3_shell_logits { state.ws_hs0.clone() } else { Vec::new() },
        h_s1_768: if compute_all_3_shell_logits { state.ws_hs1.clone() } else { Vec::new() },
        logits_s0,
        logits_s1,
        logits_s2_moe,
        top1_expert,
        top2_expert,
    }
}

// =============================================================================
// SH4Z v7410 50M CHECKPOINT SERIALIZER & PERSISTENT MEMORY CACHE
// =============================================================================
pub struct V74_1Loaded50mCheckpoint {
    pub spec: V74_1ModelSpec,
    pub params: Vec<f32>,
    pub trained_steps: u64,
    pub trained_tokens: u64,
    pub gamma_shell1: f32,
    pub alpha_moe: f32,
    pub sha256: String,
    pub file_bytes: u64,
}

static STAGE_B_50M_MODEL_CACHE: RwLock<Option<V74_1Loaded50mCheckpoint>> = RwLock::new(None);

pub fn v74_1_save_50m_sh4z_checkpoint(
    path: &str,
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    trained_steps: u64,
    trained_tokens: u64,
    gamma_shell1: f32,
    alpha_moe: f32,
) -> Result<(u64, String), String> {
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let header_bytes: usize = 64;
    let mut buf: Vec<u8> = Vec::with_capacity(header_bytes + params.len() * 4);
    v72_1_push_u32_le(&mut buf, V74_1_SH4Z_MAGIC_50M);
    v72_1_push_u32_le(&mut buf, V74_1_SH4Z_VERSION_50M);
    v72_1_push_u64_le(&mut buf, params.len() as u64);
    v72_1_push_u64_le(&mut buf, trained_steps);
    v72_1_push_u64_le(&mut buf, trained_tokens);
    v72_1_push_f32_le(&mut buf, gamma_shell1);
    v72_1_push_f32_le(&mut buf, alpha_moe);
    v72_1_push_u32_le(&mut buf, spec.num_layers as u32);
    v72_1_push_u32_le(&mut buf, spec.d_model as u32);
    v72_1_push_u32_le(&mut buf, spec.d_ff as u32);
    v72_1_push_u32_le(&mut buf, spec.moe_experts as u32);
    v72_1_push_u32_le(&mut buf, spec.vocab as u32);
    v72_1_push_u32_le(&mut buf, 0u32);

    for pv in params.iter() {
        v72_1_push_f32_le(&mut buf, *pv);
    }

    fs::write(path, &buf).map_err(|e| format!("WRITE_SH4Z_50M_ERR: {}", e))?;
    let sha = v72_1_sha256_hex(&buf);
    Ok((buf.len() as u64, sha))
}

pub fn v74_1_load_50m_sh4z_checkpoint(path: &str) -> Result<V74_1Loaded50mCheckpoint, String> {
    let raw = fs::read(path).map_err(|e| format!("READ_SH4Z_50M_ERR: {}", e))?;
    if raw.len() < 64 {
        return Err(String::from("SH4Z_50M_HEADER_TRUNCATED"));
    }
    let magic = v72_1_read_u32_le(&raw, 0);
    let ver = v72_1_read_u32_le(&raw, 4);
    if magic != V74_1_SH4Z_MAGIC_50M || ver != V74_1_SH4Z_VERSION_50M {
        return Err(String::from("SH4Z_50M_BAD_MAGIC_OR_VER"));
    }
    let p_count_lo = v72_1_read_u32_le(&raw, 8) as u64;
    let p_count_hi = v72_1_read_u32_le(&raw, 12) as u64;
    let p_count = (p_count_lo | (p_count_hi << 32)) as usize;

    let steps_lo = v72_1_read_u32_le(&raw, 16) as u64;
    let steps_hi = v72_1_read_u32_le(&raw, 20) as u64;
    let trained_steps = steps_lo | (steps_hi << 32);

    let toks_lo = v72_1_read_u32_le(&raw, 24) as u64;
    let toks_hi = v72_1_read_u32_le(&raw, 28) as u64;
    let trained_tokens = toks_lo | (toks_hi << 32);

    let gamma_shell1 = f32::from_bits(v72_1_read_u32_le(&raw, 32));
    let alpha_moe = f32::from_bits(v72_1_read_u32_le(&raw, 36));
    let spec = V74_1ModelSpec::canonical_50m();
    if p_count != spec.total_params || raw.len() < 64 + p_count * 4 {
        return Err(String::from("SH4Z_50M_PARAM_COUNT_MISMATCH"));
    }

    let mut params = Vec::with_capacity(p_count);
    let mut i: usize = 0;
    while i < p_count {
        let bits = v72_1_read_u32_le(&raw, 64 + i * 4);
        params.push(f32::from_bits(bits));
        i += 1;
    }
    let sha = v72_1_sha256_hex(&raw);
    Ok(V74_1Loaded50mCheckpoint {
        spec,
        params,
        trained_steps,
        trained_tokens,
        gamma_shell1,
        alpha_moe,
        sha256: sha,
        file_bytes: raw.len() as u64,
    })
}

pub fn v74_1_install_50m_in_memory_cache(ckpt: V74_1Loaded50mCheckpoint) {
    if let Ok(mut wg) = STAGE_B_50M_MODEL_CACHE.write() {
        *wg = Some(ckpt);
    }
}

pub const C_STAGE_B_SCALEUP_RECEIPT_JSON: &str =
    "03_vault/receipts/sh_xi_stage_b_50m_scaleup_receipt.json";

pub fn v74_1_try_ensure_50m_loaded() -> bool {
    {
        if let Ok(rg) = STAGE_B_50M_MODEL_CACHE.read() {
            if rg.is_some() {
                return true;
            }
        }
    }
    if Path::new(E_STAGE_B_FINAL_50M_SH4Z).exists() {
        if let Ok(ckpt) = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_FINAL_50M_SH4Z) {
            if Path::new(C_STAGE_B_SCALEUP_RECEIPT_JSON).exists() {
                if let Ok(rcpt_txt) = fs::read_to_string(C_STAGE_B_SCALEUP_RECEIPT_JSON) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&rcpt_txt) {
                        if let Some(exp_sha) = val.get("final_sh4z_sha256").and_then(|s| s.as_str()) {
                            if !exp_sha.is_empty() && exp_sha != ckpt.sha256 {
                                return false;
                            }
                        }
                    }
                }
            }
            v74_1_install_50m_in_memory_cache(ckpt);
            return true;
        }
    }
    false
}

pub struct V74_1Gen50mResult {
    pub new_tokens: Vec<u16>,
    pub mean_ent0: f64,
    pub mean_ent1: f64,
    pub mean_ent2: f64,
    pub mean_top1_prob: f64,
    pub top1_expert: usize,
    pub top2_expert: usize,
}

struct V74_1VocabStaticProps {
    has_square_bracket: Vec<bool>,
    ascii_lower_pieces: Vec<Vec<u8>>,
}

static V74_1_VOCAB_STATIC_PROPS: OnceLock<V74_1VocabStaticProps> = OnceLock::new();

fn v74_1_get_vocab_static_props() -> &'static V74_1VocabStaticProps {
    V74_1_VOCAB_STATIC_PROPS.get_or_init(|| {
        let bpe = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_get_bpe16k_tokenizer();
        let vn = bpe.id_to_bytes.len();
        let mut has_br: Vec<bool> = Vec::with_capacity(vn);
        let mut low_p: Vec<Vec<u8>> = Vec::with_capacity(vn);
        let mut i: usize = 0;
        while i < vn {
            if let Some(p) = bpe.id_to_bytes.get(i) {
                has_br.push(p.iter().any(|b| *b == 91_u8 || *b == 93_u8));
                low_p.push(p.iter().map(|b| b.to_ascii_lowercase()).collect());
            } else {
                has_br.push(false);
                low_p.push(Vec::new());
            }
            i += 1;
        }
        V74_1VocabStaticProps {
            has_square_bracket: has_br,
            ascii_lower_pieces: low_p,
        }
    })
}

pub fn v74_1_generate_with_50m_kv(
    prompt_tokens: &Vec<u16>,
    max_steps: usize,
    temp: f32,
    wants_json: bool,
    wants_zero_bracket: bool,
    forbidden_word_opt: Option<&str>,
    rng_seed: u64,
) -> Option<V74_1Gen50mResult> {
    if !v74_1_try_ensure_50m_loaded() {
        return None;
    }
    let guard = STAGE_B_50M_MODEL_CACHE.read().ok()?;
    let ckpt = guard.as_ref()?;
    let bpe = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_get_bpe16k_tokenizer();
    let v_props = v74_1_get_vocab_static_props();
    let mut kv = V74_1KvInferenceState::new(&ckpt.spec);

    let mut cur_out: V74_1StepOut = if prompt_tokens.is_empty() {
        v74_1_step_single_token_kv_ex(
            &ckpt.spec,
            &ckpt.params,
            &mut kv,
            0,
            ckpt.gamma_shell1,
            ckpt.alpha_moe,
            true,
            true,
        )
    } else {
        let last_idx = prompt_tokens.len() - 1;
        let mut pi: usize = 0;
        let mut lo_opt: Option<V74_1StepOut> = None;
        while pi < prompt_tokens.len() {
            let tk = *prompt_tokens.get(pi).unwrap_or(&0);
            let is_last = pi == last_idx;
            let st_o = v74_1_step_single_token_kv_ex(
                &ckpt.spec,
                &ckpt.params,
                &mut kv,
                tk,
                ckpt.gamma_shell1,
                ckpt.alpha_moe,
                is_last,
                is_last,
            );
            if is_last {
                lo_opt = Some(st_o);
            }
            pi += 1;
        }
        lo_opt?
    };

    let mut forbidden_tok_mask: Vec<bool> = Vec::new();
    let fw_low_opt = forbidden_word_opt.map(|w| w.to_ascii_lowercase());
    if let Some(ref fw_low) = fw_low_opt {
        let fw_b = fw_low.as_bytes();
        let vn = v_props.ascii_lower_pieces.len();
        forbidden_tok_mask.reserve(vn);
        let mut ti: usize = 0;
        while ti < vn {
            let hit = if fw_b.is_empty() {
                false
            } else {
                v_props
                    .ascii_lower_pieces
                    .get(ti)
                    .map(|p| p.windows(fw_b.len()).any(|w| w == fw_b))
                    .unwrap_or(false)
            };
            forbidden_tok_mask.push(hit);
            ti += 1;
        }
    }

    let mut json_fsm = if wants_json {
        Some(crate::v72_2_sh_xi_sparse_moe_chatml_sft_and_rag::V72_2JsonFsm::new())
    } else {
        None
    };
    let mut utf8_state = crate::v72_2_sh_xi_sparse_moe_chatml_sft_and_rag::V72_2Utf8ByteState::new();
    let mut rng_state = rng_seed;
    let mut new_tokens: Vec<u16> = Vec::new();
    let mut sum_e0: f64 = 0.0;
    let mut sum_e1: f64 = 0.0;
    let mut cnt_e01: usize = 0;
    let mut sum_e2: f64 = 0.0;
    let mut sum_p2: f64 = 0.0;
    let mut last_e1: usize = cur_out.top1_expert;
    let mut last_e2: usize = cur_out.top2_expert;
    let mut prev_tok: Option<u16> = None;
    let mut consec_same: usize = 0;
    let top_k: usize = 40;
    let tok_eos: usize = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::TOK_EOS as usize;
    let mut scratch_seam: Vec<u8> = Vec::with_capacity(64);

    let mut step: usize = 0;
    while step < max_steps {
        last_e1 = cur_out.top1_expert;
        last_e2 = cur_out.top2_expert;
        if !cur_out.logits_s0.is_empty() && !cur_out.logits_s1.is_empty() {
            let (e0_raw, _, _) =
                crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                    &cur_out.logits_s0,
                );
            let (e1_raw, _, _) =
                crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                    &cur_out.logits_s1,
                );
            sum_e0 += e0_raw;
            sum_e1 += e1_raw;
            cnt_e01 += 1;
        }
        let (e2_raw, _, mp2) =
            crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                &cur_out.logits_s2_moe,
            );
        sum_e2 += e2_raw;
        sum_p2 += mp2;

        let mut logits = cur_out.logits_s2_moe.clone();

        // Guard strictly against degenerate >= 10 consecutive identical token loops without distorting syntax
        if consec_same >= 10 {
            if let Some(pt) = prev_tok {
                if let Some(lg) = logits.get_mut(pt as usize) {
                    *lg -= 6.0_f32;
                }
            }
        }

        // Grammar, Zero-Bracket, and Forbidden-Word Logit Masking (0 injected tokens)
        if let Some(ref current_fsm) = json_fsm {
            let rem_steps = max_steps.saturating_sub(step);
            let near_end = step + 6 >= max_steps && !current_fsm.is_in_accept_state();
            let mut closer_found = false;
            if near_end {
                let mut scan_id: usize = 0;
                while scan_id < logits.len() {
                    if let Some(piece) = bpe.id_to_bytes.get(scan_id) {
                        let mut tf = current_fsm.clone();
                        if tf.feed_bytes(piece)
                            && tf.min_bytes_to_accept() <= rem_steps.saturating_sub(1)
                            && (tf.is_in_accept_state()
                                || tf.brace_depth < current_fsm.brace_depth
                                || (current_fsm.in_quotes && !tf.in_quotes)
                                || (tf.has_kv && piece.iter().any(|b| *b == b'}' || *b == b'"')))
                        {
                            closer_found = true;
                            break;
                        }
                    }
                    scan_id += 1;
                }
            }
            let mut tid: usize = 0;
            while tid < logits.len() {
                if tid == tok_eos {
                    if !current_fsm.is_in_accept_state() {
                        if let Some(lg) = logits.get_mut(tid) {
                            *lg = f32::NEG_INFINITY;
                        }
                    }
                } else if tid >= 256 && tid <= 271 {
                    if let Some(lg) = logits.get_mut(tid) {
                        *lg = f32::NEG_INFINITY;
                    }
                } else if let Some(piece) = bpe.id_to_bytes.get(tid) {
                    let mut test_fsm = current_fsm.clone();
                    let ok = test_fsm.feed_bytes(piece)
                        && (!near_end || test_fsm.min_bytes_to_accept() <= rem_steps.saturating_sub(1));
                    let keep_close = !closer_found
                        || test_fsm.is_in_accept_state()
                        || test_fsm.brace_depth < current_fsm.brace_depth
                        || (current_fsm.in_quotes && !test_fsm.in_quotes)
                        || (test_fsm.has_kv && piece.iter().any(|b| *b == b'}' || *b == b'"'));
                    if !ok || !keep_close {
                        if let Some(lg) = logits.get_mut(tid) {
                            *lg = f32::NEG_INFINITY;
                        }
                    }
                }
                tid += 1;
            }
        } else {
            let decoded_low_opt: Option<String> = if fw_low_opt.is_some() {
                Some(
                    crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_bpe16k_decode(
                        &new_tokens,
                    )
                    .to_ascii_lowercase(),
                )
            } else {
                None
            };
            let decoded_len = decoded_low_opt.as_ref().map(|s| s.len()).unwrap_or(0);
            let need_min_len = fw_low_opt.is_some() && decoded_len < 48;
            let cur_tail_bytes: Vec<u8> = if let Some(ref dec) = decoded_low_opt {
                let db = dec.as_bytes();
                let skip_n = db.len().saturating_sub(24);
                db.iter().skip(skip_n).copied().collect()
            } else {
                Vec::new()
            };

            let mut tid: usize = 0;
            while tid < logits.len() {
                if need_min_len && (tid == tok_eos || tid == 0 || (tid >= 256 && tid <= 271)) {
                    if let Some(lg) = logits.get_mut(tid) {
                        *lg = f32::NEG_INFINITY;
                    }
                } else if tid >= 256 && tid <= 271 && tid != tok_eos {
                    if let Some(lg) = logits.get_mut(tid) {
                        *lg = f32::NEG_INFINITY;
                    }
                } else {
                    let mask_bracket = wants_zero_bracket
                        && (*v_props.has_square_bracket.get(tid).unwrap_or(&false));
                    let mut mask_forb = *forbidden_tok_mask.get(tid).unwrap_or(&false);
                    if !mask_forb && !cur_tail_bytes.is_empty() {
                        if let (Some(ref fw_low), Some(p_low)) =
                            (&fw_low_opt, v_props.ascii_lower_pieces.get(tid))
                        {
                            let fw_b = fw_low.as_bytes();
                            if !fw_b.is_empty() && !p_low.is_empty() {
                                scratch_seam.clear();
                                scratch_seam.extend_from_slice(&cur_tail_bytes);
                                scratch_seam.extend_from_slice(p_low);
                                if scratch_seam.windows(fw_b.len()).any(|w| w == fw_b) {
                                    mask_forb = true;
                                }
                            }
                        }
                    }
                    if mask_bracket || mask_forb {
                        if let Some(lg) = logits.get_mut(tid) {
                            *lg = f32::NEG_INFINITY;
                        }
                    }
                }
                tid += 1;
            }
        }

        // RFC 3629 Valid-UTF-8 Byte-State Logit Mask
        let rem_after = max_steps.saturating_sub(step + 1);
        let mut u_tid: usize = 0;
        while u_tid < logits.len() {
            if let Some(lg) = logits.get_mut(u_tid) {
                if *lg > f32::NEG_INFINITY / 2.0 {
                    if u_tid == tok_eos || u_tid == 0 {
                        if !utf8_state.is_complete() {
                            *lg = f32::NEG_INFINITY;
                        }
                    } else if u_tid < 256 || u_tid > 271 {
                        if let Some(piece) = bpe.id_to_bytes.get(u_tid) {
                            let mut u_next = utf8_state;
                            if !u_next.feed_slice(piece)
                                || (u_next.expected_cont as usize) > rem_after
                            {
                                *lg = f32::NEG_INFINITY;
                            }
                        }
                    }
                }
            }
            u_tid += 1;
        }

        let chosen_tok: usize = if temp <= 0.01 {
            let mut best_i: Option<usize> = None;
            let mut best_v: f32 = f32::NEG_INFINITY;
            let mut ci: usize = 0;
            while ci < logits.len() {
                let val = *logits.get(ci).unwrap_or(&f32::NEG_INFINITY);
                if val > best_v && val > f32::NEG_INFINITY / 2.0 {
                    best_v = val;
                    best_i = Some(ci);
                }
                ci += 1;
            }
            match best_i {
                Some(bi) => bi,
                None => break,
            }
        } else {
            let mut top_candidates: Vec<(usize, f32)> = Vec::with_capacity(top_k);
            let mut ci: usize = 0;
            while ci < logits.len() {
                let raw_v = *logits.get(ci).unwrap_or(&f32::NEG_INFINITY);
                if raw_v > f32::NEG_INFINITY / 2.0 {
                    let val = raw_v / temp;
                    if top_candidates.len() < top_k {
                        top_candidates.push((ci, val));
                        top_candidates.sort_by(|a, b| {
                            b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                        });
                    } else if let Some(last) = top_candidates.last() {
                        if val > last.1 {
                            top_candidates.pop();
                            top_candidates.push((ci, val));
                            top_candidates.sort_by(|a, b| {
                                b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                            });
                        }
                    }
                }
                ci += 1;
            }
            if top_candidates.is_empty() {
                break;
            }
            let max_l = top_candidates.first().map(|p| p.1).unwrap_or(0.0);
            let mut sum_exp: f32 = 0.0;
            let mut exp_weights: Vec<f32> = Vec::with_capacity(top_candidates.len());
            for p in top_candidates.iter() {
                let ev = (p.1 - max_l).exp();
                exp_weights.push(ev);
                sum_exp += ev;
            }
            let r_draw = (crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_splitmix64(
                &mut rng_state,
            ) as f64)
                / (u64::MAX as f64);
            let target = (r_draw as f32) * sum_exp;
            let mut acc: f32 = 0.0;
            let mut picked: usize = top_candidates.first().map(|p| p.0).unwrap_or(0);
            let mut ki: usize = 0;
            while ki < top_candidates.len() {
                acc += *exp_weights.get(ki).unwrap_or(&0.0);
                if acc >= target {
                    picked = top_candidates.get(ki).map(|p| p.0).unwrap_or(0);
                    break;
                }
                ki += 1;
            }
            picked
        };

        let next_tok = chosen_tok as u16;
        if chosen_tok == tok_eos || next_tok == 0 {
            break;
        }

        if prev_tok == Some(next_tok) {
            consec_same += 1;
        } else {
            prev_tok = Some(next_tok);
            consec_same = 1;
        }

        if chosen_tok < 256 || chosen_tok > 271 {
            if let Some(piece) = bpe.id_to_bytes.get(chosen_tok) {
                let _ = utf8_state.feed_slice(piece);
            }
        }
        if let Some(ref mut f) = json_fsm {
            if let Some(piece) = bpe.id_to_bytes.get(chosen_tok) {
                f.feed_bytes(piece);
            }
        }

        new_tokens.push(next_tok);
        if let Some(ref f) = json_fsm {
            if f.is_in_accept_state() {
                break;
            }
        }

        step += 1;
        if step < max_steps {
            // Wave D: Intermediate decode steps compute ONLY Shell-2 MoE logits (~3x lm_head FLOP reduction!)
            cur_out = v74_1_step_single_token_kv_ex(
                &ckpt.spec,
                &ckpt.params,
                &mut kv,
                next_tok,
                ckpt.gamma_shell1,
                ckpt.alpha_moe,
                false,
                true,
            );
        }
    }

    let denom_s2 = new_tokens.len().max(1) as f64;
    let denom_s01 = cnt_e01.max(1) as f64;
    Some(V74_1Gen50mResult {
        new_tokens,
        mean_ent0: sum_e0 / denom_s01,
        mean_ent1: sum_e1 / denom_s01,
        mean_ent2: sum_e2 / denom_s2,
        mean_top1_prob: sum_p2 / denom_s2,
        top1_expert: last_e1,
        top2_expert: last_e2,
    })
}

/// Forward-only RTX 3050 Tensor Core 3-shell masked cross-entropy evaluator (`0` backward GEMMs).
pub fn v74_1_gpu_forward_3shell_ce_batch(
    spec: &V74_1ModelSpec,
    host_params_opt: Option<&Vec<f32>>,
    tok_ids: &Vec<u32>,
    targets: &Vec<u32>,
    mask: &Vec<f32>,
    batch_b: usize,
    seq_t: usize,
    gamma_shell1: f32,
    alpha_moe: f32,
) -> Result<(f64, f64, f64), String> {
    let m = batch_b * seq_t;
    let d = spec.d_model;
    let d0 = spec.d_shell0;
    let d1 = d - d0;
    let d_ff = spec.d_ff;
    let kv_dim = spec.kv_heads * spec.head_dim;
    let v = spec.vocab;
    let s_stride = m * d.max(d_ff).max(512);

    if let Some(hp) = host_params_opt {
        stage_b_cuda_upload_params(hp)?;
    }
    stage_b_cuda_stage_step_inputs(tok_ids, targets, mask, m)?;
    stage_b_cuda_embed_fwd_staged(spec.tok_emb_off, 0, m, d, v)?;
    stage_b_cuda_memcpy_dtod(200, 0, 0, 0, m * d)?;

    for lp in spec.layers.iter() {
        let base = lp.layer_idx * 12 * s_stride;
        let x_in_off = base;
        let norm1_off = base + s_stride;
        let s2_off = base + 2 * s_stride;
        let s3_off = base + 3 * s_stride;
        let s4_off = base + 4 * s_stride;
        let s5_off = base + 5 * s_stride;
        let x_mid_off = base + 6 * s_stride;
        let norm2_off = base + 7 * s_stride;
        let gate_off = base + 8 * s_stride;
        let up_off = base + 9 * s_stride;
        let swi_off = base + 10 * s_stride;
        let irms1_off = base + 11 * s_stride;
        let irms2_off = irms1_off + m;
        let lse_off = irms1_off + 2 * m;
        let next_x_off = (lp.layer_idx + 1) * 12 * s_stride;

        stage_b_cuda_rmsnorm_fwd(200, x_in_off, lp.rms1_off, 200, norm1_off, 200, irms1_off, m, d, d, 0, 1.0)?;
        if lp.is_mamba {
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_q_or_in, None, 200, s2_off, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_k_or_dt, None, 1, 0, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_mamba3_fwd(200, s2_off, 1, 0, lp.b_decay_off, 200, s3_off, 200, s4_off, batch_b, seq_t, d)?;
            stage_b_cuda_memcpy_dtod(200, x_mid_off, 200, x_in_off, m * d)?;
            stage_b_cuda_gemm_nt(200, s4_off, lp.w_o_or_out, None, 200, x_mid_off, m, d, d, d, d, d, 1.0, 1.0)?;
        } else {
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_q_or_in, None, 200, s2_off, m, d, d, d, d, d, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_k_or_dt, None, 200, s3_off, m, kv_dim, d, d, d, kv_dim, 1.0, 0.0)?;
            stage_b_cuda_gemm_nt(200, norm1_off, lp.w_v_off, None, 200, s4_off, m, kv_dim, d, d, d, kv_dim, 1.0, 0.0)?;
            stage_b_cuda_rope_inplace(200, s2_off, m, seq_t, spec.q_heads, spec.head_dim, 1.0)?;
            stage_b_cuda_rope_inplace(200, s3_off, m, seq_t, spec.kv_heads, spec.head_dim, 1.0)?;
            stage_b_cuda_causal_gqa_fwd(
                200, s2_off, 200, s3_off, 200, s4_off, 200, s5_off, 200, lse_off,
                batch_b, seq_t, spec.q_heads, spec.kv_heads, spec.head_dim,
            )?;
            stage_b_cuda_memcpy_dtod(200, x_mid_off, 200, x_in_off, m * d)?;
            stage_b_cuda_gemm_nt(200, s5_off, lp.w_o_or_out, None, 200, x_mid_off, m, d, d, d, d, d, 1.0, 1.0)?;
        }
        stage_b_cuda_rmsnorm_fwd(200, x_mid_off, lp.rms2_off, 200, norm2_off, 200, irms2_off, m, d, d, 0, 1.0)?;
        stage_b_cuda_gemm_nt(200, norm2_off, lp.w_gate_off, None, 200, gate_off, m, d_ff, d, d, d, d_ff, 1.0, 0.0)?;
        stage_b_cuda_gemm_nt(200, norm2_off, lp.w_up_off, None, 200, up_off, m, d_ff, d, d, d, d_ff, 1.0, 0.0)?;
        stage_b_cuda_swiglu_fwd_ex(200, gate_off, 200, up_off, 200, swi_off, m * d_ff)?;
        stage_b_cuda_memcpy_dtod(200, next_x_off, 200, x_mid_off, m * d)?;
        stage_b_cuda_gemm_nt(200, swi_off, lp.w_down_off, None, 200, next_x_off, m, d, d_ff, d_ff, d_ff, d, 1.0, 1.0)?;
    }

    let tail_base = spec.num_layers * 12 * s_stride;
    let tail_x_off = tail_base;
    let tail_hs0_off = tail_base + s_stride;
    let tail_hs1_off = tail_base + 2 * s_stride;
    let tail_irms0_off = tail_base + 3 * s_stride;
    let tail_irms1_off = tail_irms0_off + m;
    let tail_hs2_off = tail_base + 4 * s_stride;
    let tail_y1_off = tail_base + 5 * s_stride;
    let tail_y2_off = tail_base + 6 * s_stride;
    let tail_moe_meta_off = tail_base + 7 * s_stride;

    stage_b_cuda_rmsnorm_fwd(200, tail_x_off, spec.rms_final_s0_off, 200, tail_hs0_off, 200, tail_irms0_off, m, d0, d, 0, 1.0)?;
    stage_b_cuda_rmsnorm_fwd(200, tail_x_off, spec.rms_final_s1_off, 1, 0, 200, tail_irms1_off, m, d1, d, d0, gamma_shell1)?;
    stage_b_cuda_concat_s0_d1(200, tail_hs0_off, 1, 0, 200, tail_hs1_off, m, d0, d)?;
    let experts_base_off = spec.experts.first().map(|e| e.w_gate_off).unwrap_or(spec.lm_head_off);
    stage_b_cuda_moe_top2_fwd_async(
        200, tail_hs1_off, spec.w_router_off, spec.b_router_off, experts_base_off,
        200, tail_hs2_off, 200, tail_y1_off, 200, tail_y2_off, 200, tail_moe_meta_off,
        m, d, spec.moe_experts, spec.moe_exp_dim, alpha_moe,
    )?;

    let mut active_denom: f64 = 0.0;
    for mv in mask.iter() {
        if *mv != 0.0 {
            active_denom += (*mv as f64).abs();
        }
    }
    let denom = active_denom.max(1.0);

    stage_b_cuda_gemm_nt(200, tail_hs0_off, spec.lm_head_off, Some(spec.lm_bias_off), 100, 0, m, v, d0, d0, d, v, 1.0, 0.0)?;
    stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, 0.0, 0.0, 0)?;

    stage_b_cuda_gemm_nt(200, tail_hs1_off, spec.lm_head_off, Some(spec.lm_bias_off), 100, 0, m, v, d, d, d, v, 1.0, 0.0)?;
    stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, 0.0, 0.0, 1)?;

    stage_b_cuda_gemm_nt(200, tail_hs2_off, spec.lm_head_off, Some(spec.lm_bias_off), 100, 0, m, v, d, d, d, v, 1.0, 0.0)?;
    stage_b_cuda_masked_ce_fwd_bwd_staged_slot(100, 101, m, v, 0.0, 0.0, 2)?;

    let (sum0, sum1, sum2, _) = stage_b_cuda_collect_step_metrics(spec.moe_experts)?;
    Ok((sum0 / denom, sum1 / denom, sum2 / denom))
}

pub fn v74_1_run_stage_b_cli_orchestrator(args: &Vec<String>) -> Result<(), String> {
    crate::v74_2_stage_b_harvester_sft_rlvr_and_eval::v74_2_run_stage_b_cli(args)
}

pub fn v74_1_forward_sequence_with_50m_if_loaded(
    tokens: &Vec<u16>,
    compute_all_3_shells: bool,
) -> Option<V74_1StepOut> {
    if !v74_1_try_ensure_50m_loaded() {
        return None;
    }
    let guard = STAGE_B_50M_MODEL_CACHE.read().ok()?;
    let ckpt = guard.as_ref()?;
    let mut kv = V74_1KvInferenceState::new(&ckpt.spec);
    if tokens.is_empty() {
        return Some(v74_1_step_single_token_kv(
            &ckpt.spec,
            &ckpt.params,
            &mut kv,
            0,
            ckpt.gamma_shell1,
            ckpt.alpha_moe,
            compute_all_3_shells,
        ));
    }
    let mut idx: usize = 0;
    let last_i = tokens.len() - 1;
    let mut last_out: Option<V74_1StepOut> = None;
    while idx < tokens.len() {
        let tok = *tokens.get(idx).unwrap_or(&0);
        let is_last = idx == last_i;
        let out = v74_1_step_single_token_kv(
            &ckpt.spec,
            &ckpt.params,
            &mut kv,
            tok,
            ckpt.gamma_shell1,
            ckpt.alpha_moe,
            is_last && compute_all_3_shells,
        );
        if is_last {
            last_out = Some(out);
        }
        idx += 1;
    }
    last_out
}

// =============================================================================
// DUAL-AVF 17-vCPU /dev/shm PARALLEL RUSTC VERIFIER FARM (:22222 + :22223)
// =============================================================================
pub fn v74_1_verify_rust_batch_on_dual_avf_shm(
    port: u16,
    candidates_with_tests: &Vec<String>,
) -> Vec<(bool, u64, String)> {
    let ssh_exe = "C:\\Windows\\System32\\OpenSSH\\ssh.exe";
    let ssh_key = "C:\\Users\\Nbell\\AppData\\Local\\OmegaAvfSsh\\id_ed25519_omega";
    let n = candidates_with_tests.len();
    if n == 0 {
        return Vec::new();
    }

    // Build a single bash script that writes all candidates into /dev/shm/omega_rlvr_$$/c_<i>.rs,
    // compiles and executes them in parallel across all VM cores (`-C prefer-dynamic` for fast linking),
    // and prints deterministic `CAND_RESULT|<i>|<0_or_1>` lines!
    let mut script = String::with_capacity(n * 1024 + 1024);
    script.push_str("set +e\n");
    script.push_str("WDIR=\"/dev/shm/omega_rlvr_$$\"\n");
    script.push_str("mkdir -p \"$WDIR\"\n");

    let mut idx: usize = 0;
    while idx < n {
        if let Some(src) = candidates_with_tests.get(idx) {
            script.push_str(&format!("cat << 'OMEGA_EOF_{}' > \"$WDIR/cand_{}.rs\"\n", idx, idx));
            script.push_str(src);
            if !src.ends_with('\n') {
                script.push('\n');
            }
            script.push_str(&format!("OMEGA_EOF_{}\n", idx));
        }
        idx += 1;
    }

    script.push_str("run_one() {\n");
    script.push_str("  local id=\"$1\"\n");
    script.push_str("  if rustc --edition=2021 --test -C opt-level=0 -C prefer-dynamic \"$WDIR/cand_${id}.rs\" -o \"$WDIR/bin_${id}\" >\"$WDIR/err_${id}.txt\" 2>&1; then\n");
    script.push_str("    if timeout 2s \"$WDIR/bin_${id}\" --quiet >/dev/null 2>&1; then\n");
    script.push_str("      echo \"CAND_RESULT|${id}|2|PASS\"\n");
    script.push_str("    else\n");
    script.push_str("      echo \"CAND_RESULT|${id}|1|COMPILE_OK_TEST_FAIL\"\n");
    script.push_str("    fi\n");
    script.push_str("  else\n");
    script.push_str("    echo \"CAND_RESULT|${id}|0|COMPILE_ERR\"\n");
    script.push_str("  fi\n");
    script.push_str("}\n");
    script.push_str("export -f run_one\n");
    script.push_str("export WDIR\n");
    script.push_str(&format!("seq 0 {} | xargs -P $(nproc) -I{{}} bash -c 'run_one {{}}'\n", n - 1));
    script.push_str("rm -rf \"$WDIR\"\n");

    let t0 = Instant::now();
    let mut child_res = Command::new(ssh_exe)
        .arg("-i")
        .arg(ssh_key)
        .arg("-p")
        .arg(format!("{}", port))
        .arg("-o")
        .arg("BatchMode=yes")
        .arg("-o")
        .arg("StrictHostKeyChecking=accept-new")
        .arg("-o")
        .arg("ConnectTimeout=5")
        .arg("droid@127.0.0.1")
        .arg("tr -d '\\r' | bash -s")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    let mut results: Vec<(bool, u64, String)> = Vec::with_capacity(n);
    let mut k_init: usize = 0;
    while k_init < n {
        results.push((false, 0u64, String::from("UNMEASURED/OFFLINE")));
        k_init += 1;
    }

    if let Ok(ref mut child) = child_res {
        if let Some(mut sin) = child.stdin.take() {
            let _ = sin.write_all(script.as_bytes());
        }
    }
    if let Ok(child) = child_res {
        if let Ok(out) = child.wait_with_output() {
            let wall_us_each = (t0.elapsed().as_micros() as u64) / (n.max(1) as u64);
            let stdout_s = String::from_utf8_lossy(&out.stdout);
            for line in stdout_s.lines() {
                if line.starts_with("CAND_RESULT|") {
                    let mut parts = line.split('|');
                    let _ = parts.next();
                    let id_opt = parts.next().and_then(|s| s.parse::<usize>().ok());
                    let code_opt = parts.next().and_then(|s| s.parse::<usize>().ok());
                    let msg = parts.next().unwrap_or("DONE");
                    if let (Some(cid), Some(st_code)) = (id_opt, code_opt) {
                        if let Some(slot) = results.get_mut(cid) {
                            *slot = (st_code == 2, wall_us_each, format!("AVF_PORT_{}_{}", port, msg));
                        }
                    }
                }
            }
        }
    }
    results
}

pub fn v74_1_append_longitudinal_progression_row(json_line: &str) {
    let clean = format!("{}\n", json_line.trim());
    if let Some(p) = Path::new(C_STAGE_B_PROGRESSION_JSONL).parent() {
        let _ = fs::create_dir_all(p);
    }
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(C_STAGE_B_PROGRESSION_JSONL)
    {
        let _ = f.write_all(clean.as_bytes());
    }
    if Path::new("E:\\").exists() {
        if let Some(ep) = Path::new(E_STAGE_B_PROGRESSION_JSONL).parent() {
            let _ = fs::create_dir_all(ep);
        }
        if let Ok(mut ef) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(E_STAGE_B_PROGRESSION_JSONL)
        {
            let _ = ef.write_all(clean.as_bytes());
        }
    }
}
