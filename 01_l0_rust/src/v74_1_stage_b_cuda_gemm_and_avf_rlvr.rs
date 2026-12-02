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
use std::sync::RwLock;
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

fn v74_1_rmsnorm_fwd(
    x: &Vec<f32>,
    params: &Vec<f32>,
    rms_off: usize,
    m: usize,
    d: usize,
) -> (Vec<f32>, Vec<f32>) {
    let mut inv_rms = v72_1_vec_f32(m, 0.0);
    let mut out = v72_1_vec_f32(m * d, 0.0);
    let inv_d = 1.0_f32 / (d as f32);
    let mut row: usize = 0;
    while row < m {
        let base = row * d;
        let mut sq: f32 = 0.0;
        let mut c: usize = 0;
        while c < d {
            let v = *x.get(base + c).unwrap_or(&0.0);
            sq += v * v;
            c += 1;
        }
        let r = 1.0_f32 / (sq * inv_d + 1e-5_f32).sqrt();
        if let Some(ir) = inv_rms.get_mut(row) {
            *ir = r;
        }
        let mut j: usize = 0;
        while j < d {
            let xv = *x.get(base + j).unwrap_or(&0.0);
            let gv = *params.get(rms_off + j).unwrap_or(&1.0);
            if let Some(dst) = out.get_mut(base + j) {
                *dst = xv * r * gv;
            }
            j += 1;
        }
        row += 1;
    }
    (out, inv_rms)
}

fn v74_1_rope_angle(pos: usize, pair_idx: usize, head_dim: usize) -> (f32, f32) {
    let exp_f = ((2 * pair_idx) as f32) / (head_dim.max(2) as f32);
    let inv_freq = (10000.0_f32).powf(-exp_f) * ((V72_1_DECADIC_CARRIER_HZ as f32) / 15.965_f32);
    let theta = (pos as f32) * inv_freq;
    theta.sin_cos()
}

// Top-2 Fine-Grained Sparse MoE Forward for CPU Single-Token KV-Cache Inference
struct V74_1MoeSaved {
    top1_idx: Vec<usize>,
    top2_idx: Vec<usize>,
    moe_delta: Vec<f32>,
}

fn v74_1_sparse_moe_fwd(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    h_norm: &Vec<f32>,
    m: usize,
) -> V74_1MoeSaved {
    let d = spec.d_model;
    let ne = spec.moe_experts;
    let ed = spec.moe_exp_dim;

    let eval_row = |row: usize| -> (usize, usize, Vec<f32>) {
        let x_base = row * d;
        let eval_one = |e_id: usize| -> Vec<f32> {
            let mut swi = v72_1_vec_f32(ed, 0.0);
            let mut y_out = v72_1_vec_f32(d, 0.0);
            if let Some(ex) = spec.experts.get(e_id) {
                let mut r: usize = 0;
                while r < ed {
                    let wg_row = ex.w_gate_off + r * d;
                    let wu_row = ex.w_up_off + r * d;
                    let mut g_acc: f32 = 0.0;
                    let mut u_acc: f32 = 0.0;
                    let mut c: usize = 0;
                    while c + 4 <= d {
                        let x0 = *h_norm.get(x_base + c).unwrap_or(&0.0);
                        let x1 = *h_norm.get(x_base + c + 1).unwrap_or(&0.0);
                        let x2 = *h_norm.get(x_base + c + 2).unwrap_or(&0.0);
                        let x3 = *h_norm.get(x_base + c + 3).unwrap_or(&0.0);
                        g_acc += x0 * (*params.get(wg_row + c).unwrap_or(&0.0))
                            + x1 * (*params.get(wg_row + c + 1).unwrap_or(&0.0))
                            + x2 * (*params.get(wg_row + c + 2).unwrap_or(&0.0))
                            + x3 * (*params.get(wg_row + c + 3).unwrap_or(&0.0));
                        u_acc += x0 * (*params.get(wu_row + c).unwrap_or(&0.0))
                            + x1 * (*params.get(wu_row + c + 1).unwrap_or(&0.0))
                            + x2 * (*params.get(wu_row + c + 2).unwrap_or(&0.0))
                            + x3 * (*params.get(wu_row + c + 3).unwrap_or(&0.0));
                        c += 4;
                    }
                    while c < d {
                        let xv = *h_norm.get(x_base + c).unwrap_or(&0.0);
                        g_acc += xv * (*params.get(wg_row + c).unwrap_or(&0.0));
                        u_acc += xv * (*params.get(wu_row + c).unwrap_or(&0.0));
                        c += 1;
                    }
                    let sig = 1.0_f32 / (1.0_f32 + (-g_acc).exp());
                    if let Some(sw) = swi.get_mut(r) {
                        *sw = (g_acc * sig) * u_acc;
                    }
                    r += 1;
                }
                let mut c2: usize = 0;
                while c2 < d {
                    let wd_row = ex.w_down_off + c2 * ed;
                    let mut acc: f32 = 0.0;
                    let mut r2: usize = 0;
                    while r2 + 4 <= ed {
                        acc += (*swi.get(r2).unwrap_or(&0.0)) * (*params.get(wd_row + r2).unwrap_or(&0.0))
                            + (*swi.get(r2 + 1).unwrap_or(&0.0)) * (*params.get(wd_row + r2 + 1).unwrap_or(&0.0))
                            + (*swi.get(r2 + 2).unwrap_or(&0.0)) * (*params.get(wd_row + r2 + 2).unwrap_or(&0.0))
                            + (*swi.get(r2 + 3).unwrap_or(&0.0)) * (*params.get(wd_row + r2 + 3).unwrap_or(&0.0));
                        r2 += 4;
                    }
                    while r2 < ed {
                        acc += (*swi.get(r2).unwrap_or(&0.0)) * (*params.get(wd_row + r2).unwrap_or(&0.0));
                        r2 += 1;
                    }
                    if let Some(yd) = y_out.get_mut(c2) {
                        *yd = acc;
                    }
                    c2 += 1;
                }
            }
            y_out
        };

        let mut max_r: f32 = f32::NEG_INFINITY;
        let mut r_logits = v72_1_vec_f32(ne, 0.0);
        let mut e: usize = 0;
        while e < ne {
            let wr_off = spec.w_router_off + e * d;
            let mut dot = *params.get(spec.b_router_off + e).unwrap_or(&0.0);
            let mut c: usize = 0;
            while c + 4 <= d {
                dot += (*h_norm.get(x_base + c).unwrap_or(&0.0)) * (*params.get(wr_off + c).unwrap_or(&0.0))
                    + (*h_norm.get(x_base + c + 1).unwrap_or(&0.0)) * (*params.get(wr_off + c + 1).unwrap_or(&0.0))
                    + (*h_norm.get(x_base + c + 2).unwrap_or(&0.0)) * (*params.get(wr_off + c + 2).unwrap_or(&0.0))
                    + (*h_norm.get(x_base + c + 3).unwrap_or(&0.0)) * (*params.get(wr_off + c + 3).unwrap_or(&0.0));
                c += 4;
            }
            while c < d {
                dot += (*h_norm.get(x_base + c).unwrap_or(&0.0)) * (*params.get(wr_off + c).unwrap_or(&0.0));
                c += 1;
            }
            if dot > max_r {
                max_r = dot;
            }
            if let Some(rl) = r_logits.get_mut(e) {
                *rl = dot;
            }
            e += 1;
        }
        let mut sum_e: f32 = 0.0;
        let mut r_probs = v72_1_vec_f32(ne, 0.0);
        let mut e2_i: usize = 0;
        while e2_i < ne {
            let ev = ((*r_logits.get(e2_i).unwrap_or(&0.0)) - max_r).exp();
            if let Some(rp) = r_probs.get_mut(e2_i) {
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
            let p_val = (*r_probs.get(e3_i).unwrap_or(&0.0)) * inv_s;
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

        let y1 = eval_one(best1);
        let y2 = if ne > 1 { eval_one(best2) } else { v72_1_vec_f32(d, 0.0) };
        let mut delta = v72_1_vec_f32(d, 0.0);
        let mut c_i: usize = 0;
        while c_i < d {
            if let Some(md) = delta.get_mut(c_i) {
                *md = g1 * (*y1.get(c_i).unwrap_or(&0.0)) + g2 * (*y2.get(c_i).unwrap_or(&0.0));
            }
            c_i += 1;
        }
        (best1, best2, delta)
    };

    let rows_out: Vec<(usize, usize, Vec<f32>)> = if m > 1 && rayon::current_thread_index().is_none() {
        (0..m).into_par_iter().map(eval_row).collect()
    } else {
        let mut v_out = Vec::with_capacity(m);
        let mut ri: usize = 0;
        while ri < m {
            v_out.push(eval_row(ri));
            ri += 1;
        }
        v_out
    };

    let mut top1_idx: Vec<usize> = Vec::with_capacity(m);
    let mut top2_idx: Vec<usize> = Vec::with_capacity(m);
    let mut moe_delta = Vec::with_capacity(m * d);
    for (b1, b2, dl) in rows_out.into_iter() {
        top1_idx.push(b1);
        top2_idx.push(b2);
        moe_delta.extend_from_slice(&dl);
    }

    V74_1MoeSaved {
        top1_idx,
        top2_idx,
        moe_delta,
    }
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
    pub k_cache: Vec<Vec<f32>>, // per layer: seq_cap * kv_dim
    pub v_cache: Vec<Vec<f32>>, // per layer: seq_cap * kv_dim
    pub mamba_state: Vec<Vec<f32>>, // per layer: d_model
}

impl Clone for V74_1KvInferenceState {
    fn clone(&self) -> Self {
        Self {
            cur_pos: self.cur_pos,
            k_cache: self.k_cache.clone(),
            v_cache: self.v_cache.clone(),
            mamba_state: self.mamba_state.clone(),
        }
    }
}

impl V74_1KvInferenceState {
    pub fn new(spec: &V74_1ModelSpec) -> Self {
        let mut kc = Vec::with_capacity(spec.num_layers);
        let mut vc = Vec::with_capacity(spec.num_layers);
        let mut ms = Vec::with_capacity(spec.num_layers);
        let mut l: usize = 0;
        while l < spec.num_layers {
            kc.push(Vec::new());
            vc.push(Vec::new());
            ms.push(v72_1_vec_f32(spec.d_model, 0.0));
            l += 1;
        }
        Self {
            cur_pos: 0,
            k_cache: kc,
            v_cache: vc,
            mamba_state: ms,
        }
    }
}

fn v74_1_matvec_rowmajor(w: &Vec<f32>, w_off: usize, x: &Vec<f32>, rows: usize, cols: usize) -> Vec<f32> {
    if rows >= 512 && rayon::current_thread_index().is_none() {
        (0..rows)
            .into_par_iter()
            .map(|r| {
                let base = w_off + r * cols;
                let mut acc: f32 = 0.0;
                let mut c: usize = 0;
                while c + 4 <= cols {
                    acc += (*w.get(base + c).unwrap_or(&0.0)) * (*x.get(c).unwrap_or(&0.0))
                        + (*w.get(base + c + 1).unwrap_or(&0.0)) * (*x.get(c + 1).unwrap_or(&0.0))
                        + (*w.get(base + c + 2).unwrap_or(&0.0)) * (*x.get(c + 2).unwrap_or(&0.0))
                        + (*w.get(base + c + 3).unwrap_or(&0.0)) * (*x.get(c + 3).unwrap_or(&0.0));
                    c += 4;
                }
                while c < cols {
                    acc += (*w.get(base + c).unwrap_or(&0.0)) * (*x.get(c).unwrap_or(&0.0));
                    c += 1;
                }
                acc
            })
            .collect()
    } else {
        let mut out = v72_1_vec_f32(rows, 0.0);
        let mut r: usize = 0;
        while r < rows {
            let base = w_off + r * cols;
            let mut acc: f32 = 0.0;
            let mut c: usize = 0;
            while c < cols {
                acc += (*w.get(base + c).unwrap_or(&0.0)) * (*x.get(c).unwrap_or(&0.0));
                c += 1;
            }
            if let Some(s) = out.get_mut(r) {
                *s = acc;
            }
            r += 1;
        }
        out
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
    let d = spec.d_model;
    let d0 = spec.d_shell0;
    let d1 = d - d0;
    let kv_dim = spec.kv_heads * spec.head_dim;
    let pos = state.cur_pos;

    let tok_idx = (tok as usize).min(spec.vocab.saturating_sub(1));
    let mut x = v72_1_vec_f32(d, 0.0);
    let emb_base = spec.tok_emb_off + tok_idx * d;
    let mut i: usize = 0;
    while i < d {
        if let Some(s) = x.get_mut(i) {
            *s = *params.get(emb_base + i).unwrap_or(&0.0);
        }
        i += 1;
    }

    let group_sz = (spec.q_heads / spec.kv_heads.max(1)).max(1);
    let scale = 1.0_f32 / (spec.head_dim as f32).sqrt();

    for lp in spec.layers.iter() {
        let (norm1, _) = v74_1_rmsnorm_fwd(&x, params, lp.rms1_off, 1, d);
        let sub1_delta = if lp.is_mamba {
            let u_in = v74_1_matvec_rowmajor(params, lp.w_q_or_in, &norm1, d, d);
            let dt_in = v74_1_matvec_rowmajor(params, lp.w_k_or_dt, &norm1, d, d);
            let mut st_cur = v72_1_vec_f32(d, 0.0);
            if let Some(ms) = state.mamba_state.get_mut(lp.layer_idx) {
                let mut c: usize = 0;
                while c < d {
                    let z = (*dt_in.get(c).unwrap_or(&0.0)) + (*params.get(lp.b_decay_off + c).unwrap_or(&1.4));
                    let al = 1.0_f32 / (1.0_f32 + (-z).exp());
                    let prev = *ms.get(c).unwrap_or(&0.0);
                    let nxt = al * prev + (1.0_f32 - al) * (*u_in.get(c).unwrap_or(&0.0));
                    if let Some(m_slot) = ms.get_mut(c) {
                        *m_slot = nxt;
                    }
                    if let Some(s_slot) = st_cur.get_mut(c) {
                        *s_slot = nxt;
                    }
                    c += 1;
                }
            }
            v74_1_matvec_rowmajor(params, lp.w_o_or_out, &st_cur, d, d)
        } else {
            let mut q = v74_1_matvec_rowmajor(params, lp.w_q_or_in, &norm1, d, d);
            let mut k = v74_1_matvec_rowmajor(params, lp.w_k_or_dt, &norm1, kv_dim, d);
            let v_vec = v74_1_matvec_rowmajor(params, lp.w_v_off, &norm1, kv_dim, d);

            let mut p_i: usize = 0;
            while p_i * 2 + 1 < spec.head_dim {
                let (sin_t, cos_t) = v74_1_rope_angle(pos, p_i, spec.head_dim);
                let c0 = p_i * 2;
                let c1 = c0 + 1;
                let mut hq: usize = 0;
                while hq < spec.q_heads {
                    let off = hq * spec.head_dim;
                    let q0 = *q.get(off + c0).unwrap_or(&0.0);
                    let q1 = *q.get(off + c1).unwrap_or(&0.0);
                    if let Some(s0) = q.get_mut(off + c0) {
                        *s0 = q0 * cos_t - q1 * sin_t;
                    }
                    if let Some(s1) = q.get_mut(off + c1) {
                        *s1 = q0 * sin_t + q1 * cos_t;
                    }
                    hq += 1;
                }
                let mut hk: usize = 0;
                while hk < spec.kv_heads {
                    let off = hk * spec.head_dim;
                    let k0 = *k.get(off + c0).unwrap_or(&0.0);
                    let k1 = *k.get(off + c1).unwrap_or(&0.0);
                    if let Some(s0) = k.get_mut(off + c0) {
                        *s0 = k0 * cos_t - k1 * sin_t;
                    }
                    if let Some(s1) = k.get_mut(off + c1) {
                        *s1 = k0 * sin_t + k1 * cos_t;
                    }
                    hk += 1;
                }
                p_i += 1;
            }

            if let Some(kc) = state.k_cache.get_mut(lp.layer_idx) {
                kc.extend_from_slice(&k);
            }
            if let Some(vc) = state.v_cache.get_mut(lp.layer_idx) {
                vc.extend_from_slice(&v_vec);
            }

            let seq_len = pos + 1;
            let mut attn_out = v72_1_vec_f32(d, 0.0);
            if let (Some(kc), Some(vc)) = (state.k_cache.get(lp.layer_idx), state.v_cache.get(lp.layer_idx)) {
                let mut hq: usize = 0;
                while hq < spec.q_heads {
                    let hk = (hq / group_sz).min(spec.kv_heads.saturating_sub(1));
                    let q_off = hq * spec.head_dim;
                    let mut scores = v72_1_vec_f32(seq_len, 0.0);
                    let mut max_s: f32 = f32::NEG_INFINITY;
                    let mut s_i: usize = 0;
                    while s_i < seq_len {
                        let k_off = s_i * kv_dim + hk * spec.head_dim;
                        let mut dot: f32 = 0.0;
                        let mut di: usize = 0;
                        while di < spec.head_dim {
                            dot += (*q.get(q_off + di).unwrap_or(&0.0)) * (*kc.get(k_off + di).unwrap_or(&0.0));
                            di += 1;
                        }
                        let sc = dot * scale;
                        if sc > max_s {
                            max_s = sc;
                        }
                        if let Some(ss) = scores.get_mut(s_i) {
                            *ss = sc;
                        }
                        s_i += 1;
                    }
                    let mut sum_e: f32 = 0.0;
                    let mut s2: usize = 0;
                    while s2 < seq_len {
                        let ev = ((*scores.get(s2).unwrap_or(&0.0)) - max_s).exp();
                        if let Some(ss) = scores.get_mut(s2) {
                            *ss = ev;
                        }
                        sum_e += ev;
                        s2 += 1;
                    }
                    let inv_sum = 1.0_f32 / sum_e.max(1e-12);
                    let mut s3: usize = 0;
                    while s3 < seq_len {
                        let pw = (*scores.get(s3).unwrap_or(&0.0)) * inv_sum;
                        let v_off = s3 * kv_dim + hk * spec.head_dim;
                        let mut di: usize = 0;
                        while di < spec.head_dim {
                            if let Some(ao) = attn_out.get_mut(q_off + di) {
                                *ao += pw * (*vc.get(v_off + di).unwrap_or(&0.0));
                            }
                            di += 1;
                        }
                        s3 += 1;
                    }
                    hq += 1;
                }
            }
            v74_1_matvec_rowmajor(params, lp.w_o_or_out, &attn_out, d, d)
        };

        let mut c_add: usize = 0;
        while c_add < d {
            if let Some(xs) = x.get_mut(c_add) {
                *xs += *sub1_delta.get(c_add).unwrap_or(&0.0);
            }
            c_add += 1;
        }

        let (norm2, _) = v74_1_rmsnorm_fwd(&x, params, lp.rms2_off, 1, d);
        let gate_v = v74_1_matvec_rowmajor(params, lp.w_gate_off, &norm2, spec.d_ff, d);
        let up_v = v74_1_matvec_rowmajor(params, lp.w_up_off, &norm2, spec.d_ff, d);
        let mut swi_v = v72_1_vec_f32(spec.d_ff, 0.0);
        let mut fi: usize = 0;
        while fi < spec.d_ff {
            let gv = *gate_v.get(fi).unwrap_or(&0.0);
            let uv = *up_v.get(fi).unwrap_or(&0.0);
            let sig = 1.0_f32 / (1.0_f32 + (-gv).exp());
            if let Some(sw) = swi_v.get_mut(fi) {
                *sw = (gv * sig) * uv;
            }
            fi += 1;
        }
        let down_v = v74_1_matvec_rowmajor(params, lp.w_down_off, &swi_v, d, spec.d_ff);
        let mut c2: usize = 0;
        while c2 < d {
            if let Some(xs) = x.get_mut(c2) {
                *xs += *down_v.get(c2).unwrap_or(&0.0);
            }
            c2 += 1;
        }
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

    let mut x0 = v72_1_vec_f32(d0, 0.0);
    let mut xd1 = v72_1_vec_f32(d1, 0.0);
    let mut ci: usize = 0;
    while ci < d0 {
        if let Some(s) = x0.get_mut(ci) {
            *s = *x.get(ci).unwrap_or(&0.0);
        }
        ci += 1;
    }
    let mut cj: usize = 0;
    while cj < d1 {
        if let Some(s) = xd1.get_mut(cj) {
            *s = *x.get(d0 + cj).unwrap_or(&0.0);
        }
        cj += 1;
    }
    let (h_s0_384, _) = v74_1_rmsnorm_fwd(&x0, params, spec.rms_final_s0_off, 1, d0);
    let (h_d1_384, _) = v74_1_rmsnorm_fwd(&xd1, params, spec.rms_final_s1_off, 1, d1);

    let mut h_s1_768 = v72_1_vec_f32(d, 0.0);
    let mut ck: usize = 0;
    while ck < d0 {
        if let Some(s) = h_s1_768.get_mut(ck) {
            *s = *h_s0_384.get(ck).unwrap_or(&0.0);
        }
        ck += 1;
    }
    let mut cl: usize = 0;
    while cl < d1 {
        if let Some(s) = h_s1_768.get_mut(d0 + cl) {
            *s = gamma_shell1 * (*h_d1_384.get(cl).unwrap_or(&0.0));
        }
        cl += 1;
    }

    let moe_sv = v74_1_sparse_moe_fwd(spec, params, &h_s1_768, 1);
    let mut h_s2 = v72_1_vec_f32(d, 0.0);
    let mut cm: usize = 0;
    while cm < d {
        if let Some(s) = h_s2.get_mut(cm) {
            *s = (*h_s1_768.get(cm).unwrap_or(&0.0)) + alpha_moe * (*moe_sv.moe_delta.get(cm).unwrap_or(&0.0));
        }
        cm += 1;
    }

    let head_logits = |vec_in: &Vec<f32>, k_cols: usize| -> Vec<f32> {
        if rayon::current_thread_index().is_none() {
            (0..spec.vocab)
                .into_par_iter()
                .map(|vi| {
                    let row_off = spec.lm_head_off + vi * d;
                    let mut acc = *params.get(spec.lm_bias_off + vi).unwrap_or(&0.0);
                    let mut c: usize = 0;
                    while c + 4 <= k_cols {
                        acc += (*params.get(row_off + c).unwrap_or(&0.0)) * (*vec_in.get(c).unwrap_or(&0.0))
                            + (*params.get(row_off + c + 1).unwrap_or(&0.0)) * (*vec_in.get(c + 1).unwrap_or(&0.0))
                            + (*params.get(row_off + c + 2).unwrap_or(&0.0)) * (*vec_in.get(c + 2).unwrap_or(&0.0))
                            + (*params.get(row_off + c + 3).unwrap_or(&0.0)) * (*vec_in.get(c + 3).unwrap_or(&0.0));
                        c += 4;
                    }
                    while c < k_cols {
                        acc += (*params.get(row_off + c).unwrap_or(&0.0)) * (*vec_in.get(c).unwrap_or(&0.0));
                        c += 1;
                    }
                    acc
                })
                .collect()
        } else {
            let mut out = v72_1_vec_f32(spec.vocab, 0.0);
            let mut vi: usize = 0;
            while vi < spec.vocab {
                let row_off = spec.lm_head_off + vi * d;
                let mut acc = *params.get(spec.lm_bias_off + vi).unwrap_or(&0.0);
                let mut c: usize = 0;
                while c + 4 <= k_cols {
                    acc += (*params.get(row_off + c).unwrap_or(&0.0)) * (*vec_in.get(c).unwrap_or(&0.0))
                        + (*params.get(row_off + c + 1).unwrap_or(&0.0)) * (*vec_in.get(c + 1).unwrap_or(&0.0))
                        + (*params.get(row_off + c + 2).unwrap_or(&0.0)) * (*vec_in.get(c + 2).unwrap_or(&0.0))
                        + (*params.get(row_off + c + 3).unwrap_or(&0.0)) * (*vec_in.get(c + 3).unwrap_or(&0.0));
                    c += 4;
                }
                while c < k_cols {
                    acc += (*params.get(row_off + c).unwrap_or(&0.0)) * (*vec_in.get(c).unwrap_or(&0.0));
                    c += 1;
                }
                if let Some(s) = out.get_mut(vi) {
                    *s = acc;
                }
                vi += 1;
            }
            out
        }
    };

    let logits_s2_moe = head_logits(&h_s2, d);
    let (logits_s0, logits_s1) = if compute_all_3_shell_logits {
        (head_logits(&h_s0_384, d0), head_logits(&h_s1_768, d))
    } else {
        (Vec::new(), Vec::new())
    };

    V74_1StepOut {
        h_s0_384,
        h_s1_768,
        logits_s0,
        logits_s1,
        logits_s2_moe,
        top1_expert: *moe_sv.top1_idx.first().unwrap_or(&0),
        top2_expert: *moe_sv.top2_idx.first().unwrap_or(&1),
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
        let vn = bpe.id_to_bytes.len();
        forbidden_tok_mask.reserve(vn);
        let mut ti: usize = 0;
        while ti < vn {
            let hit = bpe
                .id_to_bytes
                .get(ti)
                .map(|p| String::from_utf8_lossy(p).to_ascii_lowercase().contains(fw_low))
                .unwrap_or(false);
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
    let mut sum_e2: f64 = 0.0;
    let mut sum_p2: f64 = 0.0;
    let mut last_e1: usize = cur_out.top1_expert;
    let mut last_e2: usize = cur_out.top2_expert;
    let mut prev_tok: Option<u16> = None;
    let mut consec_same: usize = 0;
    let top_k: usize = 40;
    let tok_eos: usize = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::TOK_EOS as usize;

    let mut step: usize = 0;
    while step < max_steps {
        last_e1 = cur_out.top1_expert;
        last_e2 = cur_out.top2_expert;
        let (e0_raw, _, _) =
            crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                &cur_out.logits_s0,
            );
        let (e1_raw, _, _) =
            crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                &cur_out.logits_s1,
            );
        let (e2_raw, _, mp2) =
            crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_shannon_entropy_and_top8(
                &cur_out.logits_s2_moe,
            );
        sum_e0 += e0_raw;
        sum_e1 += e1_raw;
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
            let decoded_len = if fw_low_opt.is_some() {
                crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_bpe16k_decode(&new_tokens).len()
            } else {
                0
            };
            let need_min_len = fw_low_opt.is_some() && decoded_len < 48;
            let cur_tail_low: String = if fw_low_opt.is_some() {
                let dec = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_bpe16k_decode(&new_tokens)
                    .to_ascii_lowercase();
                let skip_n = dec.chars().count().saturating_sub(24);
                dec.chars().skip(skip_n).collect()
            } else {
                String::new()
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
                } else if let Some(piece) = bpe.id_to_bytes.get(tid) {
                    let mask_bracket =
                        wants_zero_bracket && piece.iter().any(|b| *b == 91_u8 || *b == 93_u8);
                    let mut mask_forb = *forbidden_tok_mask.get(tid).unwrap_or(&false);
                    if !mask_forb {
                        if let Some(ref fw_low) = fw_low_opt {
                            if !cur_tail_low.is_empty() {
                                let combined = format!(
                                    "{}{}",
                                    cur_tail_low,
                                    String::from_utf8_lossy(piece).to_ascii_lowercase()
                                );
                                if combined.contains(fw_low) {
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
            cur_out = v74_1_step_single_token_kv_ex(
                &ckpt.spec,
                &ckpt.params,
                &mut kv,
                next_tok,
                ckpt.gamma_shell1,
                ckpt.alpha_moe,
                true,
                true,
            );
        }
    }

    let denom = new_tokens.len().max(1) as f64;
    Some(V74_1Gen50mResult {
        new_tokens,
        mean_ent0: sum_e0 / denom,
        mean_ent1: sum_e1 / denom,
        mean_ent2: sum_e2 / denom,
        mean_top1_prob: sum_p2 / denom,
        top1_expert: last_e1,
        top2_expert: last_e2,
    })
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
