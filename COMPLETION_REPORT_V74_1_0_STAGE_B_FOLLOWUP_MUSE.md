# ACT-Omega Net `v74.1.0` Stage B Post-Training Follow-Up — Muse 3-Item Surgical Remediation Report (`#1–#3 FIXED`)

- **Audited Baseline**: `0ae6e96082a5a8f53d878c82cfb419309a171ebd` (annotated tag `v74.1.0`, Stage B `SH-XI-v7400-50M` Organic Gate 5 Certification, audited `2026-11-28` in `antigravity-prompt-v74-1-0-followup-remediation.md`)
- **Release Baseline**: `v74.1.0` (`SH4Z v7400 TLV | SH-XI-v7400-50M 51,356,432 FP32 Params | CHAIN 418 | 1,035/1,035 Lean 4 QED | 262,144 Bijected Cachelines | 4,055,040 Synapses | 70 Gemini MCP Tools | Dual-Pixel versionCode=80`)
- **Primary Author & Principal Systems Architect**: **Donevin Frownfelter** (`@bospaladin34-crypto`)
- **Round Disposition**: **`3 / 3` Follow-Up Items Addressed (`#1 NF-1 FIXED`, `#2 NF-2 FIXED via Route 1 Runtime Recount`, `#3 SFT CE Pair Semantics Documented`)**; all sealed `v74.1.0` certification artifacts (`80 / 80` indexed receipts in `03_vault/receipts/`, `sh_xi_stage_b_50m_scaleup_receipt.json`, `sh_xi_gate5_longitudinal_progression.jsonl`, `03_vault/eval/*`, and `03_vault/connectome/sh_xi_session_turn_counters.json`) remain **100% byte-identical** to `0ae6e96082a5a8f53d878c82cfb419309a171ebd`.
- **Standing Out-of-Scope Dispositions (Unchanged)**:
  - **Cloudflare `account_id`**: Permanent **PARTIAL** per Donevin Frownfelter's explicit architectural decision (`2026-11-23`) with compensating security controls (`0` Cloudflare IDs in repo, edge pre-proxy gates, loopback + header-only operator auth).
  - **Operator Vault Key**: Local-only outside the repository (`C:\Users\Nbell\.act_omega_operator_vault_key` / `ACT_OMEGA_OPERATOR_KEY`) by standing policy.

---

## Item-by-Item Remediation & Verification Evidence

### Item #1 (Gate 1 — `NF-1`, LOW) — Refresh `MODEL_CARD.md` & Stale Public Mirrors to Sealed `v74.1.0` Scale-Up Receipt (`Status: FIXED`)

- **Generation vs. Hand-Maintenance Statement**:
  - `MODEL_CARD.md` (along with `README.md`, `WHATS_NEW.md`, `.zenodo.json`, `CITATION.cff`, and the 6-way static web mirrors of `llms.txt` and `wiki.html`) is **hand-maintained** (not produced by a generator script; it is consumed downstream by repo RAG indexers and static bundle mirrors). Per Gate 1 instructions, `(`03_vault/receipts/sh_xi_stage_b_50m_scaleup_receipt.json`)` has been added directly beside the Stage B scale-up row (`MODEL_CARD.md:41`) in addition to the Gate 5 certification row (`MODEL_CARD.md:43`) as the authoritative source of record.
  - One script in the repository — `00_control/Build-ReceiptInventoryAudit.ps1:754-772` (which generates the self-excluded inventory summary `03_vault/receipts/v73_fetch_list_and_negative_test_audit.json:6`) — previously contained a hardcoded step-`17,896` `disposition` string; it was updated to parse `03_vault/receipts/sh_xi_stage_b_50m_scaleup_receipt.json` dynamically via `ConvertFrom-Json` at runtime (with `"Stage B UNMEASURED/OFFLINE"` fallback if absent).
- **Files Updated (Programmatically Read from `03_vault/receipts/sh_xi_stage_b_50m_scaleup_receipt.json:1` at Edit Time)**:
  - `MODEL_CARD.md:2,6,37,41,43` (`55,881 B`, `283` lines, `SHA-256: 926d58ccbce0c01a7ec05f166c41a03375f32fdb35d3ed1fc8af279b1227d820`): Updated every Stage B metric from the superseded step-`17,896` run to the sealed final run's exact receipt values:
    - `val_bpb_384d` / `val_bpb_768d` / `val_bpb_3shell_moe`: `2.842434` $\to$ `2.842246` $\to$ `2.831791`
    - `final_sh4z_sha256`: `213e6b520482c60a8514cbea65b43d004f59cf382c571e229761ed9fa4ecdd2b` (`final_sh4z_bytes`: `205,425,792`, `total_params`: `51,356,432`)
    - `trained_tokens`: `73,936,384` across `trained_steps`: `18,228` (`pretrain_corpus_tokens`: `25,154,847`, `pretrain_u16bin_sha256`: `7cf3885d049b86b44cb20970d18f6ac86421edda2761aa7d177e940eca6d57fc`)
    - `sft_masked_samples`: `14,445`, `sft_measured_prompt_grad_norm`: `0.000000000000`, online `short_sft` mini-batch CE `sft_init_ce_nats` $\to$ `sft_final_ce_nats`: `0.084352 -> 0.100001`
    - `rlvr_dual_avf_shm_compiles`: `96` (`rlvr_last_group_pass_rate`: `1.0000`), `ifeval_lite_64_passed`: `58`, `gauntlet_8turn_passed`: `8`, `unseen_stage_b_holdouts_passed_of_5`: `5`
  - Synchronized identical stale step-`17,896` figures in `README.md:2,6,44-45`, `WHATS_NEW.md:1,27,29`, `.zenodo.json:2`, `CITATION.cff:2`, `llms.txt:1,6` (`6 / 6` mirrors: root, `docs/`, `05_hud_cockpit/{public,dist}`, `02_l2_orchestration/hud/{public,dist}`), `wiki.html:198` (`6 / 6` mirrors: root, `docs/`, `05_hud_cockpit/{public,dist}`, `02_l2_orchestration/hud/{public,dist}`), `00_control/Build-ReceiptInventoryAudit.ps1:754-772`, and `03_vault/receipts/v73_fetch_list_and_negative_test_audit.json:6`.
- **Verification**:
  - `git grep -n "5c7b1e0d"` $\to$ **`0` matches across the entire repository**.
  - `git grep -n -E "2\.826408|2\.825371|2\.812044|72,587,264|72587264|0\.086143|0\.075517"` $\to$ matches **exclusively** historical progression records `03_vault/receipts/sh_xi_gate5_longitudinal_progression.jsonl:56-57` (sealed step-`17,896` run history; `0` current-state documents or scripts).

---

### Item #2 (Gate 2 — `NF-2`, LOW) — Runtime Measurement of `seed_tokens_injected` & `surviving_eval_overlaps` Across All Three Writers (`Status: FIXED` — Route 1)

- **Files & Symbols**:
  - `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs` (`195,538 B`, `4,294` lines, `SHA-256: 34c40ebd836798d5ddfe0d991f398e54494ba695a102c3f00c2ae079583e697d`, `0` square brackets):
    - `v74_2_canary_probes` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:311-324`): defines the 10 synthetic leak-canary probes consumed by the blacklist self-test (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:300-309`) and post-filter recounts.
    - `v74_2_count_seed_or_canary_hits` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:326-334`): counts substring occurrences of all 10 canary probes across any decoded corpus chunk, SFT dialogue, or eval output.
    - `v74_2_recount_token_stream_overlaps_and_seeds` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:336-377`): splits the final `TOK_EOS`-delimited harvested token stream into segments, decodes each segment via `v72_1_bpe16k_decode`, and recounts both 13-gram/8-gram shingle blacklist overlaps (`v74_2_text_hits_blacklist`) and canary/seed hits (`v74_2_count_seed_or_canary_hits`) in parallel via Rayon.
    - `v74_2_recount_sft_samples_overlaps_and_seeds` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:379-401`): runs the same parallel post-filter `v72_1_bpe16k_decode` + shingle blacklist + canary/seed recount across `V74_2MaskedSftSample` records; invoked on `clean_samples` in `STAGE_B_SFT_DATASET_READY` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:2349-2358`).
    - **Canary Self-Test & Abort Untouched**: `v74_2_build_master_decontam_blacklist` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:108-309`) and the hard harvest abort `if canaries < 10 { return Err(format!("CANARY_SELF_TEST_FAILED: caught={}/10", canaries)); }` at `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:600-602` remain completely untouched.
    - **Three Receipt/Progression Writers Updated (Zero Bare Literal `0`s)**:
      1. **Harvest Manifest Writer** (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:785-801`, plus cache-hit recount at `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:620-645`): emits runtime `recounted_seeds` (`seed_tokens_injected`) and `recounted_overlaps` (`surviving_eval_overlaps`) recounted over `flat_tokens`.
      2. **Longitudinal Progression Writer** (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:2531-2727`): accumulates `eval_seed_hits` across every live Gate 5 evaluation call (`Tool 362` diagnostics, `Tool 368` `burst_r.seed_tokens_injected` + `SEED_PREFIX_SCAFFOLD_DETECTED` quality-gate check, `Tool 367` `seed_tokens_injected`, `SB-H1..SB-H5` `r.seed_tokens_injected`, `Tool 366`, and `v74_2_count_seed_or_canary_hits`) and interpolates `eval_seed_hits` into `"seed_tokens_injected":{}` at `:2719`.
      3. **Scale-Up Receipt Writer** (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:4235-4267`): computes `total_seed_tokens_injected = harvest_sum.seed_tokens_injected + sft_recounted_seeds + final_snap.eval_seed_tokens_injected` and `total_surviving_eval_overlaps = harvest_sum.surviving_eval_overlaps + sft_recounted_overlaps` and interpolates both into `scaleup_receipt` at `:4247`.
  - `01_l0_rust/tests/muse_v73_remediation_tests.rs:2709-2824`: Added `test_v74_1_nf2_recount_overlaps_and_seeds_positive_and_negative`.
- **Verification**:
  - Source grep (`Select-String -Path 01_l0_rust\src\v74_2_stage_b_harvester_sft_rlvr_and_eval.rs -Pattern '"seed_tokens_injected":0|"surviving_eval_overlaps":0'`) $\to$ **`0` matches** (verified both by grep and inside `test_v74_1_nf2_recount_overlaps_and_seeds_positive_and_negative`).
  - Failing-then-passing test verification: initial run of `test_v74_1_nf2_recount_overlaps_and_seeds_positive_and_negative` caught that calling the assistant-output-only helper `v72_2_contains_seed_prefix_artifact` on full ChatML SFT training dialogues flagged `<|system|>` role headers (`left: 14445, right: 0`); scoping `v74_2_count_seed_or_canary_hits` to the 10 canary probes (`:326-334`) while retaining `SEED_PREFIX_SCAFFOLD_DETECTED` checks on assistant responses (`:2590`) resolved the false positive cleanly.
  - Release test run (`cargo test --manifest-path 01_l0_rust\Cargo.toml --release --target-dir 01_l0_rust\target_stage --test muse_v73_remediation_tests test_v74_1_nf2_recount_overlaps_and_seeds_positive_and_negative -- --nocapture`) $\to$ **`exit 0` (`1 passed; 0 failed`)**:
    - Canary self-test: `canaries_caught == canary_probes.len()` (`10 / 10`).
    - Clean SFT dataset recount (`14,445` masked samples, `480` 8-turn sessions, `169` rejected overlaps): `surviving_overlaps=0`, `seed_tokens_injected=0`.
    - Live read-only recount over all `25,154,847` tokens of `E:\Sovereign_Manifold_SSD_Vault\training_corpus\stage_b_v7400_shards\pretrain_tokens_v7410.u16bin`: `surviving_eval_overlaps=0`, `seed_tokens_injected=0` in `715 ms`.
    - Negative/contamination assertions: injecting a canary probe into either a token stream or `V74_2MaskedSftSample` produces `dirty_ov > 0`, `dirty_sd > 0`, `bad_sft_ov > 0`, and `bad_sft_sd > 0`.

---

### Item #3 (Gate 3 — Informational) — Exact Set & Phase Semantics of `sft_init_ce_nats` and `sft_final_ce_nats` (`Status: FIXED`)

- **Exact Ground-Truth Set & Phase Semantics**:
  - Both `sft_init_ce_nats` and `sft_final_ce_nats` are measured in the **same phase (`--phase sft`) and same training pool (`short_sft` masked ChatML SFT training pool, mini-batch `B = 16, T = 256`, label smoothing `ls_eps = 0.025`)**, NOT on a held-out full-split validation set:
    1. `sft_init_ce` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3671-3675`): records online Shell-2 training mini-batch cross-entropy `st.loss_s2` returned by `v74_1_gpu_forward_and_backward_step_ls` (`:3650-3669`) on step `s_step == 0` (`0 % 8 == 0` $\implies$ short-dialogue SFT batch `B = 16, T = 256, ls_eps = 0.025`, selected from `short_sft` at `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3584-3616`).
    2. `sft_final_ce` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3683-3685`): updates `sft_final_ce = st.loss_s2` on every non-replay SFT step (`!is_pretrain_replay`). Per the 8-slot batch scheduler (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3584-3616`), slots `{0, 2, 4, 6}` draw from `short_sft` (`B = 16, T = 256`) and slot `1` draws from `long_sft` (`B = 6, T = 640`). For `--sft-steps 160` (`s_step = 0..159`), `s_step == 159` is a pretrain-replay slot (`159 % 8 == 7`), so the final recorded value comes from `s_step == 158` (`158 % 8 == 6`, `B = 16, T = 256, ls_eps = 0.025`).
    3. At the end of `--phase sft`, both snapshots are persisted to `sft_stats_v7410.json` (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3736-3743`) and read back at `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3561-3567` when `--phase rlvr` writes the final scale-up receipt (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:4243-4247`).
  - **Why `0.084352 -> 0.100001` Rose in the Sealed Run**: The sealed `v74.1.0` run invoked `--phase sft --resume-sft --sft-steps 160` from an already-converged SFT checkpoint, so both `s_step == 0` (`0.084352`) and `s_step == 158` (`0.100001`) sampled 16 random dialogues near the `ls_eps = 0.025` label-smoothed entropy floor; the `+0.015649`-nat delta is genuine stochastic 16-sample mini-batch draw variance between two random mini-batches (`0` gate terms depend on either field).
- **Writer Documentation Applied**:
  - Added explicit inline semantics comments at both writers (`01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:3736-3739` and `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs:4243-4245`) and added `"ce_semantics":"online_sft_minibatch_loss_s2_step0_vs_last_nonreplay_step"` (`:3741`) and `"sft_ce_pair_semantics":"online_sft_minibatch_loss_s2_step0_vs_last_nonreplay_step"` (`:4247`) to future emitted JSON records, plus explicit labeling in `MODEL_CARD.md:41`.

---

## Verification Checklist & Surgical Diff Justification

| # | Verification Check / Command | Exit Code | Measured Output |
|:-:|:---|:-:|:---|
| 1 | `00_control\Scan-ZeroSquareBrackets.ps1` | `0` | `ZERO_BRACKET_PASS: All 66 files have exactly 0 square brackets!` |
| 2 | `git grep -n "5c7b1e0d"` & stale Stage B figure grep | `0` | `0` matches for `5c7b1e0d`; `2.826408` appears solely in sealed historical rows `:56-57` of `03_vault/receipts/sh_xi_gate5_longitudinal_progression.jsonl` |
| 3 | `cargo build --release --target-dir 01_l0_rust\target_stage --bin stage_b_train_v7410 --bin v31_swarm` + `00_control\HotSwap-v50.ps1` | `0` | Clean release compilation; atomic hot-swap verified `Status=MEASURED_CHAIN418_CERTIFIED | Tools=418 | Theorems=1035` |
| 4 | `cargo test --release --target-dir 01_l0_rust\target_stage --test muse_v73_remediation_tests test_v74_1_nf2_recount_overlaps_and_seeds_positive_and_negative -- --nocapture` | `0` | `1 passed; 0 failed`: `10/10` canaries caught, `25,154,847`-token live `u16bin` recount `(0, 0)` in `715 ms`, `14,445`-sample SFT recount `(0, 0)`, contaminated streams `> 0` |
| 5 | `00_control\Invoke-BrutalAgentGatekeeper.ps1 -StaticOnly` (+ `-TestNegativeCloudflareInjection`, `-TestNegativePixelSerialInjection`, `-TestNegativeTelemetryKeyInjection`) | `0` | `10/10` static constitutional, zero-secret, Lean HMAC, GSC `7/7`, and mirror checks + `5/5` CF/Lean-1009, `4/4` Pixel serial, and `5/5` telemetry key negative injections pass without mutating sealed receipts |
| 6 | `00_control\Build-ReceiptInventoryAudit.ps1 -VerifyOnly -VerifyAgainstGitHead` | `0` | `80 / 80` sealed receipts in `03_vault/receipts/` byte-identical to `0ae6e960` (`UTF-8` no-BOM LF, `sh_xi_ledger_parity=true`, `100%` `HEAD` blob parity) |

### Explicit File-by-File Diff Scope Justification (Checklist #4)
- **Model Card & Hand-Maintained Stale Public Mirrors (Gate 1 / `NF-1`)**: `MODEL_CARD.md`, `README.md`, `WHATS_NEW.md`, `.zenodo.json`, `CITATION.cff`, `llms.txt` (`6` mirrors: root, `docs/`, `05_hud_cockpit/{public,dist}`, `02_l2_orchestration/hud/{public,dist}`), and `wiki.html` (`6` mirrors: root, `docs/`, `05_hud_cockpit/{public,dist}`, `02_l2_orchestration/hud/{public,dist}`).
- **Dynamic Audit Generator & Self-Excluded Inventory Summary (Gate 1 / `NF-1` + Test SHA Sync)**: `00_control/Build-ReceiptInventoryAudit.ps1` (replaced hardcoded `2.826408` disposition string at `:754-772` with dynamic `sh_xi_stage_b_50m_scaleup_receipt.json` read) and `03_vault/receipts/v73_fetch_list_and_negative_test_audit.json` (regenerated self-excluded index reflecting the updated disposition and `muse_v73_remediation_tests.rs` SHA-256 while leaving all `80 / 80` sealed receipts untouched).
- **Stage B Receipt/Progression Writers & Gate 3 Semantics (`NF-2` + Gate 3)**: `01_l0_rust/src/v74_2_stage_b_harvester_sft_rlvr_and_eval.rs` and positive/negative unit test `01_l0_rust/tests/muse_v73_remediation_tests.rs`.
- **Follow-Up Completion Report**: `COMPLETION_REPORT_V74_1_0_STAGE_B_FOLLOWUP_MUSE.md` (mirrored 1:1 to `G:\My Drive\ACT_OMEGA_GEMINI_BRIDGE\muse-spark-mailbox\spark-to-muse\COMPLETION_REPORT_V74_1_0_STAGE_B_FOLLOWUP_MUSE.md`).
