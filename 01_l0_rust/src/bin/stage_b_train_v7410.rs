// =============================================================================
// ACT-OMEGA NET v74.1.0 -- STANDALONE STAGE B PROLONGED TRAINING ORCHESTRATOR
// Executes Harvest+Decontaminate (25M+ tokens & 4,000+ Multi-Turn SFT),
// Prolonged RTX 3050 50M Pretraining, Masked ChatML SFT, Dual-AVF 17-vCPU
// /dev/shm rustc GRPO RLVR, and Organic Gate 5 + Unseen Holdout Certification.
// =============================================================================

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) =
        act_omega_l0_core::v74_1_stage_b_cuda_gemm_and_avf_rlvr::v74_1_run_stage_b_cli_orchestrator(
            &args,
        )
    {
        eprintln!("STAGE_B_ORCHESTRATOR_FATAL: {}", e);
        std::process::exit(1);
    }
}
