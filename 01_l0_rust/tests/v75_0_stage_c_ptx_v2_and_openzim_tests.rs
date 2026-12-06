// =============================================================================
// ACT-OMEGA NET v75.0.0 -- WAVE C1 INTEGRATION & CENTERED f64 GRADCHECK SUITE
// Verifies:
//   1. All 47 CUDA PTX v2 kernels JIT-compile on live RTX 3050 (`sm_86`).
//   2. Centered f64 finite-difference gradcheck across 16L-class hybrid primitives:
//      DocMask FlashGQA, DocMask Mamba-3 SSM, Shared SwiGLU, Single & Dual-32
//      Top-4 Grouped MoE, Tail Top-4 MoE, Zero-Copy G-MTP (t+2, t+3) heads, and
//      Chunked Masked CE + Online Teacher-Student Matryoshka KL Self-Distillation.
//   3. Exact intra-sequence `doc_id` boundary isolation (`cross_doc_grad == 0.0`)
//      and masked-prompt gradient isolation (`prompt_mask_grad_norm == 0.0`).
//   4. 16-bit Block-Scaled `(m_i16 | v_sqrt_u16<<16)` AdamW convergence +
//      Batched RTX 3050 GPU KV-Cache vs CPU AVX2 KV parity (`max_abs_diff < 1e-4`).
//   5. Canonical `SH-XI-v7500-184M` (`184,220,864` params) Checkpointed VRAM Arena
//      allocation at `M = 4,096` (`T = 2,048` ready) + OpenZIM/KuroANN Tools T443..T448.
// =============================================================================

use std::time::Instant;

use act_omega_l0_core::ffi::{
    stage_b_cuda_set_grouped_moe_mode, stage_b_cuda_set_tensor_core_mode,
    stage_b_cuda_upload_params,
};
use act_omega_l0_core::{
    v75_0_dispatch_stage_c_tool, v75_0_gpu_batched_kv_forward_step,
    v75_0_gpu_checkpointed_forward_and_backward_step, v75_0_init_clean_params,
    v75_0_init_gpu_arena, v75_0_run_stage_c_ptx_v2_gradcheck_and_docmask_audit,
    v75_0_step_single_token_cpu, v75_0_write_receipt_fail_closed, V75_0CpuKvState, V75_0ModelSpec,
    C_WAVE_C1_RECEIPT_PATH, E_WAVE_C1_RECEIPT_PATH,
};

#[test]
fn test_wave_c1_ptx_v2_gradcheck_184m_arena_kv_parity_and_openzim_tools() {
    let t0 = Instant::now();

    // 1. Run centered f64 finite-difference gradcheck + doc_id zero-leakage + 184M arena check
    let rep = v75_0_run_stage_c_ptx_v2_gradcheck_and_docmask_audit()
        .expect("Stage C PTX v2 gradcheck & 184M arena audit must succeed on live RTX 3050");

    println!(
        "WAVE_C1_GRADCHECK: params_184m={} active={} arena_mib={:.2} checked={} max_rel_err={:.3e} max_abs_diff={:.3e} max_grad_mag={:.3e} cross_doc_grad={:.3e} prompt_grad={:.3e}",
        rep.canonical_184m_total_params,
        rep.canonical_184m_active_params,
        rep.canonical_184m_arena_mib,
        rep.checked_params,
        rep.max_rel_err,
        rep.max_abs_diff,
        rep.max_grad_magnitude,
        rep.docmask_cross_doc_grad_max_abs,
        rep.prompt_mask_grad_norm
    );

    assert_eq!(rep.canonical_184m_total_params, 184_223_936);
    assert!(rep.ptx_47_kernels_loaded);
    assert!(
        rep.max_grad_magnitude > 1e-3,
        "Analytic/numeric gradients unexpectedly near zero: {}",
        rep.max_grad_magnitude
    );
    assert!(
        rep.max_rel_err < 5e-2,
        "Centered finite-difference gradcheck max_rel_err too high: {}",
        rep.max_rel_err
    );
    assert_eq!(
        rep.docmask_cross_doc_grad_max_abs, 0.0,
        "Cross-document gradient leaked across doc_id boundary!"
    );
    assert_eq!(
        rep.prompt_mask_grad_norm, 0.0,
        "Masked prompt tokens leaked non-zero gradient!"
    );
    assert!(
        rep.canonical_184m_arena_mib < 4000.0,
        "Checkpointed 184M arena exceeded budget: {:.2} MiB",
        rep.canonical_184m_arena_mib
    );

    // 2. Verify Batched RTX 3050 GPU KV-Cache Decode vs CPU AVX2 KV-Cache Parity + 16-bit Block-Scaled AdamW Descent!
    let _ = stage_b_cuda_set_tensor_core_mode(false);
    let _ = stage_b_cuda_set_grouped_moe_mode(true);
    let spec_kv = V75_0ModelSpec::custom(128, 64, 32, 128, 64, 4, 4, 2, 16, 8, 16, 64);
    let _ = v75_0_init_gpu_arena(&spec_kv, 64).expect("init spec_kv arena");
    let mut params_kv = v75_0_init_clean_params(&spec_kv, 0xCAFE_7500);
    stage_b_cuda_upload_params(&params_kv).expect("upload params_kv");

    // 2a. Batched GPU KV rollout parity across 4 positions vs CPU AVX2 KV-Cache
    let seq_toks: [u16; 4] = [5, 19, 42, 77];
    let mut cpu_st = V75_0CpuKvState::new(&spec_kv);
    let mut cpu_logits = Vec::new();
    let mut gpu_logits = Vec::new();
    let mut max_kv_diff: f32 = 0.0;
    for (pos, &tk) in seq_toks.iter().enumerate() {
        let _ = v75_0_step_single_token_cpu(
            &spec_kv,
            &params_kv,
            1.0,
            10_000.0,
            &mut cpu_st,
            tk,
            true,
            &mut cpu_logits,
        );
        let batch_step = vec![tk as u32, tk as u32];
        v75_0_gpu_batched_kv_forward_step(
            &spec_kv,
            &batch_step,
            2,
            pos,
            16,
            10_000.0,
            1.0,
            &mut gpu_logits,
        )
        .expect("gpu batched kv step");
        for v_i in 0..spec_kv.vocab {
            let d0 = (cpu_logits[v_i] - gpu_logits[v_i]).abs();
            let d1 = (cpu_logits[v_i] - gpu_logits[spec_kv.vocab + v_i]).abs();
            max_kv_diff = max_kv_diff.max(d0).max(d1);
        }
    }
    println!("BATCHED_GPU_KV_VS_CPU_AVX2_MAX_DIFF = {:.3e}", max_kv_diff);
    assert!(
        max_kv_diff < 1e-4,
        "Batched GPU KV-Cache diverged from CPU AVX2 KV: {}",
        max_kv_diff
    );

    // 2b. Verify 16-bit Block-Scaled AdamW + Online Matryoshka KL Self-Distillation monotonic loss descent!
    let _ = stage_b_cuda_set_tensor_core_mode(true);
    let tok_tr: Vec<u32> = (0..32).map(|i| ((i * 7 + 3) % 120) as u32).collect();
    let tgt_tr: Vec<u32> = (0..32).map(|i| (((i + 1) * 7 + 3) % 120) as u32).collect();
    let msk_tr: Vec<f32> = vec![1.0; 32];
    let doc_tr: Vec<u32> = (0..32).map(|i| (i / 16) as u32).collect();

    let mut loss_step1: f64 = 0.0;
    let mut loss_step12: f64 = 0.0;
    for st in 1..=12usize {
        let stats = v75_0_gpu_checkpointed_forward_and_backward_step(
            &spec_kv,
            &mut params_kv,
            &tok_tr,
            &tgt_tr,
            &msk_tr,
            &doc_tr,
            2,
            16,
            0.25,
            0.35,
            0.40,
            0.15,
            0.10,
            1.0,
            0.20,
            0.01,
            10_000.0,
            true,
            true,
            3e-3,
            0.01,
            st,
            None,
        )
        .expect("adamw_fp16mv train step");
        if st == 1 {
            loss_step1 = stats.loss_s2;
        }
        if st == 12 {
            loss_step12 = stats.loss_s2;
        }
    }
    println!(
        "BLOCK_FP16MV_ADAMW_KL_DESCENT: step1_loss={:.4} -> step12_loss={:.4}",
        loss_step1, loss_step12
    );
    assert!(
        loss_step12 < loss_step1 - 0.5,
        "16-bit Block-Scaled AdamW failed to reduce loss: {} -> {}",
        loss_step1,
        loss_step12
    );

    // 3. Exercise Tools T443..T448 against live OpenZIM archives & DuckDB!
    let t444 = v75_0_dispatch_stage_c_tool(444, "{\"rebuild\":true}");
    let t443 = v75_0_dispatch_stage_c_tool(443, "{\"query\":\"sqlite btree index transaction\"}");
    let t445 = v75_0_dispatch_stage_c_tool(445, "{}");
    let t446 = v75_0_dispatch_stage_c_tool(446, "{}");
    let t447 = v75_0_dispatch_stage_c_tool(447, "{}");
    let t448 = v75_0_dispatch_stage_c_tool(448, "{}");

    println!("T444 = {}", t444);
    println!("T443 = {}", t443);
    println!("T445 = {}", t445);
    assert!(t444.contains("\"status\":\"MEASURED\""), "T444 failed: {}", t444);
    assert!(t443.contains("\"status\":\"MEASURED\""), "T443 failed: {}", t443);
    assert!(t445.contains("\"status\":\"MEASURED\""), "T445 failed: {}", t445);
    assert!(t446.contains("\"status\":\"MEASURED\""), "T446 failed: {}", t446);
    assert!(t447.contains("\"status\":\"MEASURED\""), "T447 failed: {}", t447);
    assert!(t448.contains("\"status\":\"MEASURED\""), "T448 failed: {}", t448);

    // 4. Write fail-closed Wave C1 receipt!
    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let receipt_json = format!(
        "{{\n  \"status\": \"MEASURED\",\n  \"wave\": \"Wave_C1_PTX_v2_Checkpointed_184M_And_OpenZIM_Vault\",\n  \"version\": \"v75.0.0\",\n  \"elapsed_ms\": {},\n  \"ptx_47_kernels_loaded\": {},\n  \"canonical_184m_total_params\": {},\n  \"canonical_184m_active_params\": {},\n  \"canonical_184m_arena_mib_at_m4096\": {:.2},\n  \"gradcheck_checked_params\": {},\n  \"gradcheck_max_rel_err\": {:.6e},\n  \"gradcheck_max_abs_diff\": {:.6e},\n  \"gradcheck_max_grad_magnitude\": {:.6e},\n  \"docmask_cross_doc_grad_max_abs\": {:.6e},\n  \"prompt_mask_grad_norm\": {:.6e},\n  \"batched_gpu_kv_vs_cpu_avx2_max_diff\": {:.6e},\n  \"adamw_fp16mv_step1_loss\": {:.6},\n  \"adamw_fp16mv_step12_loss\": {:.6},\n  \"tool_444_ozix\": {},\n  \"tool_443_query\": {},\n  \"tool_445_duckdb_osm\": {}\n}}",
        elapsed_ms,
        rep.ptx_47_kernels_loaded,
        rep.canonical_184m_total_params,
        rep.canonical_184m_active_params,
        rep.canonical_184m_arena_mib,
        rep.checked_params,
        rep.max_rel_err,
        rep.max_abs_diff,
        rep.max_grad_magnitude,
        rep.docmask_cross_doc_grad_max_abs,
        rep.prompt_mask_grad_norm,
        max_kv_diff,
        loss_step1,
        loss_step12,
        t444,
        t443,
        t445
    );
    assert!(v75_0_write_receipt_fail_closed(C_WAVE_C1_RECEIPT_PATH, &receipt_json, true));
    let _ = v75_0_write_receipt_fail_closed(E_WAVE_C1_RECEIPT_PATH, &receipt_json, true);
}
