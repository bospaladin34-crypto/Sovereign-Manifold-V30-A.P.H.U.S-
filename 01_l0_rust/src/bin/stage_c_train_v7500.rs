// =============================================================================
// ACT-OMEGA NET v75.0.0 -- STANDALONE STAGE C SH-XI-v7500-184M TRAINING RUNNER
// Executes Wave C2 (150M-250M+ Decontaminated Planetary + Code + Proof Corpus
// & 25K+ RAG-Native SFT), Wave C3 (5M Warm-vs-Cold Init Ablation + Two-Horizon
// T=512->2048 Checkpointed Pretrain + Held-Out-Selected SFT), and Wave C4
// (4-Oracle Goodhart-Proof GRPO RLVR + Gate 5 & Sealed Gate 6 Certification).
// =============================================================================

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) =
        act_omega_l0_core::v75_1_stage_c_corpus_harvester_sft_rlvr_and_gate6::v75_1_run_stage_c_cli_orchestrator(
            &args,
        )
    {
        eprintln!("STAGE_C_ORCHESTRATOR_FATAL: {}", e);
        std::process::exit(1);
    }
}
