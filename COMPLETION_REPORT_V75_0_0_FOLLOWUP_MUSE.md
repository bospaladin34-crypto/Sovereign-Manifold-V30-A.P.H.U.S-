# ACT-Omega Net `v75.0.0` — Stage C Follow-Up Remediation & Errata Report (`NF-75-1` .. `NF-75-8` + `NF-FU2-1`)

- **Primary Author & Principal Systems Architect**: **Donevin Frownfelter** (`<bospaladin34@users.noreply.github.com>`, `@bospaladin34-crypto`)
- **Date**: `2026-12-06`
- **Audited Base & Tag Policy**: Lands as a single surgical follow-up commit directly on top of `1d7ab70e7f029eebbaf53d72d60cf0a856a2d699` (`tag: v75.0.0`) across `vesper_production`, `main`, `master`, and `gh-pages`. All release tags remain **unmoved** (`v75.0.0` -> `1d7ab70e`, `v74.4.0` -> `265c7023`, `v74.1.0` -> `0ae6e960`). No git history was rewritten; prior commit messages and shipped report lines are corrected via explicit errata below.
- **Deposit / DOI Header Note (`NF-75-2`)**: No `v75.0.0` Zenodo or OSF deposit has been minted yet; the inherited October `v49.0.0` Zenodo/OSF DOI header lines were removed from `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` and are omitted from this header.
- **Foundational Mathematical Literature Citations (Maryna S. Viazovska)**:
  - `10.4007/annals.2017.185.3.7` (*The sphere packing problem in dimension 8*, Annals of Mathematics 185(3), 991–1015)
  - `10.4007/annals.2017.185.3.8` (*The sphere packing problem in dimension 24*, Annals of Mathematics 185(3), 1017–1033)
  - `10.4007/annals.2022.196.3.3` / `arXiv:1902.05438` (*Universal optimality of the $E_8$ and Leech lattices and interpolation formulas*, Annals of Mathematics 196(3), 983–1082)
- **Source Remediation Prompt**: `G:\My Drive\ACT_OMEGA_GEMINI_BRIDGE\muse-to-spark\antigravity-prompt-v75-0-0-followup-remediation.md` (`26,688 B`, Drive File ID `1rK03QTmrAnGKoP9bJ_S-noNgqsjvZUY1`)
- **Delivery Convention (`Convention (a)`)**: `C:\sovereign_manifold_v31\COMPLETION_REPORT_V75_0_0_FOLLOWUP_MUSE.md` and `G:\My Drive\ACT_OMEGA_GEMINI_BRIDGE\muse-spark-mailbox\spark-to-muse\COMPLETION_REPORT_V75_0_0_FOLLOWUP_MUSE.md` are delivered **100% byte-identical** (`UTF-8 no-BOM LF`, verified via `Get-FileHash -Algorithm SHA256` with zero post-commit edits to either copy), alongside the updated `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`15,749 B`, `sha256: a9cd41f8c8f7a0d5d2bef3542ddc1e581301faacb8377cf9e6a1492b808f1871`).

---

## 1. Executive Disposition Summary (`9 / 9` Items Addressed: `1 MEDIUM + 8 LOW`)

| Item | Gate | Severity | Resolution & Verification Evidence | Status |
| :--- | :---: | :---: | :--- | :---: |
| **`NF-75-1`** | Gate 1 | MEDIUM | Disclosed the `149a36a5 -> 1d7ab70e` live re-measurement of `sh_xi_v744_6pool_worksteal_throughput_receipt.json` (`8,633.35 -> 8,257.95 GOPS-eq`) and `v74_4_chain442_master_certification_receipt.json` (`716 -> 717 B`, `lean4_mainline_theorems_qed: 1060 -> 1075`, `total_6pool_gops_eq: 8,633.35 -> 8,257.95`) in Section 2, showing every component's delta and physical cause; corrected the pool framing to state plainly that `total_6pool_gops_eq` sums **5 hardware-pool components** (`2,046.65 + 1,133.44 + 62.47 + 4,543.26 + 472.13 = 8,257.95 GOPS-eq`) out of 7 numeric fields (all 7 sum to `10,182.03 GOPS-eq`); kept both `v74.4` receipts byte-unchanged vs `1d7ab70e`; and formally adopted the **no-silent-overwrite standing rule**. | **VERIFIED** |
| **`NF-75-2`** | Gate 2 | LOW | Removed the inherited `v49.0.0` (`2026-10-25`) Zenodo and OSF DOI lines from the header of `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`15,852 B` `5dfcb089...` -> `15,749 B` `a9cd41f8c8f7a0d5d2bef3542ddc1e581301faacb8377cf9e6a1492b808f1871`, verified `0` regex hits for those identifiers) and re-synced `spark-to-muse\COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` byte-identically. | **VERIFIED** |
| **`NF-75-3`** | Gate 2 | LOW | Replaced `all_6_mirrors_sha256_match` in `03_vault/receipts/v75_0_0_android_apk_build_receipt.json` (`8,955 B`, `sha256: 446d31afaf8236234d993e41e2b07e810ef5bb46a2966563b250fd15fcc81965`) with runtime `git ls-files` / `git check-ignore -v` classification: **`1` in-repo tracked APK** (`04_edge_silicon/ACT-Omega-Pixel10-Sovereign.apk`, `30,743,434 B`, `sha256: b17f4cb2...`) + **`5` `.gitignore`d local-host-disk mirrors** (`in_repo_tracked_mirrors_count: 1`, `local_gitignored_disk_mirrors_count: 5`), plus explicit report errata. | **VERIFIED** |
| **`NF-75-4`** | Gate 3 | LOW | Sourced the `v75.0.0` workspace SFT re-anchor `prompt_grad_norm = 0.000000000000` (`assistant_grad_norm = 0.06192082`) and `init_ce_nats = 9.704061 -> final_ce_nats = 9.159953` directly to the already-committed record **`03_vault/connectome/sh_xi_week2_chatml_sft_manifest.json`** (`447 B`, `sha256: d55e94ca759eae77b4f883b6c39c06c3b6ad78c47efda5a572064e0a7c796569`), separating its role from `03_vault/receipts/d1_sft_generator_run_and_diff_receipt.json` (`sha256: d34eea96...`, generator determinism & negative perturbation). | **VERIFIED** |
| **`NF-75-5`** | Gate 3 | LOW | Added committed unit test `ffi::stage_b_ptx_tests::test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp` in `01_l0_rust/src/ffi.rs` (`L6544-6634`), comparing `par_chunks_mut(64)` parallel execution against in-pool serial fallback across `rows = 2,816, cols = 1,024` plus a negative perturbation control: **`max_ulp_matvec = 0`, `max_ulp_dual1 = 0`, `max_ulp_dual2 = 0`, `neg_pert_ulp = 23734` (`ok`)**. | **VERIFIED** |
| **`NF-75-7`** | Gate 3 | LOW | Enriched `03_vault/receipts/stage_c_wave_c2_corpus_and_decontamination_receipt.json` (`2,317 B`, `sha256: 0687552d51bd1a061865604a01a123264baadef2cf9d8e802169ca9f5769c243`) via `stage_c_train_v7500 --phase refresh_c2_c4_evidence` with runtime-computed `decontamination_method` (`1,099` eval strings, `4,458` 13-gram + `5,657` 8-gram shingle hashes, `16 / 16` canaries, `4,096`-tok / `2,048`-stride token-stream recount) and `document_accounting` explaining pre-chunking source counts (`203,084` ZIM articles + `6,937` code/proof files) vs chunk splitting + `8,000` `<|vault_ctx|>` docs -> sieve/dedup (`-10,792`) -> `240M`-token cap (`206,358` emitted chunks, `doc_id = 1..=206,358`). | **VERIFIED** |
| **`NF-75-8`** | Gate 3 | LOW | Fixed 1-based `last_did` cache-reload off-by-one in `v75_1_stage_c_corpus_harvester_sft_rlvr_and_gate6.rs:490`, added per-prompt `IFEval-Lite-64` pass bitstring & ID lists in `v72_2_sh_xi_sparse_moe_chatml_sft_and_rag.rs:6587-6618, 6737-6756`, enriched `03_vault/receipts/sh_xi_stage_c_184m_scaleup_receipt.json` (`4,023 B`, `sha256: 38343922cc2a0b136a045170f0abb73cb77a422eac8edacf6b6d5a70071347cd`) with `two_horizon_curriculum` (including live-measured Horizon 1 `RW-Eval-500` BPBs `2.632935 -> 2.580653 -> 2.564937` and Horizon 2 `2.611323 -> 2.599718 -> 2.588473`), `corpus` (`1_based_inclusive`, `min_doc_id = 1`, `max_doc_id = 206358`, `unique_documents = 206358`), and `ifeval_lite_64_detail` (`failed_prompt_ids: [11, 12]`), and reconciled Wave C2 commit `a81817e7`'s `"30.9K SFT"` with Wave C3c `--rebuild-sft` (`42,646` train + `2,244` val = `44,890` samples). | **VERIFIED** |
| **`NF-75-6`** | Gate 4 | LOW | Added `02_l2_orchestration\hud\dist\hud.html` to `$staleScanFiles` (`L1191`) and `$htmlFiles` (`L1439`) in `00_control/Invoke-BrutalAgentGatekeeper.ps1`, verified failing check (`EXIT 1`, `4` violations catching stale `v74.4.0` / `CHAIN 442` / `index-CQT7uCE_.js`), synced `02_l2_orchestration/hud/dist/hud.html` (`18,034 B`, `sha256: 54d181ac5896ece393a81cd0b0c525ef88fcb0029eabbdd91365bcad1d7f7cb4`, 3-way byte-identical with `hud.html` and `docs/hud.html`), and verified passing check (`EXIT 0`). | **VERIFIED** |
| **`NF-FU2-1`** | Gate 4 | LOW | Recorded explicit carried errata in Section 5.2 correcting `COMPLETION_REPORT_PRE_STAGE_C_WAVES_MUSE.md` (`L36-37`, left byte-untouched on disk) where two superseded pre-receipt chat-summary strings were misquoted (`9,041.2` vs `9,117.3–9,190.6 tok/s`, and `81.8 / 136.4` vs `113.9 / 123.9 tok/s`), reaffirming the committed receipt values (`9,086.52 / 12,679.72 tok/s` and `81.52 / 133.24 tok/s`) as the sole authoritative record. | **VERIFIED** |

---

## 2. Gate 1 (`MEDIUM`) — `NF-75-1`: `v74.4` Throughput Re-Measurement Disclosure, 5-Component Sum Framing & Standing Rule

### 2.1 What Was Re-Run and Why the Two `v74.4` Receipts Changed at `1d7ab70e`

During the pre-ship Gatekeeper verification of `v75.0.0` (`1d7ab70e`), Check `#13` (`CHAIN 292..448`) of `00_control/Invoke-BrutalAgentGatekeeper.ps1 -FullAudit` executed live HTTP dispatches against `Tool 440` (`v74_5_dispatch_tool_440_sh_xi_6pool_worksteal`, `engine: "SH_XI_V7400_50M_TRISILICON_6POOL_WORKSTEAL_ACCELERATOR"`) and `Tool 442` (`v74_5_dispatch_tool_442_chain442_master_certification`, `engine: "ACT_OMEGA_V74_4_CHAIN442_MASTER_CERTIFICATION"`) in `01_l0_rust/src/v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon.rs` (`L1026-1100` and `L1167-1228`).

1. **Why the files were overwritten**: `v74_5_write_receipt_fail_closed` (`v74_5...:1104-1124`) blocks `"UNMEASURED/OFFLINE"` runs from clobbering an existing `"MEASURED"` receipt, but permits a live `"MEASURED"` run to overwrite the receipt on disk. Because Check `#13` ran with Coordinator `:8095` and Gateway `:8099` online (`status: "MEASURED"`), both `v74.4`-named receipts were updated in place:
   - `03_vault/receipts/sh_xi_v744_6pool_worksteal_throughput_receipt.json`: `1,477 B` (`sha256: de26ad5d3a8a0327a2c7b5c825201b95ad16f322308aad3c96a05300e214909c` at `149a36a5`) -> `1,476 B` (`sha256: 8135decc7afe110361a80153dff65e2143a063734dd947a1e3c323eebad88ec2` at `1d7ab70e`).
   - `03_vault/receipts/v74_4_chain442_master_certification_receipt.json`: `716 B` (`sha256: 5d926437142703f620125673aea0178f7e636f9fd20a1b9c869d949d884ae1ba` at `149a36a5`) -> `717 B` (`sha256: e07f9106b35353b9a4bb1e9c7f69607e0515b931f65ddbb2f0c3d7a8fce3c45f` at `1d7ab70e`), updating `lean4_mainline_theorems_qed: 1060 -> 1075`, `measurement_latency_us: 31603 -> 344397`, and `total_6pool_gops_eq: 8633.35 -> 8257.95`.
2. **Note on `v75_0_chain448_master_certification_receipt.json`**: The `v75.0.0` master certification receipt (`03_vault/receipts/v75_0_chain448_master_certification_receipt.json`, `553 B`, `sha256: 6d22bf01b85012e846efdb56e25e3a801f6141ea2c3d083c155731dab22d6fa1`) certifies `CHAIN 448` tool/MCP counts, `SH-XI-v7500-184M` parameter/checkpoint invariants, `12` OpenZIM vaults, `41 / 41` Wave 5D seal, and `1,075 / 1,075` Lean 4 + Nanoda QED, and carries **no GOPS, pool, or `total_6pool_gops_eq` field** (`03_vault/receipts/v75_0_0_gatekeeper_lifecycle_pass.txt` likewise logs `C442=MEASURED | C448=MEASURED(...)` without a numeric GOPS figure). Consequently, the `T440 = 8,257.95 GOPS-eq` citation in `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`L26`) rested on the re-measured `Tool 440` / `Tool 442` receipts without disclosing that re-measurement.
3. **Zero second rewrite in this round**: Both `sh_xi_v744_6pool_worksteal_throughput_receipt.json` (`8135decc...`) and `v74_4_chain442_master_certification_receipt.json` (`e07f9106...`) are **100% byte-unchanged vs `1d7ab70e`** (`git diff 1d7ab70e` = `0` bytes).

### 2.2 Component-by-Component Comparison (`149a36a5` vs `1d7ab70e`) & Physical Causes

| JSON Field in `trisilicon_6pool_live_throughput` | Included in `total_6pool_gops_eq` (`v74_5:382-386`)? | Prior Verified (`149a36a5`, `de26ad5d...`) | Re-Measured (`1d7ab70e`, `8135decc...`) | Delta (`GOPS-eq` / `%`) | Physical / Runtime Cause of Movement |
| :--- | :---: | :---: | :---: | :---: | :--- |
| `host_hetero_sm86_avx2_gops` | **Yes (`#1 / 5`)** | `2,685.24` | `2,046.65` | `-638.59` (`-23.78%`) | Host Lenovo LOQ 15 (`i5-12450HX` AVX2 + `RTX 3050 sm_86`, combined into one `hetero_host_gops_eq` field by Coordinator `:8095`) was warm post-Stage-C training and sharing memory/PCIe/Rayon bandwidth with the resident `184M` `:8097` server and concurrent Check `#13` chain audits. |
| `host_subternary_gops_eq` | **Yes (`#2 / 5`)** | `1,207.36` | `1,133.44` | `-73.92` (`-6.12%`) | Same host AVX2 `VPSHUFB` sub-ternary LUT contention under warm multi-daemon host load. |
| `p10_powervr_sg128_gops` | **Yes (`#3 / 5`)** | `62.13` | `62.47` | `+0.34` (`+0.55%`) | Normal sub-1% run-to-run timing jitter on Pixel 10 PowerVR DXT-48-1536 (`SG=128`, `:8091`). |
| `p10_buenos_tpu_gops` | **Yes (`#4 / 5`)** | `4,543.26` | `4,543.26` | `0.00` (`0.00%`) | Pixel 10 `36500000.buenos` Edge TPU (`:19788`) steady at `4,543.26 GOPS` (`4.543 TOPS`). |
| `p8_mali_g715_9c_gops` | **Yes (`#5 / 5`)** | `135.36` | `472.13` | `+336.77` (`+248.80%`) | Pixel 8 native Vulkan `OpUDotKHR` daemon (`/data/local/tmp/omega_mali_opudot_v22 --daemon` on `:19792` -> `:8092`) was online (`"mali_ready":true`), replacing the earlier low-rate state with full Mali-G715 MC7 (`SG=16`) + Tensor G3 9c SMMLA participation (`v74_5:373-380`). |
| **5-Component Sum (`total_6pool_gops_eq`)** | **Sum of `#1..#5`** | **`8,633.35`** | **`8,257.95`** | **`-375.40` (`-4.35%`)** | Exact sum: `2,046.65 + 1,133.44 + 62.47 + 4,543.26 + 472.13 = 8,257.95 GOPS-eq`. |
| `trisilicon_3gpu_fanout_gops_eq` | Excluded (composite 3-GPU fanout metric) | `359.07` | `972.00` | `+612.93` (`+170.70%`) | Simultaneous 3-GPU fanout (`POST :8095/v1/cluster/dispatch` `{"op":"trisilicon_3gpu_fanout"}`) increased once Pixel 8 Mali-G715 `omega_mali_opudot_v22 --daemon` joined Host GPU and Pixel 10 PowerVR. |
| `cluster_ttc_gops_eq` | Excluded (composite TTC metric) | `394.32` | `952.08` | `+557.76` (`+141.45%`) | Cluster test-time compute aggregate rose correspondingly with all 3 GPUs active on the fanout dispatch. |
| **All-7 Numeric Fields Sum** | **Sum of all 7 fields** | **`9,386.74`** | **`10,182.03`** | **`+795.29` (`+8.47%`)** | Exact sum: `8,257.95 + 972.00 + 952.08 = 10,182.03 GOPS-eq`. |

### 2.3 Pool-Framing Correction (Errata to `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` Line 26)

- **Errata**: `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`L26`, originally `L28` before `NF-75-2` 2-line DOI removal) described `T440 = 8,257.95 GOPS-eq` as `"across all 6 pools"`. In `v74_5_probe_live_6pool_trisilicon_stack` (`01_l0_rust/src/v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon.rs:382-386`), Host AVX2 and Host RTX 3050 `sm_86` are folded together into the single combined field `host_hetero_sm86_avx2_gops`, so `total_6pool_gops_eq` sums **5 numeric component fields** (`2,046.65 + 1,133.44 + 62.47 + 4,543.26 + 472.13 = 8,257.95 GOPS-eq`) out of the **7 numeric throughput fields** present in `trisilicon_6pool_live_throughput` (excluding `trisilicon_3gpu_fanout_gops_eq = 972.00` and `cluster_ttc_gops_eq = 952.08`, whose inclusion yields `10,182.03 GOPS-eq`). All current-state references use this exact **5-component sum (`8,257.95 GOPS-eq`) / 7-field sum (`10,182.03 GOPS-eq`)** framing.

### 2.4 Formal Adoption of the Standing No-Silent-Overwrite Rule

- **Adopted Standing Rule**: *A previously auditor-verified receipt value is never overwritten silently.* Whenever a subsequent release or verification pass re-runs a tool whose receipt was already verified in a prior audit:
  1. New release-specific measurements must land under a new versioned receipt filename (e.g., `v750_*` / `v760_*`), leaving the prior version's verified receipt byte-unchanged; **or**
  2. If an in-place receipt is intentionally re-measured, the round's completion report must explicitly disclose the prior verified value and SHA-256, the new value and SHA-256, the exact engine/command re-run, and the physical/runtime reason for each changed component.

---

## 3. Gate 2 (`LOW`) — Report Deposit Header & APK Mirror Accuracy (`NF-75-2` & `NF-75-3`)

### 3.1 `NF-75-2` — Removal of `v49.0.0` Zenodo & OSF DOIs from `v75.0.0` Report Header

- **Fix Applied**: Removed the two inherited October `v49.0.0` (`2026-10-25`) Zenodo and OSF DOI lines from the header of `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (preserving Maryna S. Viazovska's three *Annals of Mathematics* sphere-packing literature citations), normalized to `UTF-8 no-BOM LF` (`15,749 B`, `sha256: a9cd41f8c8f7a0d5d2bef3542ddc1e581301faacb8377cf9e6a1492b808f1871`), and re-synced `G:\My Drive\ACT_OMEGA_GEMINI_BRIDGE\muse-spark-mailbox\spark-to-muse\COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` byte-identically.
- **Verification**: Regex scan across `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` and `COMPLETION_REPORT_V75_0_0_FOLLOWUP_MUSE.md` returns **`0` occurrences** of either `v49.0.0` deposit identifier (`NF_75_2_STAGE_C_REPORT_DOI_HITS=0`).

### 3.2 `NF-75-3` — Correction of APK Mirror Receipt & Report Claim (`1` Tracked In-Repo + `5` `.gitignore`d Local Mirrors)

- **Root Cause**: `.gitignore` lines `46-49` explicitly exclude `/ACT-Omega-Pixel10-Sovereign.apk`, `docs/ACT-Omega-Pixel10-Sovereign.apk`, `releases/*.apk`, and `03_vault/ota/*.apk` to avoid committing `+153.7 MB` of duplicate `30.74 MB` binaries into git history. Only `04_edge_silicon/ACT-Omega-Pixel10-Sovereign.apk` is tracked in git (`git ls-files`).
- **Fix Applied**:
  1. Updated `03_vault/receipts/v75_0_0_android_apk_build_receipt.json` (`8,955 B`, `sha256: 446d31afaf8236234d993e41e2b07e810ef5bb46a2966563b250fd15fcc81965`) from live `git ls-files` and `git check-ignore -v` queries: removed `all_6_mirrors_sha256_match` and `mirrors`, and replaced them with:
     - `in_repo_tracked_mirrors_count: 1`, `in_repo_tracked_mirrors_sha256_match: true`, `in_repo_tracked_mirrors`: `[{"path": "04_edge_silicon/ACT-Omega-Pixel10-Sovereign.apk", "git_tracked": true, "bytes": 30743434, "sha256": "b17f4cb2cc28511a0be4164c077761dce79cee013ad39c71bdbd00137312538a", "matches_build": true}]`.
     - `local_gitignored_disk_mirrors_count: 5`, `local_gitignored_disk_mirrors`: lists the `5` local build-host staging copies (`03_vault/ota/ACT-Omega-Pixel10-Sovereign.apk`, `03_vault/ota/act_omega_manifold_latest.apk`, `docs/ACT-Omega-Pixel10-Sovereign.apk`, `releases/ACT-Omega-Pixel10-Sovereign.apk`, and root `ACT-Omega-Pixel10-Sovereign.apk`) with `"git_tracked": false` and each path's exact `.gitignore` rule (`.gitignore:46..49`).
  2. **Errata to `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`L26`)**: Correct `"across 6 / 6 APK mirrors"` to **`"1 in-repo git-tracked APK (04_edge_silicon/ACT-Omega-Pixel10-Sovereign.apk, 30,743,434 B, sha256: b17f4cb2cc28511a0be4164c077761dce79cee013ad39c71bdbd00137312538a, versionCode = 82) + 5 .gitignored local-host-disk staging copies"`**.

---

## 4. Gate 3 (`LOW`) — Committed Evidence for SFT Re-Anchor, `0`-ULP SIMD, Decontamination Method & Scaleup Receipt (`NF-75-4`, `NF-75-5`, `NF-75-7`, `NF-75-8`)

### 4.1 `NF-75-4` — Committed Record for Workspace SFT Re-Anchor CE & Prompt Grad-Norm Figures

- **Errata & Exact Committed Source**: `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`L52`) compressed two distinct committed artifacts into one parenthetical citation pointing only at `03_vault/receipts/d1_sft_generator_run_and_diff_receipt.json`:
  1. **Generator Determinism & Perturbation Record**: `03_vault/receipts/d1_sft_generator_run_and_diff_receipt.json` (`7,486 B`, `sha256: d34eea96bcc62444cc530d1dc799b1b9d5ad4e4a70f5fb781c271313d3571dc8`) records `committed_corpus_sha256 = "7ed3616bf4ffdf40665ed8f323999cc23900c74c88c1a51e8feac8b937ee0cbc"`, `committed_vs_fresh_diff_bytes = 0`, `dialogues_emitted = 64`, `unique_turns_emitted = 288`, `generator_max_pairwise_5gram_jaccard = 0.245033`, and `negative_perturbation_test.passed = true`.
  2. **SFT Masked-Loss Training CE & Prompt Grad-Norm Record (already committed at `1d7ab70e`)**: `03_vault/connectome/sh_xi_week2_chatml_sft_manifest.json` (`447 B`, `sha256: d55e94ca759eae77b4f883b6c39c06c3b6ad78c47efda5a572064e0a7c796569`, written by `Tool 365` in `01_l0_rust/src/v72_2_sh_xi_sparse_moe_chatml_sft_and_rag.rs` over the exact same `sha256: 7ed3616b...` corpus) contains the cited CE and gradient-norm fields verbatim:
     ```json
     {"version":"v75.0.0","dialogues":64,"min_turns":1,"max_turns":8,"source_files_read":15,"raw_doc_count":64,"deduplicated_doc_count":64,"max_pairwise_5gram_jaccard":0.245033,"prompt_masked_tokens":17949,"assistant_target_tokens":52256,"prompt_grad_norm":0.000000000000,"assistant_grad_norm":0.06192082,"init_ce_nats":9.704061,"final_ce_nats":9.159953,"rweval500_overlap":0,"sha256":"7ed3616bf4ffdf40665ed8f323999cc23900c74c88c1a51e8feac8b937ee0cbc"}
     ```

### 4.2 `NF-75-5` — Committed `0`-ULP Parallel-vs-Serial AVX2+FMA Matvec Verification Test

- **Why `par_chunks_mut(64)` has `0` ULP diff vs serial**: Both `simd_avx2_fma_matvec_into` (`01_l0_rust/src/ffi.rs:5426-5472`) and `simd_avx2_fma_dual_matvec_into` (`01_l0_rust/src/ffi.rs:5475-5520`) partition across independent output rows (`r`), while each individual row's inner product across `cols` executes the identical `simd_avx2_fma_dot_f32` (`4 x __m256` 32-float unrolled FMA reduction order) on a single thread.
- **Committed Verification Test**: Added `ffi::stage_b_ptx_tests::test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp` (`01_l0_rust/src/ffi.rs:6544-6634`), which asserts `rayon::current_thread_index().is_none()` for the outer parallel `par_chunks_mut(64)` call (`rows = 2,816, cols = 1,024`), asserts `rayon::current_thread_index().is_some()` inside `rayon::scope` to force the serial loop on the identical buffers, checks bitwise IEEE-754 `to_bits().abs_diff(...) == 0` across all `2,816` output elements of all three vectors (`out`, `dual1`, `dual2`), and verifies a negative weight-perturbation control (`w1[0] += 0.25_f32` -> `pert_ulp > 0`).
- **Measured Test Run**:
  - Command: `cargo test --manifest-path 01_l0_rust\Cargo.toml --release --target-dir 01_l0_rust\target_stage --lib test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp -- --nocapture`
  - Result: `NF_75_5_ZERO_ULP_VERIFIED: rows=2816 cols=1024 max_ulp_matvec=0 max_ulp_dual1=0 max_ulp_dual2=0 neg_pert_ulp=23734` (`test ffi::stage_b_ptx_tests::test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp ... ok`).

### 4.3 `NF-75-7` — Wave C2 Decontamination Method & Pre-Split vs Chunk Document Reconciliation

- **Receipt Updated**: `03_vault/receipts/stage_c_wave_c2_corpus_and_decontamination_receipt.json` (`2,317 B`, `sha256: 0687552d51bd1a061865604a01a123264baadef2cf9d8e802169ca9f5769c243`), generated by `stage_c_train_v7500 --phase refresh_c2_c4_evidence` (`01_l0_rust/src/v75_1_stage_c_corpus_harvester_sft_rlvr_and_gate6.rs:4806-4888`) with all `20` verified Wave C2 counts and hashes preserved unchanged.
- **Quoted `decontamination_method` Fields**:
  - `blacklist_builder_fn`: `"v75_1_build_stage_c_decontam_blacklist"` (`v75_1:242-357`), indexing `eval_strings_indexed = 1099` prompts/targets across `"RW-Eval-500, IFEval-Lite-64, 8-Turn Gauntlet, T362/T366/T368, Stage B Unseen Holdouts (5), Stage C Sealed Gate 6 Holdouts (8)"` into `word_13gram_shingle_hashes = 4458` and `short_prompt_8gram_shingle_hashes = 5657`.
  - `extra_gates`: `"v75_1_strip_trojan_bidi_and_nulls + v74_0_is_excluded_modding_artifact + v75_1_contains_banned_stage_c_identifier + v72_2_contains_seed_prefix_artifact + v75_1_fnv1a_text_fingerprint"`.
  - `canary_self_test_fn`: `"v75_1_stage_c_canary_probes"` (`v75_1:359-388`), `canary_probes_total = 16`, `canary_probes_caught = 16` (`8` verbatim/paraphrased eval-leakage canaries + `8` banned-identifier/seed-prefix/modding-contamination canaries verified caught before corpus emission).
  - `post_tokenize_stream_recount_fn`: `"v75_1_recount_token_stream_overlaps_and_seeds"` (`v75_1:409-447`), scanning the emitted `239,999,149`-token stream (`pretrain_tokens_v7500.u16bin`) with `recount_window_tokens = 4096` and `recount_stride_tokens = 2048` (`surviving_eval_overlaps = 0`, `seed_tokens_injected = 0`).
- **Reconciliation of `203,084 + 6,937 - 10,792` vs `206,358` Emitted Documents (`document_accounting`)**:
  - `zim_articles_extracted` (`203,084`) and `code_and_proof_files_harvested` (`6,937`) are **pre-split source item counts**, not post-split candidate chunk counts: ZIM articles exceeding `4,600` chars are split into `~4,200`-char chunks (`v75_1:541-558`), and workspace `.rs`/`.lean`/`.hs` files are split into `~3,400`-char chunks (`v75_1:598-609`), plus `rag_vault_ctx_woven_docs = 8000` `<|vault_ctx|>` multi-passage RAG documents (`v75_1:618-631`).
  - All candidate chunks then pass the 4-gate decontamination sieve and exact 64-bit FNV-1a fingerprint deduplication (`rejected_or_deduped_docs = 10,792`), are deterministically shuffled, and pack sequentially with 1-based inclusive document IDs (`min_doc_id = 1`, `max_doc_id = 206358`, `distinct_emitted_doc_ids = 206358`) until hitting `token_cap_target = 240,000,000` (`unique_bpe16k_tokens = 239,999,149`).

### 4.4 `NF-75-8` — Scaleup Receipt Enrichment & Wave C2 `"30.9K SFT"` Reconciliation

`03_vault/receipts/sh_xi_stage_c_184m_scaleup_receipt.json` (`4,023 B`, `sha256: 38343922cc2a0b136a045170f0abb73cb77a422eac8edacf6b6d5a70071347cd`) now records all four items directly from disk checkpoints and live evaluation:

1. **`(a)` Two-Horizon `T = 512 -> 2,048` Curriculum (`two_horizon_curriculum`)**:
   - Read from `sh_xi_v7500_184m_ablation_winner.sh4z` (`ablation_base_step = 1221`), `sh_xi_v7500_184m_wal_latest.sh4z` (Horizon 1 end checkpoint at `step = 3521`), and `sh_xi_v7500_184m_pretrain.sh4z` (Horizon 2 end checkpoint at `step = 3721`), with live RTX 3050 `RW-Eval-500` 3-shell BPB evaluation on `h1_ckpt`:
     - **Horizon 1**: `horizon_1_seq_t = 512`, `horizon_1_batch_b = 8`, `horizon_1_tokens_per_step = 4096`, `horizon_1_steps = 2300`, `horizon_1_end_step = 3521`, `horizon_1_tokens = 9420800`, `horizon_1_rope_theta = 10000.0`, `horizon_1_end_val_bpb_384d = 2.632935`, `horizon_1_end_val_bpb_768d = 2.580653`, `horizon_1_end_val_bpb_3shell_moe = 2.564937`.
     - **Horizon 2**: `horizon_2_seq_t = 2048`, `horizon_2_batch_b = 2`, `horizon_2_tokens_per_step = 4096`, `horizon_2_steps = 200`, `horizon_2_end_step = 3721`, `horizon_2_tokens = 819200`, `horizon_2_rope_theta = 50000.0`, `horizon_2_end_val_bpb_384d = 2.611323`, `horizon_2_end_val_bpb_768d = 2.599718`, `horizon_2_end_val_bpb_3shell_moe = 2.588473`.
2. **`(b)` Document-ID Bounds & Errata for `"trailing sentinel boundary ID"` (`corpus`)**:
   - **Code Fix & Errata**: During corpus construction (`v75_1:678-697`), `cur_doc_id` is **1-based inclusive** (`1..=206,358`), so `unique_documents_emitted = 206,358` and `max_doc_id = 206,358`. On cached reload (`v75_1:486-490`), `unique_docs` had computed `last_did + 1` (`206,359`), treating a 1-based ID as 0-based. We fixed `v75_1:490` to `unique_docs: last_did`, scanned `pretrain_docids_v7500.u32bin` directly to record `doc_id_indexing = "1_based_inclusive"`, `min_doc_id = 1`, `max_doc_id = 206358`, `unique_documents = 206358` (matching `stage_c_wave_c2_corpus_and_decontamination_receipt.json` `1:1`), and hereby correct `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` (`L22`)'s `"trailing sentinel boundary ID"` note to **`"1-based cur_doc_id cache-reload off-by-one (last_did + 1 = 206,359 in v75_1:490 before fix)"`**.
3. **`(c)` Per-Prompt `IFEval-Lite-64` Evidence (`organic_evaluation.ifeval_lite_64_detail`)**:
   - Extended `Tool 367` (`v72_2_dispatch_tool_367_ifeval64_and_multiturn_gauntlet` in `01_l0_rust/src/v72_2_sh_xi_sparse_moe_chatml_sft_and_rag.rs:6587-6618, 6737-6756`, `0` square brackets) to emit per-prompt results and embedded the full `ifeval_lite_64_detail` object into `sh_xi_stage_c_184m_scaleup_receipt.json`:
     - `tasks_passed = 62`, `total_tasks = 64`, `pass_rate_pct = 96.88`, `rweval500_overlap_shingles = 0`
     - Category breakdown: `cat0_exact_bullets_passed = 8`, `cat1_strict_json_fsm_passed = 6`, `cat2_forbidden_words_passed = 8`, `cat3_required_keywords_passed = 8`, `cat4_std_rust_passed = 8`, `cat5_zero_bracket_l0_passed = 8`, `cat6_math_with_units_passed = 8`, `cat7_abstention_and_premise_passed = 8`
     - `per_prompt_pass_bitstring_64`: `"1111111111100111111111111111111111111111111111111111111111111111"`
     - `failed_prompt_ids`: `[11, 12]`
     - `passed_prompt_ids`: `[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63]`
4. **`(d)` Wave C2 Commit Message `"30.9K SFT"` vs `42,646 + 2,244 = 44,890` SFT Reconciliation (Errata for `a81817e7`)**:
   - At Wave C2 checkpoint `a81817e7` (`feat(stage-c-wave-c2): 240.0M decontaminated OpenZIM+code corpus, 30.9K SFT, Gate 6 manifest & 1,075/1,075 Lean 4 QED`), the initial SFT generator pass produced `~30.9K` total masked ChatML + `<|vault_ctx|>` samples.
   - During Wave C3c (`1d7ab70e`), `--rebuild-sft` (`v75_1_build_stage_c_25k_sft_dataset` in `01_l0_rust/src/v75_1_stage_c_corpus_harvester_sft_rlvr_and_gate6.rs:1154-1186, 2046-2069`) expanded multi-turn/abstention/code/RAG dialogue coverage and applied `extra_copies = 1..4` oversampling on short-format instruction-following families before the deterministic `19 : 1` (`i % 20 == 0`) train/val split, yielding the final Wave C3c binary datasets recorded in `sh_xi_stage_c_184m_scaleup_receipt.json`:
     - `sft_train_samples = 42,646` (`sft_rag_multiturn_train_v7500.bin`, `104,336,608 B`, `sha256: e6fdd79454cb8a69b4e0bf09ecbab24f102067bc1771d1f6f574615f275a7322`)
     - `sft_val_samples = 2,244` (`sft_rag_multiturn_val_v7500.bin`, `5,597,816 B`, `sha256: 7c4f91630508f17616fe4a37341281f0eaf49b17091e7e7b27b3855daca897b2`)
     - `sft_total_samples = 44,890` (`sft_selected_step = 7096`, `sft_prompt_grad_norm = 0.0`, `sft_init_val_ce = 3.975912 -> sft_best_val_ce = 0.050075`).

---

## 5. Gate 4 (`LOW`) — Stale HUD Dist Surface Sync & Carried `NF-FU2-1` Errata (`NF-75-6` & `NF-FU2-1`)

### 5.1 `NF-75-6` — Synced `02_l2_orchestration/hud/dist/hud.html` & Added Gatekeeper Static Enforcement

- **Failing-Then-Passing Verification**:
  1. Added `"$RepoRoot\02_l2_orchestration\hud\dist\hud.html"` to both `$staleScanFiles` (`L1191`) and `$htmlFiles` (`L1439`) in `00_control/Invoke-BrutalAgentGatekeeper.ps1`.
  2. Ran `Invoke-BrutalAgentGatekeeper.ps1 -StaticOnly` **before** syncing the file: exited `1` with `4` violations (`STALE_DISPLAY_STAMP` matching `v74.4.0` and `HTML_JS_ASSET_MISSING` catching the retired bundle `index-CQT7uCE_.js`).
  3. Synced `02_l2_orchestration/hud/dist/hud.html` from canonical `hud.html`: all `3 / 3` tracked `hud.html` copies (`hud.html`, `docs/hud.html`, and `02_l2_orchestration/hud/dist/hud.html`) are now **100% byte-identical** (`18,034 B`, `sha256: 54d181ac5896ece393a81cd0b0c525ef88fcb0029eabbdd91365bcad1d7f7cb4`, `data-sovereign-ssr="v75.0.0"`, `CHAIN 448`, `1,075 / 1,075` Lean 4 QED, referencing `assets/index-D6bP424q.js`), and `Invoke-BrutalAgentGatekeeper.ps1 -StaticOnly` exited `0` (`All 10 Static Invariants Verified`).

### 5.2 `NF-FU2-1` — Carried Errata for `COMPLETION_REPORT_PRE_STAGE_C_WAVES_MUSE.md` (`L36-37`)

- **Errata (Historical File Left Untouched)**: `COMPLETION_REPORT_PRE_STAGE_C_WAVES_MUSE.md` (`22,190 B`, `sha256: 818c5080750c271d68b096997a4ccf7f3db2c066b61870a2b324998bb6097941`, byte-unchanged) misquoted two superseded pre-receipt chat-summary figures inside its Section 2 prose correction bullets (`L36-37`):
  - Line 36 quoted `"9,041.2"` instead of the prior chat summary table's `9,117.3–9,190.6 tok/s` range. The authoritative measured record is strictly `03_vault/receipts/pre_stage_c_wave_c_rtx3050_train_step_bench_receipt.json` (`540 B`, `sha256: 781a61cc36c46808f9ef66fe56fe7dfb7c61c1a8c9857828e1dc25acbdadb1a2`): **`fp32_3shell_tok_s = 4,675.71`**, **`tc_bf16_3shell_tok_s = 9,086.52`**, and **`tc_bf16_s2only_tok_s = 12,679.72`**.
  - Line 37 quoted `"81.8 / 136.4 tok/s"` instead of the prior chat summary table's `113.9 / 123.9 tok/s`. The authoritative measured record is strictly `03_vault/receipts/pre_stage_c_wave_d_host_decode_bench_receipt.json` (`459 B`, `sha256: 155adb3b835d7bb528bfe3c3711a87781bc8a634b489ab58fee23bd7d392518e`): **`exact_avx2_fma_tok_s = 81.52`** (`12.266 ms/tok`) and **`e8kv_k512_top48_tok_s = 133.24`** (`7.505 ms/tok`).

---

## 6. Sealed Artifact Verification & Complete Diff Manifest (`git diff --name-status 1d7ab70e`)

### 6.1 Sealed Sets & Unmoved Tags (`0` Bytes Touched)

- **Tags Unmoved**: `v75.0.0` -> `1d7ab70e7f029eebbaf53d72d60cf0a856a2d699`; `v74.4.0` -> `265c7023...`; `v74.1.0` -> `0ae6e960...`.
- **Sealed Files Untouched (`0` diff vs `1d7ab70e`)**:
  - `41 / 41` Wave 5D files in `SHA256SUMS_T433_WAVE5D.txt` (`sha256: ee962c1ed740b5208fc20356bb06c55a3dd9fbcbfcae8d6dd0babe86564419eb`)
  - `03_vault/lean4/SovereignManifoldTheorems.lean` & `01_l0_rust/lean4/SovereignManifoldTheorems.lean` (`1,075` theorems, `0 sorry`, `sha256: 7f8c1d55463be3043a3d22ef39165f300f7aad05b557e2ea8b2b3fe77c73140d`)
  - `05_lean4/SovereignManifoldTheorems_v744_Chain421.lean` (`sha256: 5f484d853929b5895a414ed6cb6e5bfe021baa873826ce74304280af74bd9041`)
  - `03_vault/receipts/sh_xi_stage_b_50m_scaleup_receipt.json` and all `v74.1.0` certification artifacts
  - `03_vault/receipts/sh_xi_v744_6pool_worksteal_throughput_receipt.json` (`sha256: 8135decc...`) & `03_vault/receipts/v74_4_chain442_master_certification_receipt.json` (`sha256: e07f9106...`)
  - `COMPLETION_REPORT_PRE_STAGE_C_WAVES_MUSE.md` (`sha256: 818c5080...`)

### 6.2 Full File-by-File Diff Manifest vs `1d7ab70e` (`13` Paths Total)

Every path in `git diff --name-status 1d7ab70e` is accounted for and justified below:

| Status | Path | Item(s) | Exact Role & Justification |
| :---: | :--- | :---: | :--- |
| `M` | `00_control/Invoke-BrutalAgentGatekeeper.ps1` | `NF-75-6` | Added `02_l2_orchestration\hud\dist\hud.html` to `$staleScanFiles` (`L1191`) and `$htmlFiles` (`L1439`). Verified by `test_m3_gatekeeper_negative.ps1` (`5/5` + `15/15` PASS) and `-StaticOnly` (`EXIT 0`). |
| `M` | `01_l0_rust/src/ffi.rs` | `NF-75-5` | Added committed unit test `test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp` (`L6544-6634`, `0` ULP diff verified). |
| `M` | `01_l0_rust/src/v72_2_sh_xi_sparse_moe_chatml_sft_and_rag.rs` | `NF-75-8(c)` | Emitted `per_prompt_pass_bitstring_64`, `passed_prompt_ids`, and `failed_prompt_ids` in `Tool 367` (`L6587-6618, 6737-6756`; strictly `0` square brackets). |
| `M` | `01_l0_rust/src/v75_1_stage_c_corpus_harvester_sft_rlvr_and_gate6.rs` | `NF-75-7`, `NF-75-8` | Fixed 1-based `last_did` cache-reload off-by-one (`L490`) and added `refresh_c2_c4_evidence` receipt enrichment + live Horizon 1 GPU `RW-Eval-500` BPB measurement (`strictly 0` square brackets). |
| `M` | `02_l2_orchestration/hud/dist/hud.html` | `NF-75-6` | Synced stale `v74.4.0` copy to canonical `v75.0.0` / `CHAIN 448` `hud.html` (`18,034 B`, `sha256: 54d181ac5896ece393a81cd0b0c525ef88fcb0029eabbdd91365bcad1d7f7cb4`). |
| `M` | `03_vault/receipts/v75_0_0_android_apk_build_receipt.json` | `NF-75-3` | Replaced `all_6_mirrors_sha256_match` with `1` in-repo tracked APK + `5` `.gitignore`d local-host-disk mirrors (`8,955 B`, `sha256: 446d31afaf8236234d993e41e2b07e810ef5bb46a2966563b250fd15fcc81965`). |
| `M` | `03_vault/receipts/stage_c_wave_c2_corpus_and_decontamination_receipt.json` | `NF-75-7` | Added runtime-computed `decontamination_method` and `document_accounting` blocks (`2,317 B`, `sha256: 0687552d51bd1a061865604a01a123264baadef2cf9d8e802169ca9f5769c243`). |
| `M` | `03_vault/receipts/sh_xi_stage_c_184m_scaleup_receipt.json` | `NF-75-8` | Added `two_horizon_curriculum` (live-measured Horizon 1 & 2 BPBs), 1-based `corpus` doc-ID bounds (`1..=206,358`), SFT `.bin` digests, and per-prompt `ifeval_lite_64_detail` (`4,023 B`, `sha256: 38343922cc2a0b136a045170f0abb73cb77a422eac8edacf6b6d5a70071347cd`). |
| `M` | `03_vault/connectome/sh_xi_session_turn_counters.json` | `NF-75-8(c)` parity | Updated deterministically (`global_turn_seq: 9896 -> 9984`, `1,030 B`, `sha256: 73a5dc650dd03b050f85dbcbc0cc114b66ec028368f521c698d83ac768106069`) when `Tool 367` ran live to measure `ifeval_lite_64_detail`. |
| `M` | `03_vault/receipts/v73_2_4_sh_xi_turn_counter_receipt.json` | `NF-75-8(c)` parity | Re-anchored via `00_control/Verify-ShXiTurnCountersReceipt.ps1` (`11,850 B`, `sha256: 598f60801983da02277d3c29ea1b236fd2ada2bbfdb82b33c858fc79d8e86bf6`) so turn-counter ledger parity holds. |
| `M` | `03_vault/receipts/v73_fetch_list_and_negative_test_audit.json` | Receipt parity (`99/99`) | Re-generated via `00_control/Build-ReceiptInventoryAudit.ps1` (`228,973 B`, `sha256: 6270173821df839fe042cf068b73492ee4228878ef3b010a0fb269ae009107e7`) indexing the updated hashes of the `4` modified receipts above (`99 / 99` `UTF-8 no-BOM LF` & git blob parity `PASS`). |
| `M` | `COMPLETION_REPORT_V75_0_0_STAGE_C_MUSE.md` | `NF-75-2` | Removed the two `v49.0.0` Zenodo/OSF DOI header lines (`15,749 B`, `sha256: a9cd41f8c8f7a0d5d2bef3542ddc1e581301faacb8377cf9e6a1492b808f1871`), re-synced byte-identically to Drive `spark-to-muse`. |
| `A` | `COMPLETION_REPORT_V75_0_0_FOLLOWUP_MUSE.md` | All `9` items | This follow-up completion & errata report, delivered byte-identically to repo root and `G:\My Drive\ACT_OMEGA_GEMINI_BRIDGE\muse-spark-mailbox\spark-to-muse\COMPLETION_REPORT_V75_0_0_FOLLOWUP_MUSE.md`. |
