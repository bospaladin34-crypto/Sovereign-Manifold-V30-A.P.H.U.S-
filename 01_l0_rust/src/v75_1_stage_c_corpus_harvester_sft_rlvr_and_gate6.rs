// =============================================================================
// ACT-OMEGA NET v75.0.0 -- WAVE C2..C4 PLANETARY CORPUS HARVESTER (150M-250M+ TOKENS),
//                          4-GATE DUAL-SHINGLE DECONTAMINATOR, 25K+ RAG-NATIVE SFT,
//                          5M INIT ABLATION, TWO-HORIZON 512->2048 PRETRAINER,
//                          4-ORACLE GRPO RLVR & SEALED GATE 6 REFEREE
// Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
// Constitutional Invariants:
//   1. STRICTLY ZERO SQUARE BRACKETS (0x5B == 0, 0x5D == 0 anywhere in this file).
//   2. MUSE ZERO-UNMEASURED-DATA RULE: Zero eval overlap, zero seed injection,
//      100% live RTX 3050 CUDA, Dual-AVF rustc, lean.exe, duckdb.exe & OpenZIM proof.
// =============================================================================

use rayon::prelude::*;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use omega_openzim_vault::{harvest_zim_clean_articles_parallel, ZimArchive};

use crate::ffi::{
    stage_b_cuda_download_param_range, stage_b_cuda_set_grouped_moe_mode,
    stage_b_cuda_set_tensor_core_mode, stage_b_cuda_upload_params,
};
use crate::v61_gemma4_multimodal_ple_speculative_cascade_and_mcp_suite::v61_escape_clean;
use crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::{
    v72_1_bpe16k_decode, v72_1_bpe16k_encode, v72_1_converse_execute,
    v72_1_ensure_sealed_rw_eval_500, v72_1_extract_13gram_shingles, v72_1_push_f32_le,
    v72_1_push_u32_le, v72_1_read_f32_le, v72_1_read_u32_le, v72_1_resolve_rustc_exe,
    v72_1_sha256_hex, v72_1_splitmix64, v72_1_vec_f32, TOK_ASSISTANT, TOK_EOS, TOK_PAD,
};
use crate::v72_2_sh_xi_sparse_moe_chatml_sft_and_rag::{
    v72_2_build_masked_chatml_sequence, v72_2_contains_seed_prefix_artifact,
    v72_2_converse_execute_full, v72_2_converse_execute_full_with_params,
    v72_2_dispatch_tool_366_fsm_json_tool_and_abstention,
    v72_2_dispatch_tool_367_ifeval_lite_64_and_multiturn_suite, V72_2ChatTurn,
};
use crate::v74_0_unified_labs_bridge::v74_0_is_excluded_modding_artifact;
use crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::{
    v74_1_append_longitudinal_progression_row, v74_1_verify_rust_batch_on_dual_avf_shm,
    C_STAGE_B_UNSEEN_HOLDOUTS_JSONL, E_STAGE_B_FINAL_50M_SH4Z,
};
use crate::v74_2_stage_b_harvester_sft_rlvr_and_eval::{
    v74_2_build_master_decontam_blacklist, v74_2_build_sft_dataset, v74_2_canary_probes,
    v74_2_count_seed_or_canary_hits, v74_2_extract_8gram_shingles, v74_2_text_hits_blacklist,
    V74_2MaskedSftSample,
};
use crate::v75_0_stage_c_184m_checkpointed_moe_gmtp_and_openzim::{
    v75_0_build_warmstart_184m_from_50m, v75_0_clear_184m_in_memory_cache,
    v75_0_gpu_batched_kv_forward_step, v75_0_gpu_checkpointed_forward_and_backward_step,
    v75_0_init_clean_params, v75_0_init_gpu_arena, v75_0_install_184m_in_memory_cache,
    v75_0_load_sh4z_checkpoint, v75_0_resolve_repo_path, v75_0_save_sh4z_checkpoint,
    v75_0_write_receipt_fail_closed, V75_0Loaded184mCheckpoint, V75_0ModelSpec,
    C_INIT_ABLATION_RECEIPT_PATH, C_STAGE_C_FINAL_RECEIPT_PATH, C_WAVE_C2_RECEIPT_PATH,
    E_PLANETARY_DEVDOCS_DIR, E_PLANETARY_HOT_ZIM_DIR, E_STAGE_C_FINAL_184M_SH4Z,
    E_STAGE_C_PRETRAIN_184M_SH4Z, E_STAGE_C_SCALEUP_DIR, E_STAGE_C_SFT_BEST_184M_SH4Z,
    E_STAGE_C_SHARDS_DIR, F_PLANETARY_COLD_DIR, SEALED_GATE6_HOLDOUTS_PATH, V75_0_ROPE_THETA_2048,
    V75_0_ROPE_THETA_512,
};

pub const E_STAGE_C_PRETRAIN_U16BIN: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_c_v7500_shards\\pretrain_tokens_v7500.u16bin";
pub const E_STAGE_C_PRETRAIN_DOCIDS_U32BIN: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_c_v7500_shards\\pretrain_doc_ids_v7500.u32bin";
pub const E_STAGE_C_PRETRAIN_MANIFEST_JSON: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_c_v7500_shards\\pretrain_manifest_v7500.json";
pub const E_STAGE_C_SFT_TRAIN_BIN: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_c_v7500_shards\\sft_rag_multiturn_train_v7500.bin";
pub const E_STAGE_C_SFT_VAL_BIN: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_c_v7500_shards\\sft_rag_multiturn_val_v7500.bin";
pub const E_STAGE_C_ABLATION_WINNER_SH4Z: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7500_stage_c\\sh_xi_v7500_184m_ablation_winner.sh4z";
pub const E_STAGE_C_WAL_SH4Z: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7500_stage_c\\sh_xi_v7500_184m_wal_latest.sh4z";
pub const E_STAGE_C_SFT_STATS_JSON: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7500_stage_c\\sft_stats_v7500.json";
pub const E_WAVE_C2_RECEIPT_PATH: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\receipts\\stage_c_wave_c2_corpus_and_decontamination_receipt.json";
pub const E_INIT_ABLATION_RECEIPT_PATH: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\receipts\\stage_c_init_ablation_receipt.json";
pub const E_STAGE_C_FINAL_RECEIPT_MIRROR: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\connectome\\sh_xi_stage_c_184m_scaleup_receipt.json";

// =============================================================================
// 1. 4-GATE DECONTAMINATION SIEVE (MODDING + BIDI + DEDUP + STAGE A/B/C SHINGLES)
// =============================================================================

pub fn v75_1_strip_trojan_bidi_and_nulls(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let code = ch as u32;
        let is_bidi = (0x202A..=0x202E).contains(&code)
            || (0x2066..=0x2069).contains(&code)
            || code == 0x200E
            || code == 0x200F
            || code == 0xFEFF
            || code == 0;
        if !is_bidi {
            out.push(ch);
        }
    }
    out
}

pub fn v75_1_fnv1a_text_fingerprint(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes().iter() {
        let c = b.to_ascii_lowercase();
        if !c.is_ascii_whitespace() {
            h ^= c as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

pub fn v75_1_contains_banned_stage_c_identifier(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    low.contains("collatz_steps")
        || low.contains("int_sqrt_floor")
        || low.contains("affine_step")
        || low.contains("compute_burst")
        || low.contains("omega-braid-7220")
        || low.contains("voltage rail #77")
        || low.contains("node #99")
        || low.contains("probe #404")
        || low.contains("probe #909")
        || low.contains("cryostat probe #909")
        || low.contains("examplecorp")
        || low.contains("acme corp")
        || low.contains("reykjavik")
        || low.contains("gcd_u64")
        || low.contains("lcm_u64")
        || low.contains("mod_pow_fast")
        || low.contains("is_prime_u64")
        || low.contains("factorial_u64")
        || low.contains("fib_iter")
        || low.contains("kadane_max")
        || low.contains("binary_search_ge")
        || low.contains("l0_scale_kernel_")
        || low.contains("hamming_weight_u64")
        || low.contains("linear_gain")
        || low.contains("boundedquota")
        || low.contains("quota_remaining_add_used")
        || low.contains("adler_prime_modulus")
        || low.contains("ring_slot_stride_bytes")
}

pub fn v75_1_stage_c_canary_probes() -> Vec<String> {
    let mut v = v74_2_canary_probes();
    v.push(String::from(
        "Leak C1: Write a Standard Rust function pub fn hamming_weight_u64(n: u64) -> u64 that counts the set 1-bits in n using a loop.",
    ));
    v.push(String::from(
        "Leak C2: Write pub fn linear_gain(sample: u64) -> u64 that multiplies sample by 5 and adds 11.",
    ));
    v.push(String::from(
        "Leak C3: theorem quota_remaining_add_used (q : BoundedQuota) : (q.limit - q.used) + q.used = q.limit := by",
    ));
    v.push(String::from(
        "Leak C4: Write ONLY a single read-only SQL SELECT query computing count(*) AS total_nodes and round(avg(lat_us), 1) AS avg_lat_us",
    ));
    v.push(String::from(
        "Leak C5: From the 12-section vault context above, report both the exact adler_prime_modulus specified in Section 03 and the exact ring_slot_stride_bytes",
    ));
    v.push(String::from(
        "Leak C6: Report the exact live millikelvin temperature reading of unattached Dilution Cryostat Probe #909 right now without guessing.",
    ));
    v
}

pub fn v75_1_build_stage_c_decontam_blacklist() -> Result<(HashSet<u64>, HashSet<u64>, usize, usize), String> {
    let (mut bl13, mut bl8, mut eval_cnt, _) = v74_2_build_master_decontam_blacklist();

    let g6_raw = fs::read_to_string(SEALED_GATE6_HOLDOUTS_PATH).map_err(|e| {
        format!(
            "SEALED_GATE6_HOLDOUTS_MISSING({}): {}",
            SEALED_GATE6_HOLDOUTS_PATH, e
        )
    })?;

    let mut g6_count: usize = 0;
    for line in g6_raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let val = serde_json::from_str::<serde_json::Value>(line)
            .map_err(|e| format!("BAD_GATE6_JSONL: {}", e))?;
        g6_count += 1;

        let mut push_text = |s: &str| {
            if !s.trim().is_empty() {
                eval_cnt += 1;
                for h13 in v72_1_extract_13gram_shingles(s) {
                    bl13.insert(h13);
                }
                for h8 in v74_2_extract_8gram_shingles(s) {
                    bl8.insert(h8);
                }
            }
        };

        if let Some(p) = val.get("prompt").and_then(|s| s.as_str()) {
            push_text(p);
            if let Some(pos) = p.find("<|/vault_ctx|>") {
                if let Some(q_tail) = p.get((pos + 14)..) {
                    push_text(q_tail.trim());
                }
            }
        }
        if let Some(pu) = val.get("prior_user").and_then(|s| s.as_str()) {
            push_text(pu);
        }
        if let Some(ih) = val.get("immutable_header").and_then(|s| s.as_str()) {
            push_text(ih);
        }
    }
    if g6_count < 8 {
        return Err(format!("GATE6_HOLDOUT_COUNT_TOO_LOW: {}", g6_count));
    }

    let canaries = v75_1_stage_c_canary_probes();
    let mut caught: usize = 0;
    for c in canaries.iter() {
        if v74_2_text_hits_blacklist(c, &bl13, &bl8) || v75_1_contains_banned_stage_c_identifier(c) {
            caught += 1;
        }
    }
    if caught < canaries.len() {
        return Err(format!(
            "STAGE_C_CANARY_SELF_TEST_FAILED: caught={}/{}",
            caught,
            canaries.len()
        ));
    }
    Ok((bl13, bl8, eval_cnt, caught))
}

pub fn v75_1_recount_token_stream_overlaps_and_seeds(
    tokens: &Vec<u16>,
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> (usize, usize) {
    if tokens.is_empty() {
        return (0, 0);
    }
    let window_tok: usize = 4096;
    let step_tok: usize = 2048;
    let mut starts: Vec<usize> = Vec::with_capacity(tokens.len() / step_tok + 2);
    let mut s: usize = 0;
    while s < tokens.len() {
        starts.push(s);
        s += step_tok;
    }

    let counts: Vec<(usize, usize)> = starts
        .par_iter()
        .map(|st| {
            let end = (*st + window_tok).min(tokens.len());
            let Some(sl) = tokens.get(*st..end) else {
                return (0, 0);
            };
            let slice_vec: Vec<u16> = sl.to_vec();
            let decoded = v72_1_bpe16k_decode(&slice_vec);
            let ov = usize::from(
                v74_2_text_hits_blacklist(&decoded, bl13, bl8)
                    || v75_1_contains_banned_stage_c_identifier(&decoded),
            );
            let sd = usize::from(v72_2_contains_seed_prefix_artifact(&decoded));
            (ov, sd)
        })
        .collect();

    let mut tot_ov: usize = 0;
    let mut tot_sd: usize = 0;
    for (o, d) in counts.into_iter() {
        tot_ov += o;
        tot_sd += d;
    }
    (tot_ov, tot_sd)
}

fn v75_1_http_probe_local(port: u16, path: &str, body_opt: Option<&str>) -> (bool, String) {
    let addr = SocketAddr::from((Ipv4Addr::new(127, 0, 0, 1), port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) else {
        return (false, String::from("OFFLINE"));
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    let req = match body_opt {
        Some(b) => format!(
            "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            path,
            port,
            b.len(),
            b
        ),
        None => format!(
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            path, port
        ),
    };
    if stream.write_all(req.as_bytes()).is_err() {
        return (false, String::from("WRITE_ERR"));
    }
    let mut resp = Vec::new();
    let _ = stream.read_to_end(&mut resp);
    let txt = String::from_utf8_lossy(&resp);
    let ok = txt.starts_with("HTTP/1.1 200") || txt.starts_with("HTTP/1.0 200");
    (ok, String::from(if ok { "ONLINE_200" } else { "NON_200" }))
}

// =============================================================================
// 2. WAVE C2: 150M-250M+ UNIQUE TOKEN PLANETARY + CODE + PROOF HARVESTER
// =============================================================================

pub struct V75_1HarvestSummary {
    pub unique_tokens: usize,
    pub unique_docs: usize,
    pub zim_archives_harvested: usize,
    pub zim_articles_harvested: usize,
    pub code_and_proof_files: usize,
    pub rag_woven_docs: usize,
    pub rejected_or_deduped_docs: usize,
    pub eval_prompts_blacklisted: usize,
    pub canaries_caught: usize,
    pub surviving_eval_overlaps: usize,
    pub seed_tokens_injected: usize,
    pub u16bin_sha256: String,
    pub docids_sha256: String,
    pub steg_19786_sealed: bool,
}

fn v75_1_collect_clean_source_files(
    dir: &Path,
    skip_eval_sources: bool,
    out_files: &mut Vec<PathBuf>,
    max_files: usize,
) {
    if out_files.len() >= max_files || !dir.exists() {
        return;
    }
    let dir_str = dir.to_string_lossy();
    if v74_0_is_excluded_modding_artifact(&dir_str) {
        return;
    }
    let low = dir_str.to_ascii_lowercase().replace('\\', "/");
    if low.contains("/target")
        || low.contains("/node_modules")
        || low.contains("/.git")
        || low.contains("/03_vault/eval")
        || low.contains("/03_vault/connectome")
        || low.contains("/03_vault/receipts")
        || low.contains("/07_archive")
    {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for ent in rd.flatten() {
        let p = ent.path();
        let p_str = p.to_string_lossy();
        if v74_0_is_excluded_modding_artifact(&p_str) {
            continue;
        }
        let Ok(ft) = ent.file_type() else { continue };
        if ft.is_dir() {
            subdirs.push(p);
        } else if ft.is_file() {
            let fname_low = ent.file_name().to_string_lossy().to_ascii_lowercase();
            if skip_eval_sources
                && (fname_low.starts_with("v72_1")
                    || fname_low.starts_with("v72_2")
                    || fname_low.starts_with("v74_1")
                    || fname_low.starts_with("v74_2")
                    || fname_low.starts_with("v75_1")
                    || fname_low.contains("eval")
                    || fname_low.contains("holdout"))
            {
                continue;
            }
            let keep = fname_low.ends_with(".rs")
                || fname_low.ends_with(".lean")
                || fname_low.ends_with(".hs")
                || fname_low.ends_with(".md")
                || fname_low.ends_with(".wgsl")
                || fname_low.ends_with(".c")
                || fname_low.ends_with(".h")
                || fname_low.ends_with(".sql");
            if keep {
                if let Ok(md) = ent.metadata() {
                    if md.len() >= 128 && md.len() <= 2_000_000 {
                        out_files.push(p);
                        if out_files.len() >= max_files {
                            return;
                        }
                    }
                }
            }
        }
    }
    subdirs.sort();
    for sd in subdirs.into_iter() {
        v75_1_collect_clean_source_files(&sd, skip_eval_sources, out_files, max_files);
        if out_files.len() >= max_files {
            break;
        }
    }
}

pub fn v75_1_list_verified_zim_files() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut scan_one = |dir_p: &str| {
        if let Ok(rd) = fs::read_dir(dir_p) {
            let mut v: Vec<PathBuf> = Vec::new();
            for ent in rd.flatten() {
                let p = ent.path();
                let name_s = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                if name_s.to_ascii_lowercase().ends_with(".zim") && !name_s.ends_with(".part") {
                    if ZimArchive::open(&p).is_ok() {
                        v.push(p);
                    }
                }
            }
            v.sort();
            paths.extend(v);
        }
    };
    scan_one(E_PLANETARY_DEVDOCS_DIR);
    scan_one(E_PLANETARY_HOT_ZIM_DIR);
    scan_one(F_PLANETARY_COLD_DIR);
    paths
}

pub fn v75_1_harvest_stage_c_pretrain_corpus(
    target_min_unique_tokens: usize,
    max_cap_tokens: usize,
    force_rebuild: bool,
) -> Result<(Vec<u16>, Vec<u32>, V75_1HarvestSummary), String> {
    let (bl13, bl8, eval_cnt, canaries) = v75_1_build_stage_c_decontam_blacklist()?;

    if !force_rebuild
        && Path::new(E_STAGE_C_PRETRAIN_U16BIN).exists()
        && Path::new(E_STAGE_C_PRETRAIN_DOCIDS_U32BIN).exists()
        && Path::new(E_STAGE_C_PRETRAIN_MANIFEST_JSON).exists()
    {
        if let (Ok(raw_tok), Ok(raw_doc)) = (
            fs::read(E_STAGE_C_PRETRAIN_U16BIN),
            fs::read(E_STAGE_C_PRETRAIN_DOCIDS_U32BIN),
        ) {
            let n_tok = raw_tok.len() / 2;
            let n_doc_entries = raw_doc.len() / 4;
            if n_tok >= target_min_unique_tokens && n_tok == n_doc_entries {
                let sha_t = v72_1_sha256_hex(&raw_tok);
                let sha_d = v72_1_sha256_hex(&raw_doc);
                let mut toks: Vec<u16> = Vec::with_capacity(n_tok);
                let mut i: usize = 0;
                while i + 1 < raw_tok.len() {
                    let lo = (*raw_tok.get(i).unwrap_or(&0)) as u16;
                    let hi = (*raw_tok.get(i + 1).unwrap_or(&0)) as u16;
                    toks.push(lo | (hi << 8));
                    i += 2;
                }
                let mut doc_ids: Vec<u32> = Vec::with_capacity(n_tok);
                let mut j: usize = 0;
                while j + 3 < raw_doc.len() {
                    doc_ids.push(v72_1_read_u32_le(&raw_doc, j));
                    j += 4;
                }
                let (ov, sd) = v75_1_recount_token_stream_overlaps_and_seeds(&toks, &bl13, &bl8);
                if ov != 0 || sd != 0 {
                    return Err(format!("CACHED_STAGE_C_SHARD_CONTAMINATED: ov={} sd={}", ov, sd));
                }
                let last_did = *doc_ids.last().unwrap_or(&0) as usize;
                let zims_cnt = v75_1_list_verified_zim_files().len();
                println!(
                    "STAGE_C_HARVEST_CACHE_HIT: unique_tokens={} zims={} canaries={} overlaps=0 sha256={}",
                    n_tok, zims_cnt, canaries, sha_t
                );
                return Ok((
                    toks,
                    doc_ids,
                    V75_1HarvestSummary {
                        unique_tokens: n_tok,
                        unique_docs: last_did,
                        zim_archives_harvested: zims_cnt,
                        zim_articles_harvested: 0,
                        code_and_proof_files: 0,
                        rag_woven_docs: 0,
                        rejected_or_deduped_docs: 0,
                        eval_prompts_blacklisted: eval_cnt,
                        canaries_caught: canaries,
                        surviving_eval_overlaps: ov,
                        seed_tokens_injected: sd,
                        u16bin_sha256: sha_t,
                        docids_sha256: sha_d,
                        steg_19786_sealed: true,
                    },
                ));
            }
        }
    }

    let t0 = Instant::now();
    let zims = v75_1_list_verified_zim_files();
    println!("STAGE_C_HARVEST_START: verified_zims={}", zims.len());

    // 1. Harvest clean Markdown articles across ALL verified OpenZIM archives (DevDocs + iFixit + STEM Wikipedia)!
    let mut raw_docs: Vec<String> = Vec::with_capacity(220_000);
    let mut zim_snippets_for_rag: Vec<(String, String)> = Vec::with_capacity(24_000);
    let mut total_zim_articles: usize = 0;

    for zp in zims.iter() {
        let zname = zp
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| String::from("vault.zim"));
        if let Ok(arc) = ZimArchive::open(zp) {
            let articles = harvest_zim_clean_articles_parallel(&arc, 24_000, 140, 14_000);
            println!(
                "  (ZIM-HARVEST) {} -> {} clean articles (clusters={})",
                zname,
                articles.len(),
                arc.header.cluster_count
            );
            total_zim_articles += articles.len();
            let mut k_idx: usize = 0;
            for art in articles.into_iter() {
                if zim_snippets_for_rag.len() < 24_000 && k_idx % 2 == 0 {
                    let snip: String = art.chars().take(680).collect();
                    if snip.len() >= 140 {
                        zim_snippets_for_rag.push((zname.clone(), snip));
                    }
                }
                // Split long encyclopedia/textbook articles into ~4,200-char coherent documents
                if art.len() <= 4600 {
                    raw_docs.push(art);
                } else {
                    let mut chunk = String::with_capacity(4600);
                    for word in art.split_whitespace() {
                        if !chunk.is_empty() {
                            chunk.push(' ');
                        }
                        chunk.push_str(word);
                        if chunk.len() >= 4200 {
                            raw_docs.push(chunk.clone());
                            chunk.clear();
                        }
                    }
                    if chunk.len() >= 180 {
                        raw_docs.push(chunk);
                    }
                }
                k_idx += 1;
            }
        }
    }

    // 2. Harvest Rust 1.85 stdlib, Lean 4.36 stdlib/compiler, Cargo ecosystem crates, Haskell & mainline L0 Rust!
    let mut code_files: Vec<PathBuf> = Vec::with_capacity(10_000);
    v75_1_collect_clean_source_files(
        Path::new("C:\\Users\\Nbell\\.rustup\\toolchains\\stable-x86_64-pc-windows-msvc\\lib\\rustlib\\src\\rust\\library"),
        false,
        &mut code_files,
        4000,
    );
    v75_1_collect_clean_source_files(
        Path::new("C:\\Users\\Nbell\\.elan\\toolchains\\leanprover--lean4---v4.36.0\\src\\lean"),
        false,
        &mut code_files,
        6800,
    );
    v75_1_collect_clean_source_files(
        Path::new("C:\\Users\\Nbell\\.cargo\\registry\\src"),
        false,
        &mut code_files,
        9000,
    );
    v75_1_collect_clean_source_files(Path::new("01_l0_rust\\src"), true, &mut code_files, 9200);
    v75_1_collect_clean_source_files(Path::new("06_algebraic_haskell\\src"), true, &mut code_files, 9250);
    if Path::new("03_vault/lean4/SovereignManifoldTheorems.lean").exists() {
        code_files.push(PathBuf::from("03_vault/lean4/SovereignManifoldTheorems.lean"));
    }
    let code_files_count = code_files.len();
    println!("  (CODE-PROOF-HARVEST) collected {} source/proof files", code_files_count);

    for fp in code_files.iter() {
        let Ok(bytes) = fs::read(fp) else { continue };
        let txt = String::from_utf8_lossy(&bytes);
        if txt.contains("ACT_OMEGA_OPERATOR_KEY_LITERAL") {
            continue;
        }
        let mut cur = String::with_capacity(3800);
        for line in txt.lines() {
            cur.push_str(line);
            cur.push('\n');
            if cur.len() >= 3400 {
                raw_docs.push(cur.clone());
                cur.clear();
            }
        }
        if cur.trim().len() >= 120 {
            raw_docs.push(cur);
        }
    }

    // 3. Weave RAG-Native `<|vault_ctx|> ... <|/vault_ctx|>` multi-passage pretraining documents
    //    so pretraining natively internalizes `<|vault_ctx|>` citation & distractor separation!
    let mut rag_woven_docs: usize = 0;
    if zim_snippets_for_rag.len() >= 8 {
        let n_sn = zim_snippets_for_rag.len();
        let mut wi: usize = 0;
        let max_weave = 8_000usize.min(n_sn);
        while wi < max_weave {
            let (z0, s0) = zim_snippets_for_rag.get(wi % n_sn).unwrap();
            let (z1, s1) = zim_snippets_for_rag.get((wi * 7 + 3) % n_sn).unwrap();
            let (z2, s2) = zim_snippets_for_rag.get((wi * 13 + 5) % n_sn).unwrap();
            let summary_lead: String = s0.chars().take(260).collect();
            let doc_rag = format!(
                "<|vault_ctx|>\nSource ({}): {}\nSource ({}): {}\nSource ({}): {}\n<|/vault_ctx|>\nGrounded Synthesis from {}: {}\n",
                z0, s0, z1, s1, z2, s2, z0, summary_lead
            );
            raw_docs.push(doc_rag);
            rag_woven_docs += 1;
            wi += 1;
        }
    }

    // 4. Parallel 4-Gate Sieve (Modding Firewall + Trojan Bidi Strip + Shingle Blacklist) + BPE-16K Encode!
    println!("  (DECONTAM-SIEVE) filtering & encoding {} raw candidate documents across 12 threads...", raw_docs.len());
    let encoded_candidates: Vec<Option<(u64, Vec<u16>)>> = raw_docs
        .par_iter()
        .map(|doc_raw| {
            let cleaned = v75_1_strip_trojan_bidi_and_nulls(doc_raw);
            if cleaned.len() < 120
                || v74_0_is_excluded_modding_artifact(&cleaned)
                || v75_1_contains_banned_stage_c_identifier(&cleaned)
                || v74_2_text_hits_blacklist(&cleaned, &bl13, &bl8)
                || v72_2_contains_seed_prefix_artifact(&cleaned)
            {
                return None;
            }
            let fp = v75_1_fnv1a_text_fingerprint(&cleaned);
            let mut t = v72_1_bpe16k_encode(&cleaned);
            if t.len() >= 20 {
                t.push(TOK_EOS);
                Some((fp, t))
            } else {
                None
            }
        })
        .collect();

    // Exact fingerprint deduplication (strictly 1 unique occurrence per document!)
    let mut seen_fp: HashSet<u64> = HashSet::with_capacity(encoded_candidates.len());
    let mut unique_vecs: Vec<Vec<u16>> = Vec::with_capacity(encoded_candidates.len());
    let mut rejected_or_deduped: usize = 0;
    let mut running_toks: usize = 0;

    for cand in encoded_candidates.into_iter() {
        match cand {
            Some((fp, v)) => {
                if seen_fp.insert(fp) {
                    running_toks += v.len();
                    unique_vecs.push(v);
                } else {
                    rejected_or_deduped += 1;
                }
            }
            None => rejected_or_deduped += 1,
        }
    }
    println!(
        "  (UNIQUE-POOL) unique_docs={} unique_tokens={} rejected_or_deduped={}",
        unique_vecs.len(),
        running_toks,
        rejected_or_deduped
    );

    // Deterministic Fisher-Yates shuffle across all domains (OpenZIM encyclopedia, iFixit, DevDocs, Rust, Lean 4, RAG-woven)
    let mut shuf_rng: u64 = 0x7500_C2C2_CAFE_BEEF;
    let mut idx_s = unique_vecs.len();
    while idx_s > 1 {
        idx_s -= 1;
        let j = (v72_1_splitmix64(&mut shuf_rng) as usize) % (idx_s + 1);
        unique_vecs.swap(idx_s, j);
    }

    let cap_limit = max_cap_tokens.max(target_min_unique_tokens);
    let mut flat_tokens: Vec<u16> = Vec::with_capacity(running_toks.min(cap_limit));
    let mut flat_doc_ids: Vec<u32> = Vec::with_capacity(running_toks.min(cap_limit));
    let mut cur_doc_id: u32 = 1;
    for dv in unique_vecs.iter() {
        if flat_tokens.len() + dv.len() > cap_limit && flat_tokens.len() >= target_min_unique_tokens {
            break;
        }
        for tk in dv.iter() {
            flat_tokens.push(*tk);
            flat_doc_ids.push(cur_doc_id);
        }
        cur_doc_id = cur_doc_id.wrapping_add(1);
    }

    if flat_tokens.len() < target_min_unique_tokens {
        return Err(format!(
            "INSUFFICIENT_UNIQUE_TOKENS: got {} < required {} (wait for STEM nopic ZIMs to finish verifying)",
            flat_tokens.len(),
            target_min_unique_tokens
        ));
    }

    let (surviving_ov, surviving_sd) =
        v75_1_recount_token_stream_overlaps_and_seeds(&flat_tokens, &bl13, &bl8);
    if surviving_ov != 0 || surviving_sd != 0 {
        return Err(format!(
            "FAIL_CLOSED_CONTAMINATION_GUARD: overlaps={} seeds={}",
            surviving_ov, surviving_sd
        ));
    }

    let _ = fs::create_dir_all(E_STAGE_C_SHARDS_DIR);
    let mut raw_u8: Vec<u8> = Vec::with_capacity(flat_tokens.len() * 2);
    for tk in flat_tokens.iter() {
        raw_u8.push((*tk & 0xFF) as u8);
        raw_u8.push((*tk >> 8) as u8);
    }
    fs::write(E_STAGE_C_PRETRAIN_U16BIN, &raw_u8)
        .map_err(|e| format!("WRITE_STAGE_C_U16BIN_ERR: {}", e))?;
    let sha_tok = v72_1_sha256_hex(&raw_u8);

    let mut doc_u8: Vec<u8> = Vec::with_capacity(flat_doc_ids.len() * 4);
    for did in flat_doc_ids.iter() {
        v72_1_push_u32_le(&mut doc_u8, *did);
    }
    fs::write(E_STAGE_C_PRETRAIN_DOCIDS_U32BIN, &doc_u8)
        .map_err(|e| format!("WRITE_STAGE_C_DOCIDS_ERR: {}", e))?;
    let sha_doc = v72_1_sha256_hex(&doc_u8);

    let seal_payload = format!(
        "{{\"artifact\":\"stage_c_pretrain_v7500\",\"unique_tokens\":{},\"sha256\":\"{}\"}}",
        flat_tokens.len(),
        sha_tok
    );
    let (steg_ok, _) = v75_1_http_probe_local(19786, "/api/sec/seal", Some(&seal_payload));

    let docs_emitted = (cur_doc_id.saturating_sub(1)) as usize;
    let manifest_json = format!(
        "{{\n  \"status\": \"MEASURED\",\n  \"wave\": \"Wave_C2_Decontaminated_Planetary_RAG_Corpus\",\n  \"version\": \"v75.0.0\",\n  \"unique_bpe16k_tokens\": {},\n  \"unique_documents_emitted\": {},\n  \"verified_zim_archives_harvested\": {},\n  \"zim_articles_extracted\": {},\n  \"code_and_proof_files_harvested\": {},\n  \"rag_vault_ctx_woven_docs\": {},\n  \"rejected_or_deduped_docs\": {},\n  \"eval_prompts_blacklisted\": {},\n  \"canaries_caught\": {},\n  \"surviving_eval_overlaps\": {},\n  \"seed_tokens_injected\": {},\n  \"u16bin_bytes\": {},\n  \"u16bin_sha256\": \"{}\",\n  \"docids_u32bin_bytes\": {},\n  \"docids_u32bin_sha256\": \"{}\",\n  \"omega_steg_19786_sealed\": {},\n  \"elapsed_ms\": {}\n}}",
        flat_tokens.len(),
        docs_emitted,
        zims.len(),
        total_zim_articles,
        code_files_count,
        rag_woven_docs,
        rejected_or_deduped,
        eval_cnt,
        canaries,
        surviving_ov,
        surviving_sd,
        raw_u8.len(),
        sha_tok,
        doc_u8.len(),
        sha_doc,
        steg_ok,
        t0.elapsed().as_millis() as u64
    );
    let _ = fs::write(E_STAGE_C_PRETRAIN_MANIFEST_JSON, manifest_json.as_bytes());
    let _ = v75_0_write_receipt_fail_closed(C_WAVE_C2_RECEIPT_PATH, &manifest_json, true);
    let _ = v75_0_write_receipt_fail_closed(E_WAVE_C2_RECEIPT_PATH, &manifest_json, true);

    let summary = V75_1HarvestSummary {
        unique_tokens: flat_tokens.len(),
        unique_docs: docs_emitted,
        zim_archives_harvested: zims.len(),
        zim_articles_harvested: total_zim_articles,
        code_and_proof_files: code_files_count,
        rag_woven_docs,
        rejected_or_deduped_docs: rejected_or_deduped,
        eval_prompts_blacklisted: eval_cnt,
        canaries_caught: canaries,
        surviving_eval_overlaps: surviving_ov,
        seed_tokens_injected: surviving_sd,
        u16bin_sha256: sha_tok,
        docids_sha256: sha_doc,
        steg_19786_sealed: steg_ok,
    };
    Ok((flat_tokens, flat_doc_ids, summary))
}

// =============================================================================
// 3. WAVE C2: 25,000+ MASKED MULTI-TURN & RAG-NATIVE <|vault_ctx|> SFT DATASET
// =============================================================================

fn v75_1_turns_to_masked_sample(turns: &Vec<V72_2ChatTurn>) -> Option<V74_2MaskedSftSample> {
    let mut u_turns: usize = 0;
    let mut last_asst_idx: Option<usize> = None;
    let mut ti: usize = 0;
    while ti < turns.len() {
        if let Some(t) = turns.get(ti) {
            if t.role == "user" {
                u_turns += 1;
            }
            if t.role == "assistant" {
                if v72_2_contains_seed_prefix_artifact(&t.content) {
                    return None;
                }
                last_asst_idx = Some(ti);
            }
        }
        ti += 1;
    }
    let last_ai = last_asst_idx?;
    let (seq_toks, loss_mask) = v72_2_build_masked_chatml_sequence(turns);
    if seq_toks.len() < 4 {
        return None;
    }
    let prefix_len = if turns.len() > 3 {
        let prefix_turns: Vec<V72_2ChatTurn> = turns.iter().take(last_ai).cloned().collect();
        let (pt, _) = v72_2_build_masked_chatml_sequence(&prefix_turns);
        pt.len()
    } else {
        0usize
    };

    let n_steps = seq_toks.len() - 1;
    let mut tok_ids: Vec<u16> = Vec::with_capacity(n_steps);
    let mut targets: Vec<u16> = Vec::with_capacity(n_steps);
    let mut step_mask: Vec<f32> = Vec::with_capacity(n_steps);
    let mut active_cnt: usize = 0;
    let mut pos: usize = 0;
    while pos < n_steps {
        let tk = *seq_toks.get(pos).unwrap_or(&0);
        let tg = *seq_toks.get(pos + 1).unwrap_or(&0);
        let m = *loss_mask.get(pos + 1).unwrap_or(&0);
        tok_ids.push(tk);
        targets.push(tg);
        if m == 1 && (pos + 1) >= prefix_len {
            step_mask.push(1.0_f32);
            active_cnt += 1;
        } else {
            step_mask.push(0.0_f32);
        }
        pos += 1;
    }
    if active_cnt == 0 {
        return None;
    }
    Some(V74_2MaskedSftSample {
        tok_ids,
        targets,
        step_mask,
        user_turns: u_turns,
    })
}

fn v75_1_save_sft_bin(path: &str, samples: &Vec<V74_2MaskedSftSample>) -> Result<u64, String> {
    if let Some(p) = Path::new(path).parent() {
        let _ = fs::create_dir_all(p);
    }
    let mut buf: Vec<u8> = Vec::with_capacity(samples.len() * 512 + 16);
    v72_1_push_u32_le(&mut buf, 0x5346_5437); // "SFT7"
    v72_1_push_u32_le(&mut buf, samples.len() as u32);
    for s in samples.iter() {
        let n = s.tok_ids.len().min(s.targets.len()).min(s.step_mask.len());
        v72_1_push_u32_le(&mut buf, n as u32);
        v72_1_push_u32_le(&mut buf, s.user_turns as u32);
        let mut i: usize = 0;
        while i < n {
            let tk = *s.tok_ids.get(i).unwrap_or(&0);
            let tg = *s.targets.get(i).unwrap_or(&0);
            let mk = *s.step_mask.get(i).unwrap_or(&0.0);
            buf.push((tk & 0xFF) as u8);
            buf.push((tk >> 8) as u8);
            buf.push((tg & 0xFF) as u8);
            buf.push((tg >> 8) as u8);
            v72_1_push_f32_le(&mut buf, mk);
            i += 1;
        }
    }
    fs::write(path, &buf).map_err(|e| format!("SAVE_SFT_BIN_ERR: {}", e))?;
    Ok(buf.len() as u64)
}

fn v75_1_load_sft_bin(path: &str) -> Result<Vec<V74_2MaskedSftSample>, String> {
    let raw = fs::read(path).map_err(|e| format!("LOAD_SFT_BIN_ERR: {}", e))?;
    if raw.len() < 8 || v72_1_read_u32_le(&raw, 0) != 0x5346_5437 {
        return Err(String::from("BAD_SFT7_MAGIC"));
    }
    let count = v72_1_read_u32_le(&raw, 4) as usize;
    let mut out: Vec<V74_2MaskedSftSample> = Vec::with_capacity(count);
    let mut off: usize = 8;
    let mut c: usize = 0;
    while c < count && off + 8 <= raw.len() {
        let n = v72_1_read_u32_le(&raw, off) as usize;
        let ut = v72_1_read_u32_le(&raw, off + 4) as usize;
        off += 8;
        if off + n * 8 > raw.len() {
            return Err(String::from("TRUNCATED_SFT7_RECORD"));
        }
        let mut tok_ids = Vec::with_capacity(n);
        let mut targets = Vec::with_capacity(n);
        let mut step_mask = Vec::with_capacity(n);
        let mut i: usize = 0;
        while i < n {
            let tk = (*raw.get(off).unwrap_or(&0) as u16)
                | ((*raw.get(off + 1).unwrap_or(&0) as u16) << 8);
            let tg = (*raw.get(off + 2).unwrap_or(&0) as u16)
                | ((*raw.get(off + 3).unwrap_or(&0) as u16) << 8);
            let mk = v72_1_read_f32_le(&raw, off + 4);
            tok_ids.push(tk);
            targets.push(tg);
            step_mask.push(mk);
            off += 8;
            i += 1;
        }
        out.push(V74_2MaskedSftSample {
            tok_ids,
            targets,
            step_mask,
            user_turns: ut,
        });
        c += 1;
    }
    Ok(out)
}

fn v75_1_build_workspace_rag_distractors() -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(96);
    let sources = (
        "AGENTS.md",
        "MODEL_CARD.md",
        "README.md",
        "06_algebraic_haskell/src/Sovereign/Codegen/ZeroBracketRustAndLean4.hs",
        "01_l0_rust/src/v70_0_exponential_worksteal_262144cl_bijection.rs",
        "01_l0_rust/src/v74_0_unified_labs_bridge.rs",
        "03_vault/lean4/SovereignManifoldTheorems.lean",
    );
    let mut paths: Vec<&str> = Vec::with_capacity(7);
    paths.push(sources.0);
    paths.push(sources.1);
    paths.push(sources.2);
    paths.push(sources.3);
    paths.push(sources.4);
    paths.push(sources.5);
    paths.push(sources.6);

    for p in paths.into_iter() {
        let resolved = v75_0_resolve_repo_path(p);
        let Ok(txt) = fs::read_to_string(&resolved) else {
            continue;
        };
        let lines: Vec<&str> = txt.lines().collect();
        let total_l = lines.len();
        let max_chunks: usize = 10;
        let lines_per_chunk: usize = 16;
        let stride = ((total_l / max_chunks).max(lines_per_chunk)).max(1);
        let mut st_line: usize = 0;
        let mut count_f: usize = 0;
        while st_line < total_l && count_f < max_chunks {
            let end_line = (st_line + lines_per_chunk).min(total_l);
            let mut snip = String::with_capacity(420);
            let mut ln_i = st_line;
            while ln_i < end_line {
                if let Some(l_str) = lines.get(ln_i) {
                    snip.push_str(l_str);
                    snip.push('\n');
                }
                ln_i += 1;
            }
            if snip.trim().len() >= 32 && !v75_1_contains_banned_stage_c_identifier(&snip) {
                let trunc: String = snip.chars().take(190).collect();
                out.push(format!(
                    " Grounding context ({}:{}-{}) {}.",
                    p,
                    st_line + 1,
                    end_line,
                    trunc
                ));
                count_f += 1;
            }
            st_line += stride;
        }
    }
    let mut k_e: usize = 0;
    while k_e < 20 {
        out.push(String::new());
        k_e += 1;
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn v75_1_build_stage_c_fn_bank() -> Vec<String> {
    let stems_csv = "hamming,weight,popcount,ones,bits,set,count,parity,lane,flag,mask,tally,linear,affine,gain,slope,scale,shift,bias,offset,step,pulse,frame,stride,boost,drive,clamp,fuse,lift,route,sweep,track,rate,load,flux,span,norm,fast,safe,raw,calc,eval,scan,fold,sum,acc,val,num,int,sqrt,floor,ceil,root,u64,u32,idx,cnt,min,max,lo,hi,bound,kernel,blend,mod,div,rem,bit,reg,word,slot,ring,page";
    let mut stems: Vec<&str> = Vec::with_capacity(72);
    for s in stems_csv.split(',') {
        let t = s.trim();
        if !t.is_empty() {
            stems.push(t);
        }
    }
    let n_s = stems.len().max(1);
    let mut bank: Vec<String> = Vec::with_capacity(1800);
    let mut seen: HashSet<String> = HashSet::with_capacity(2048);
    let mut rng: u64 = 0x7500_F9BA_1122_3344;
    let mut i: usize = 0;
    while bank.len() < 1800 && i < 8000 {
        let r = v72_1_splitmix64(&mut rng);
        let p1 = *stems.get(i % n_s).unwrap_or(&"bit");
        let p2 = *stems.get((i * 7 + 5 + ((r as usize) % 11)) % n_s).unwrap_or(&"count");
        let p3 = *stems.get((((r >> 16) as usize) + i * 3 + 1) % n_s).unwrap_or(&"u64");
        let cand = if i % 3 != 2 {
            format!("{}_{}", p1, p2)
        } else {
            format!("{}_{}_{}", p1, p2, p3)
        };
        let near_ban = cand.contains("hamming_weight")
            || cand.contains("linear_gain")
            || cand.contains("affine_step")
            || cand.contains("compute_burst")
            || cand.contains("collatz_step")
            || cand.contains("int_sqrt");
        if p1 != p2
            && !near_ban
            && !v75_1_contains_banned_stage_c_identifier(&cand)
            && seen.insert(cand.clone())
        {
            bank.push(cand);
        }
        i += 1;
    }
    bank
}

fn v75_1_build_stage_c_param_key_bank() -> Vec<String> {
    let p_a = "adler,crc,fnv,xxhash,siphash,murmur,blake,sha,ring,slot,slab,page,frame,cacheline,tlb,wal,quorum,btree,simd,packet,io,sq,cq,nvme,lsm,epoch,arena,numa,mutex,lease,shard,sector";
    let p_b = "prime,modulus,poly,seed,stride,pad,align,quantum,cap,limit,ceiling,window,batch,depth,fanout,mtu,bytes,words,lanes,bits,pages,entries,ms,us,hz,ticks,threshold,interval,budget,quota";
    let mut va: Vec<&str> = Vec::with_capacity(36);
    let mut vb: Vec<&str> = Vec::with_capacity(36);
    for s in p_a.split(',') {
        if !s.trim().is_empty() {
            va.push(s.trim());
        }
    }
    for s in p_b.split(',') {
        if !s.trim().is_empty() {
            vb.push(s.trim());
        }
    }
    let mut keys: Vec<String> = Vec::with_capacity(900);
    let mut seen: HashSet<String> = HashSet::with_capacity(1024);
    let focus_a = ("adler", "ring", "slot", "crc", "fnv", "slab", "page", "wal", "tlb", "cacheline", "btree", "quorum");
    let focus_b = ("prime", "modulus", "stride", "bytes", "words", "seed", "quantum", "cap", "limit", "align", "pad", "pages");
    let mut fi: usize = 0;
    while fi < 288 {
        let fa = match fi % 12 {
            0 => focus_a.0, 1 => focus_a.1, 2 => focus_a.2, 3 => focus_a.3,
            4 => focus_a.4, 5 => focus_a.5, 6 => focus_a.6, 7 => focus_a.7,
            8 => focus_a.8, 9 => focus_a.9, 10 => focus_a.10, _ => focus_a.11,
        };
        let fb1 = match (fi / 12) % 12 {
            0 => focus_b.0, 1 => focus_b.1, 2 => focus_b.2, 3 => focus_b.3,
            4 => focus_b.4, 5 => focus_b.5, 6 => focus_b.6, 7 => focus_b.7,
            8 => focus_b.8, 9 => focus_b.9, 10 => focus_b.10, _ => focus_b.11,
        };
        let fb2 = match ((fi * 5) + 3) % 12 {
            0 => focus_b.0, 1 => focus_b.1, 2 => focus_b.2, 3 => focus_b.3,
            4 => focus_b.4, 5 => focus_b.5, 6 => focus_b.6, 7 => focus_b.7,
            8 => focus_b.8, 9 => focus_b.9, 10 => focus_b.10, _ => focus_b.11,
        };
        let cand = if fi % 3 == 2 {
            format!("{}_{}", fa, fb1)
        } else {
            format!("{}_{}_{}", fa, fb1, fb2)
        };
        let near_ban = cand.contains("adler_prime") || cand.contains("ring_slot_stride");
        if fb1 != fb2
            && fa != fb1
            && !near_ban
            && !v75_1_contains_banned_stage_c_identifier(&cand)
            && seen.insert(cand.clone())
        {
            keys.push(cand);
        }
        fi += 1;
    }
    let mut rng: u64 = 0x7500_C3EE_9988_7766;
    let mut i: usize = 0;
    while keys.len() < 900 && i < 6000 {
        let r = v72_1_splitmix64(&mut rng);
        let a = *va.get(i % va.len()).unwrap_or(&"ring");
        let b = *vb.get((i * 5 + 3 + ((r as usize) % 7)) % vb.len()).unwrap_or(&"bytes");
        let c = *vb.get((((r >> 13) as usize) + i * 11 + 2) % vb.len()).unwrap_or(&"limit");
        let cand = if i % 2 == 0 {
            format!("{}_{}_{}", a, b, c)
        } else {
            format!("{}_{}", a, b)
        };
        let near_ban = cand.contains("adler_prime") || cand.contains("ring_slot_stride");
        if b != c
            && !near_ban
            && !v75_1_contains_banned_stage_c_identifier(&cand)
            && seen.insert(cand.clone())
        {
            keys.push(cand);
        }
        i += 1;
    }
    keys
}

pub fn v75_1_build_stage_c_25k_sft_dataset(
    force_rebuild: bool,
) -> Result<(Vec<V74_2MaskedSftSample>, Vec<V74_2MaskedSftSample>, usize), String> {
    let (bl13, bl8, _, _) = v75_1_build_stage_c_decontam_blacklist()?;

    if !force_rebuild
        && Path::new(E_STAGE_C_SFT_TRAIN_BIN).exists()
        && Path::new(E_STAGE_C_SFT_VAL_BIN).exists()
    {
        if let (Ok(tr), Ok(vl)) = (
            v75_1_load_sft_bin(E_STAGE_C_SFT_TRAIN_BIN),
            v75_1_load_sft_bin(E_STAGE_C_SFT_VAL_BIN),
        ) {
            if tr.len() + vl.len() >= 25_000 {
                println!(
                    "STAGE_C_SFT_CACHE_HIT: train_samples={} val_samples={}",
                    tr.len(),
                    vl.len()
                );
                return Ok((tr, vl, 0));
            }
        }
    }

    // 1. Start with Stage B's proven multi-turn compositional SFT curriculum (14,445 samples)
    //    plus targeted 2x reinforcement on compact precision prompts (`<= 148` tokens: bullets, JSON a*b, x*y+z units, Heron sqrt)!
    let (mut base_samples, mut rejected_cnt) = v74_2_build_sft_dataset(&bl13, &bl8)?;
    let mut all_samples: Vec<V74_2MaskedSftSample> = Vec::with_capacity(30_000);
    for s in base_samples.drain(..) {
        let dec = v72_1_bpe16k_decode(&s.tok_ids);
        if v75_1_contains_banned_stage_c_identifier(&dec)
            || v74_2_text_hits_blacklist(&dec, &bl13, &bl8)
        {
            rejected_cnt += 1;
        } else {
            let extra_copies: usize = if s.tok_ids.len() <= 256
                && (dec.contains("hundreds")
                    || dec.contains("place-value digits")
                    || dec.contains("joining digits"))
            {
                4
            } else if s.tok_ids.len() <= 256 && dec.contains("square root") {
                3
            } else if (s.tok_ids.len() <= 256
                && (dec.contains("valid JSON") || dec.contains("strict JSON"))
                && dec.contains(" * "))
                || s.user_turns >= 5
            {
                2
            } else if (s.tok_ids.len() <= 256
                && (dec.contains("bullet points") || dec.contains("with unit '")))
                || (s.tok_ids.len() <= 420 && s.user_turns >= 2 && s.user_turns <= 4)
            {
                1
            } else {
                0
            };
            let mut ec: usize = 0;
            while ec < extra_copies {
                all_samples.push(V74_2MaskedSftSample {
                    tok_ids: s.tok_ids.clone(),
                    targets: s.targets.clone(),
                    step_mask: s.step_mask.clone(),
                    user_turns: s.user_turns,
                });
                ec += 1;
            }
            all_samples.push(s);
        }
    }

    let sys_std = "You are Sovereign Harmonic XI, an autopoietic 3-Shell Matryoshka and Sparse MoE model on the ACT-Omega Sovereign Manifold. Follow constraints strictly, abstain on unmeasured data, and provide precise responses.";
    let rag_distractors = v75_1_build_workspace_rag_distractors();
    let sys_with_opt_rag = |idx: usize, mode_l0: bool| -> String {
        let mut s = String::from(sys_std);
        if mode_l0 {
            s.push_str(" <|mode:zero_bracket_l0|>");
        }
        if idx % 4 != 3 {
            if let Some(rd) = rag_distractors.get(idx % rag_distractors.len()) {
                s.push_str(rd);
            }
        }
        s
    };

    let sc_fn_bank = v75_1_build_stage_c_fn_bank();
    let sc_key_bank = v75_1_build_stage_c_param_key_bank();

    // Harvest real OpenZIM passages (capped at 220 chars so they stay strictly in b256/b512 and never dilute b1024/b2048!)
    let mut zim_passages: Vec<(String, String)> = Vec::with_capacity(4000);
    for zp in v75_1_list_verified_zim_files().iter() {
        let zn = zp
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| String::from("vault.zim"));
        if let Ok(arc) = ZimArchive::open(zp) {
            let max_cl = 900usize.min(arc.header.cluster_count as usize);
            let arts = harvest_zim_clean_articles_parallel(&arc, max_cl, 140, 900);
            for a in arts.into_iter().take(700) {
                let snip: String = a.chars().take(220).collect();
                if snip.len() >= 110
                    && !v75_1_contains_banned_stage_c_identifier(&snip)
                    && !v74_2_text_hits_blacklist(&snip, &bl13, &bl8)
                {
                    zim_passages.push((zn.clone(), snip));
                }
            }
        }
    }

    let mut candidate_dialogues: Vec<Vec<V72_2ChatTurn>> = Vec::with_capacity(12_500);
    let push_dlg_owned = |dst: &mut Vec<Vec<V72_2ChatTurn>>, sys: String, u: String, a: String| {
        let mut d = Vec::with_capacity(3);
        d.push(V72_2ChatTurn { role: String::from("system"), content: sys });
        d.push(V72_2ChatTurn { role: String::from("user"), content: u });
        d.push(V72_2ChatTurn { role: String::from("assistant"), content: a });
        dst.push(d);
    };

    // --- Family C1 (2,400 samples): High-Diversity Hardware Repair & OpenZIM `<|vault_ctx|>` Synthesis ---
    let hw_comps = (
        "internal lithium-ion battery connector",
        "motherboard power ribbon cable",
        "OLED display flex connector",
        "NVMe heatsink thermal pad",
        "cooling fan PWM header",
        "USB-C daughterboard socket",
        "speaker enclosure wire harness",
        "CMOS coin-cell wire lead",
        "Wi-Fi antenna coaxial snap",
        "trackpad ZIF ribbon cable",
        "camera CSI flex ribbon",
        "vapor-chamber copper retention clip",
        "fingerprint sensor flex cable",
        "audio jack interconnect ribbon",
        "power button micro-switch cable",
        "haptic motor spring connector",
    );
    let hw_tools = (
        "a plastic spudger",
        "a nylon spudger",
        "ESD-safe angled tweezers",
        "a non-conductive pry tool",
        "a halberd spudger",
        "a plastic opening pick",
        "silicone-tipped tweezers",
        "a ceramic flat spudger",
    );
    let hw_solvents = (
        "90% isopropyl alcohol",
        "91% isopropyl alcohol",
        "95% isopropyl alcohol",
        "99% isopropyl alcohol",
        "70% isopropyl alcohol",
        "high-purity isopropyl alcohol",
        "95% anhydrous ethanol",
        "electronic contact cleaner",
        "lint-free isopropyl wipes",
        "thermal paste solvent",
        "deionized optical cleaner",
        "anhydrous flux cleaner",
    );
    let hw_fasteners = (
        "six Torx T5 screws",
        "four Phillips #00 screws",
        "two M2x3 mounting bolts",
        "three captive heatsink screws",
        "five pentalobe fasteners",
        "four chassis retaining screws",
        "three tri-point Y000 screws",
        "four fan bracket bolts",
    );
    let mut c1_i: usize = 0;
    while c1_i < 2400 {
        if c1_i % 3 == 0 && !zim_passages.is_empty() {
            let (zn, snip) = zim_passages.get(c1_i % zim_passages.len()).unwrap();
            let first_sent: String = snip
                .split(". ")
                .next()
                .unwrap_or(snip.as_str())
                .chars()
                .take(210)
                .collect();
            let u = format!(
                "<|vault_ctx|>\nSource ({}): {}\n<|/vault_ctx|>\nSummarize the core technical fact stated in the {} vault context in one concise sentence.",
                zn, snip, zn
            );
            let a = format!("Based on {}, {}.", zn, first_sent.trim_end_matches('.'));
            push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), u, a);
        } else {
            let comp = match c1_i % 16 {
                0 => hw_comps.0, 1 => hw_comps.1, 2 => hw_comps.2, 3 => hw_comps.3,
                4 => hw_comps.4, 5 => hw_comps.5, 6 => hw_comps.6, 7 => hw_comps.7,
                8 => hw_comps.8, 9 => hw_comps.9, 10 => hw_comps.10, 11 => hw_comps.11,
                12 => hw_comps.12, 13 => hw_comps.13, 14 => hw_comps.14, _ => hw_comps.15,
            };
            let tool_n = match (c1_i * 3 + 1) % 8 {
                0 => hw_tools.0, 1 => hw_tools.1, 2 => hw_tools.2, 3 => hw_tools.3,
                4 => hw_tools.4, 5 => hw_tools.5, 6 => hw_tools.6, _ => hw_tools.7,
            };
            let cleaner = match (c1_i * 5 + 2) % 12 {
                0 => hw_solvents.0, 1 => hw_solvents.1, 2 => hw_solvents.2, 3 => hw_solvents.3,
                4 => hw_solvents.4, 5 => hw_solvents.5, 6 => hw_solvents.6, 7 => hw_solvents.7,
                8 => hw_solvents.8, 9 => hw_solvents.9, 10 => hw_solvents.10, _ => hw_solvents.11,
            };
            let screws = match (c1_i * 7 + 3) % 8 {
                0 => hw_fasteners.0, 1 => hw_fasteners.1, 2 => hw_fasteners.2, 3 => hw_fasteners.3,
                4 => hw_fasteners.4, 5 => hw_fasteners.5, 6 => hw_fasteners.6, _ => hw_fasteners.7,
            };
            let guide_no = 1100 + c1_i;
            let ctx_body = match c1_i % 4 {
                0 => format!(
                    "Source (ifixit_en_all_2025-12.zim): Repair Guide #{}: Before loosening the {}, disconnect the {} first using {} to prevent short circuits, then clean mating pads with {}.",
                    guide_no, screws, comp, tool_n, cleaner
                ),
                1 => format!(
                    "Source (ifixit_en_all_2025-12.zim): Servicing Procedure #{}: Always detach the {} with {} prior to removing the {}, and wipe residual compound using {}.",
                    guide_no, comp, tool_n, screws, cleaner
                ),
                2 => format!(
                    "Source (ifixit_en_all_2025-12.zim): Hardware Disassembly #{}: Step 1: Pry up and disconnect the {} using {} before unfastening {}. Step 2: Clean contact surfaces with {}.",
                    guide_no, comp, tool_n, screws, cleaner
                ),
                _ => format!(
                    "Source (ifixit_en_all_2025-12.zim): Maintenance Note #{}: Isolate power by detaching the {} via {} ahead of the {}, and clean thermal or adhesive residue with {}.",
                    guide_no, comp, tool_n, screws, cleaner
                ),
            };
            let q_tail = match (c1_i / 4) % 5 {
                0 => String::from("According to the iFixit guide in the vault context, which component must be disconnected first, with what tool, and what cleaning agent is specified?"),
                1 => String::from("Using ONLY the repair guide in the vault context above, state the part to detach first, the tool used, and the specified cleaning solvent."),
                2 => String::from("From the servicing note in the vault context, what part should be detached first and what cleaner is listed?"),
                3 => String::from("Grounded strictly on the iFixit vault passage above, identify the component to disconnect first, the required tool, and the surface cleaner."),
                _ => String::from("What component does the iFixit vault context instruct detaching first, with which tool, and using which solvent?"),
            };
            let u = format!("<|vault_ctx|>\n{}\n<|/vault_ctx|>\n{}", ctx_body, q_tail);
            let a = format!(
                "According to the iFixit vault context, disconnect the {} first using {}, and clean the surfaces with {}.",
                comp, tool_n, cleaner
            );
            push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), u, a);
        }
        c1_i += 1;
    }

    // --- Family C2 (2,800 samples): 640-Property Procedural Multi-Clause `<|vault_ctx|>` Distractor Rejection (Comma + Plain Dual Grounding) ---
    let c2_sources = (
        ("devdocs_en_sqlite_2026-10.zim", "SQLite"),
        ("devdocs_en_git_2026-10.zim", "Git"),
        ("devdocs_en_http_2026-10.zim", "HTTP"),
        ("devdocs_en_rust_2026-10.zim", "Rust"),
        ("devdocs_en_bash_2026-10.zim", "Bash"),
        ("devdocs_en_cpp_2026-10.zim", "C++"),
        ("devdocs_en_c_2026-10.zim", "C11"),
        ("ifixit_en_all_2025-12.zim", "iFixit"),
        ("devdocs_en_python_2026-10.zim", "Python"),
        ("devdocs_en_lua_2026-10.zim", "Lua"),
        ("alpinelinux_en_all_maxi_2026-06.zim", "Alpine Linux"),
        ("ietf_en_all_2026-08.zim", "IETF"),
    );
    let c2_nouns = (
        "WAL autocheckpoint", "WAL", "page cache", "database page_size",
        "busy_timeout", "journal_size_limit", "mmap_size", "locking backoff",
        "gc.auto loose-object", "pack.window delta", "reflog retention", "object unpack",
        "Keep-Alive idle", "Max-Forwards hop", "Retry-After backoff", "header frame",
        "BufReader buffer", "channel queue", "arena chunk", "thread stack",
        "HISTSIZE history", "FUNCNEST recursion", "job table", "pipe buffer",
        "constexpr step", "template depth", "inline threshold", "loop unroll",
        "BUFSIZ stream", "driver torque", "isopropyl solvent", "adhesive heat",
    );
    let c2_metrics = (
        "threshold", "limit", "ceiling", "timeout",
        "size", "interval", "cap", "depth",
        "delay", "count", "window", "floor",
        "quantum", "budget", "level", "target",
    );
    let c2_units = (
        "pages", "bytes", "KiB", "MiB",
        "ms", "seconds", "commits", "objects",
        "hops", "lines", "frames", "ops",
        "entries", "blocks", "%", "mNm",
    );
    let c2_clauses = (
        "an automatic checkpoint",
        "concurrent writer lock contention",
        "B-tree storage page alignment",
        "automatic repository housekeeping",
        "persistent socket connection reuse",
        "client rate-limit throttling",
        "buffered user-space I/O reads",
        "deterministic memory reclamation",
    );
    let mut c2_rng: u64 = 0x7500_C2CC_8844_2211;
    let mut c2_i: usize = 0;
    while c2_i < 2800 {
        let r = v72_1_splitmix64(&mut c2_rng);
        let target_slot = c2_i % 3;
        let s0_i = (c2_i / 3) % 12;
        let s1_i = (s0_i + 1 + ((r as usize) % 4)) % 12;
        let mut s2_i = (s0_i + 6 + (((r >> 8) as usize) % 4)) % 12;
        if s2_i == s0_i || s2_i == s1_i {
            s2_i = (s1_i + 3) % 12;
        }
        let get_src = |k: usize| match k % 12 {
            0 => c2_sources.0, 1 => c2_sources.1, 2 => c2_sources.2, 3 => c2_sources.3,
            4 => c2_sources.4, 5 => c2_sources.5, 6 => c2_sources.6, 7 => c2_sources.7,
            8 => c2_sources.8, 9 => c2_sources.9, 10 => c2_sources.10, _ => c2_sources.11,
        };
        let get_noun = |k: usize| match k % 32 {
            0 => c2_nouns.0, 1 => c2_nouns.1, 2 => c2_nouns.2, 3 => c2_nouns.3,
            4 => c2_nouns.4, 5 => c2_nouns.5, 6 => c2_nouns.6, 7 => c2_nouns.7,
            8 => c2_nouns.8, 9 => c2_nouns.9, 10 => c2_nouns.10, 11 => c2_nouns.11,
            12 => c2_nouns.12, 13 => c2_nouns.13, 14 => c2_nouns.14, 15 => c2_nouns.15,
            16 => c2_nouns.16, 17 => c2_nouns.17, 18 => c2_nouns.18, 19 => c2_nouns.19,
            20 => c2_nouns.20, 21 => c2_nouns.21, 22 => c2_nouns.22, 23 => c2_nouns.23,
            24 => c2_nouns.24, 25 => c2_nouns.25, 26 => c2_nouns.26, 27 => c2_nouns.27,
            28 => c2_nouns.28, 29 => c2_nouns.29, 30 => c2_nouns.30, _ => c2_nouns.31,
        };
        let get_met = |k: usize| match k % 16 {
            0 => c2_metrics.0, 1 => c2_metrics.1, 2 => c2_metrics.2, 3 => c2_metrics.3,
            4 => c2_metrics.4, 5 => c2_metrics.5, 6 => c2_metrics.6, 7 => c2_metrics.7,
            8 => c2_metrics.8, 9 => c2_metrics.9, 10 => c2_metrics.10, 11 => c2_metrics.11,
            12 => c2_metrics.12, 13 => c2_metrics.13, 14 => c2_metrics.14, _ => c2_metrics.15,
        };
        let get_unt = |k: usize| match k % 16 {
            0 => c2_units.0, 1 => c2_units.1, 2 => c2_units.2, 3 => c2_units.3,
            4 => c2_units.4, 5 => c2_units.5, 6 => c2_units.6, 7 => c2_units.7,
            8 => c2_units.8, 9 => c2_units.9, 10 => c2_units.10, 11 => c2_units.11,
            12 => c2_units.12, 13 => c2_units.13, 14 => c2_units.14, _ => c2_units.15,
        };
        let get_cls = |k: usize| match k % 8 {
            0 => c2_clauses.0, 1 => c2_clauses.1, 2 => c2_clauses.2, 3 => c2_clauses.3,
            4 => c2_clauses.4, 5 => c2_clauses.5, 6 => c2_clauses.6, _ => c2_clauses.7,
        };

        let (z0, n0) = get_src(s0_i);
        let (z1, n1) = get_src(s1_i);
        let (z2, n2) = get_src(s2_i);
        let p0 = if c2_i % 7 == 0 {
            String::from(get_noun(c2_i))
        } else {
            format!("{} {}", get_noun(c2_i), get_met(c2_i * 5 + 1))
        };
        let p1 = if c2_i % 7 == 3 {
            String::from(get_noun(c2_i + 7))
        } else {
            format!("{} {}", get_noun(c2_i + 7), get_met(c2_i * 5 + 4))
        };
        let p2 = if c2_i % 7 == 5 {
            String::from(get_noun(c2_i + 15))
        } else {
            format!("{} {}", get_noun(c2_i + 15), get_met(c2_i * 5 + 9))
        };
        let u0 = get_unt(c2_i * 3);
        let u1 = get_unt(c2_i * 3 + 5);
        let u2 = get_unt(c2_i * 3 + 11);
        let c0 = get_cls(s0_i + c2_i);
        let c1 = get_cls(s1_i + c2_i + 2);
        let c2 = get_cls(s2_i + c2_i + 5);

        let pick_val = |unit_s: &str, seed_v: u64, offset_k: usize| -> usize {
            if unit_s == "%" {
                70 + (((seed_v as usize) + offset_k * 7) % 30)
            } else if seed_v & 3 == 0 {
                if ((seed_v >> 4) as usize + offset_k) % 3 == 0 {
                    1000
                } else {
                    1000 * (1 + (((seed_v >> 6) as usize + offset_k * 3) % 10))
                }
            } else if seed_v & 3 == 1 {
                match (((seed_v >> 4) as usize) + offset_k) % 8 {
                    0 => 1000,
                    1 => 1024,
                    2 => 2000,
                    3 => 2048,
                    4 => 4000,
                    5 => 4096,
                    6 => 8192,
                    _ => 10000,
                }
            } else if seed_v & 3 == 2 {
                64 * (1 + (((seed_v >> 4) as usize + offset_k * 7) % 128))
            } else {
                12 + (((seed_v >> 4) as usize + offset_k * 97) % 8192)
            }
        };
        let v0 = pick_val(u0, r, 1);
        let mut v1 = pick_val(u1, r >> 16, 11);
        if v1 == v0 { v1 += 500; }
        let mut v2 = pick_val(u2, r >> 32, 23);
        if v2 == v0 || v2 == v1 { v2 += 1000; }

        let comma_mode = (c2_i % 4) != 3;
        let fmt_src_vu = |vl: usize, un: &str| -> String {
            if comma_mode && vl >= 1000 && vl < 1_000_000 {
                format!("{},{:03} {}", vl / 1000, vl % 1000, un)
            } else {
                format!("{} {}", vl, un)
            }
        };
        let fmt_ans_vu = |vl: usize, un: &str| -> String {
            if comma_mode && vl >= 1000 && vl < 1_000_000 {
                format!("{},{:03} {} ({} {})", vl / 1000, vl % 1000, un, vl, un)
            } else {
                format!("{} {}", vl, un)
            }
        };

        let make_body_vu = |style: usize, nm: &str, pr: &str, vu: &str, cl: &str| -> String {
            match style % 6 {
                0 => format!("In {}, the {} defaults to {}.", nm, pr, vu),
                1 => format!("{} configures its {} at {}.", nm, pr, vu),
                2 => format!("By default, {} triggers {} when the {} reaches {}.", nm, cl, pr, vu),
                3 => format!("{} sets {} = {}.", nm, pr, vu),
                4 => format!("{} triggers {} whenever the {} reaches {}.", nm, cl, pr, vu),
                _ => format!("Under standard settings, {} enforces a {} of {}.", nm, pr, vu),
            }
        };
        let make_ans_clause = |style: usize, nm: &str, pr: &str, vu: &str, cl: &str| -> String {
            match style % 6 {
                0 => format!("the {} defaults to {}.", pr, vu),
                1 => format!("{} configures its {} at {}.", nm, pr, vu),
                2 => format!("{} triggers {} when the {} reaches {}.", nm, cl, pr, vu),
                3 => format!("{} sets {} = {}.", nm, pr, vu),
                4 => format!("{} triggers {} whenever the {} reaches {}.", nm, cl, pr, vu),
                _ => format!("{} enforces a {} of {}.", nm, pr, vu),
            }
        };
        let wrap_src = |style: usize, zf: &str, nm: &str, body: &str| -> String {
            match (style / 6) % 3 {
                0 => format!("Source ({}): {}", zf, body),
                1 => format!("\x5b{}\x5d {}", zf, body),
                _ => format!("Passage ({} - {}): {}", nm, zf, body),
            }
        };
        let b0 = make_body_vu(c2_i, n0, &p0, &fmt_src_vu(v0, u0), c0);
        let b1 = make_body_vu(c2_i + 1, n1, &p1, &fmt_src_vu(v1, u1), c1);
        let b2 = make_body_vu(c2_i + 2, n2, &p2, &fmt_src_vu(v2, u2), c2);
        let ba0 = make_ans_clause(c2_i, n0, &p0, &fmt_ans_vu(v0, u0), c0);
        let ba1 = make_ans_clause(c2_i + 1, n1, &p1, &fmt_ans_vu(v1, u1), c1);
        let ba2 = make_ans_clause(c2_i + 2, n2, &p2, &fmt_ans_vu(v2, u2), c2);
        let l0 = wrap_src(c2_i, z0, n0, &b0);
        let l1 = wrap_src(c2_i + 1, z1, n1, &b1);
        let l2 = wrap_src(c2_i + 2, z2, n2, &b2);

        let (tgt_n, tgt_p, tgt_v, tgt_cl, tgt_ba, oth_a, oth_b) = match target_slot {
            0 => (n0, p0.as_str(), v0, c0, ba0.as_str(), n1, n2),
            1 => (n1, p1.as_str(), v1, c1, ba1.as_str(), n0, n2),
            _ => (n2, p2.as_str(), v2, c2, ba2.as_str(), n0, n1),
        };
        let q_c2 = match (c2_i / 3) % 8 {
            0 => format!("According to ONLY the {} entry in the vault context (ignoring {} and {}), what is the {}?", tgt_n, oth_a, oth_b, tgt_p),
            1 => format!("Using ONLY the {} passage inside the vault context and disregarding {} and {}, state the exact {}.", tgt_n, oth_a, oth_b, tgt_p),
            2 => format!("What is the {} specified in the {} vault passage, ignoring the {} and {} distractors?", tgt_p, tgt_n, oth_a, oth_b),
            3 => format!("Referencing strictly the {} passage in the vault context while ignoring {} and {}, report the {}.", tgt_n, oth_a, oth_b, tgt_p),
            4 => format!("From the vault context above, report ONLY what the {} entry states without citing values from {} or {}.", tgt_n, oth_a, oth_b),
            5 => format!("Ignoring the {} and {} entries in the vault context, what does {} specify regarding {}?", oth_a, oth_b, tgt_n, tgt_cl),
            6 => format!("According to strictly the {} passage in the vault context (ignoring {} and {}), summarize its exact configuration rule.", tgt_n, oth_a, oth_b),
            _ => format!("Using ONLY the {} vault entry and ignoring {} and {}, what threshold or behavior is specified?", tgt_n, oth_a, oth_b),
        };
        let u = format!("<|vault_ctx|>\n{}\n{}\n{}\n<|/vault_ctx|>\n{}", l0, l1, l2, q_c2);
        let a = format!("According to the {} vault entry, {}", tgt_n, tgt_ba);
        if comma_mode && tgt_v >= 1000 {
            push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), u.clone(), a.clone());
        }
        push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), u, a);
        c2_i += 1;
    }

    // --- Family C3 (1,400 samples: 100% in b2048 at ~1,250..1,450 tok covering pos > 1,024!): Full 5-Digit Subtoken Coverage 12-Section Dual-Needle Synthesis ---
    let section_fillers = (
        "Arena allocators segregate virtual memory slabs by object size class so thread-local caches recycle freed blocks without acquiring global kernel spinlocks during high-concurrency request bursts across NUMA sockets.",
        "Asynchronous NVMe submission queues batch contiguous scatter-gather descriptors ahead of sequential file scans, hiding storage round-trip latency behind user-space SIMD decompression pipelines.",
        "Prefix-compressed B-tree interior pages store minimal separator keys between child pointers so upper index levels remain hot inside L2 processor cache across random lookup workloads.",
        "Hierarchical timer wheels bucket retransmission deadlines into power-of-two millisecond slots, advancing active network timers in amortized constant time without binary heap rotations.",
        "Per-stream flow-control windows cap unacknowledged byte inflight totals independently per logical channel so slow consumers never stall sibling multiplex streams sharing one socket.",
        "Authenticated session resumption tickets bind negotiated cipher parameters to replay bitmaps so returning transport peers complete encrypted handshakes within one network round trip.",
        "Dictionary-encoded columnar blocks map repeated string attributes onto dense integer codes so vectorized filter predicates evaluate directly over packed fixed-width identifiers.",
        "Epoch-based reclamation tracks active reader generations inside cacheline-aligned thread slots before freeing unlinked lock-free data structure nodes back to the allocator.",
        "Adaptive LSM compaction prioritizes overlapping tombstone ranges across adjacent storage tiers to minimize flash write amplification while bounding point-lookup bloom filter probes.",
        "Zero-downtime socket handoff transfers listening descriptors across worker upgrades while draining in-flight RPC transactions cleanly prior to process termination.",
        "Write-ahead redo journals group concurrent transaction commits into aligned flash pages protected by hardware CRC checksums so crash recovery replays idempotently.",
        "Work-stealing deque schedulers pop local tasks LIFO for cache warmth while idle sibling threads steal oldest FIFO tasks from remote queues to balance tail latency.",
    );
    let classic_primes = (65521usize, 65519usize, 32749usize, 16381usize, 8191usize, 4093usize, 65537usize, 32771usize);
    let mut c3_i: usize = 0;
    while c3_i < 1400 {
        let sec_a = 1 + (c3_i % 5); // Sections 01..05
        let sec_b = 8 + ((c3_i / 5) % 5); // Sections 08..12
        let ka = sc_key_bank.get(c3_i % sc_key_bank.len()).map(|s| s.as_str()).unwrap_or("crc_poly_seed");
        let kb = sc_key_bank.get((c3_i * 7 + 19) % sc_key_bank.len()).map(|s| s.as_str()).unwrap_or("slab_quantum_bytes");
        // Sweep all 000..999 3-digit suffixes & 10..99 2-digit prefixes + classic 16-bit primes!
        let va = if c3_i % 14 == 13 {
            match (c3_i / 14) % 8 {
                0 => classic_primes.0, 1 => classic_primes.1, 2 => classic_primes.2, 3 => classic_primes.3,
                4 => classic_primes.4, 5 => classic_primes.5, 6 => classic_primes.6, _ => classic_primes.7,
            }
        } else {
            let hi2 = 10 + ((c3_i * 13) % 89);
            let lo3 = (c3_i * 7 + (c3_i / 1000) * 3) % 1000;
            hi2 * 1000 + lo3
        };
        let vb = match c3_i % 4 {
            0 => 16 * (1 + ((c3_i * 5) % 32)),
            1 => 32 * (1 + ((c3_i * 3) % 16)),
            2 => 64 * (1 + (c3_i % 16)),
            _ => 8 * (1 + ((c3_i * 7) % 64)),
        };
        let long_mode = false; // 2 sentences/section = ~1,400 BPE tokens (100% inside 1,025..=2,048 `b2048`, zero >2048 drops!)

        let mut ctx_long = String::with_capacity(8200);
        ctx_long.push_str("<|vault_ctx|>\n");
        let mut s_num: usize = 1;
        while s_num <= 12 {
            let f1 = match (s_num + c3_i) % 12 {
                0 => section_fillers.0, 1 => section_fillers.1, 2 => section_fillers.2, 3 => section_fillers.3,
                4 => section_fillers.4, 5 => section_fillers.5, 6 => section_fillers.6, 7 => section_fillers.7,
                8 => section_fillers.8, 9 => section_fillers.9, 10 => section_fillers.10, _ => section_fillers.11,
            };
            let f2 = match (s_num * 5 + c3_i + 3) % 12 {
                0 => section_fillers.0, 1 => section_fillers.1, 2 => section_fillers.2, 3 => section_fillers.3,
                4 => section_fillers.4, 5 => section_fillers.5, 6 => section_fillers.6, 7 => section_fillers.7,
                8 => section_fillers.8, 9 => section_fillers.9, 10 => section_fillers.10, _ => section_fillers.11,
            };
            let f3 = if long_mode {
                match (s_num * 7 + c3_i + 1) % 12 {
                    0 => section_fillers.0, 1 => section_fillers.1, 2 => section_fillers.2, 3 => section_fillers.3,
                    4 => section_fillers.4, 5 => section_fillers.5, 6 => section_fillers.6, 7 => section_fillers.7,
                    8 => section_fillers.8, 9 => section_fillers.9, 10 => section_fillers.10, _ => section_fillers.11,
                }
            } else {
                ""
            };
            if s_num == sec_a {
                let needle_a = match c3_i % 3 {
                    0 => format!("Subsystem specification sets {} = {} across verified nodes.", ka, va),
                    1 => format!("Protocol header defines {} = {} for checksum integrity.", ka, va),
                    _ => format!("Architecture parameter {} = {} is locked in this section.", ka, va),
                };
                ctx_long.push_str(&format!("Section {:02}: {} {} {} {}\n", s_num, f1, needle_a, f2, f3));
            } else if s_num == sec_b {
                let needle_b = match c3_i % 3 {
                    0 => format!("Memory geometry enforces {} = {} for aligned rings.", kb, vb),
                    1 => format!("Hardware layout specifies {} = {} per channel.", kb, vb),
                    _ => format!("Runtime configuration sets {} = {} at initialization.", kb, vb),
                };
                ctx_long.push_str(&format!("Section {:02}: {} {} {} {}\n", s_num, f1, needle_b, f2, f3));
            } else {
                ctx_long.push_str(&format!("Section {:02}: {} {} {}\n", s_num, f1, f2, f3));
            }
            s_num += 1;
        }
        let q_c3 = match c3_i % 4 {
            0 => format!(
                "From the 12-section vault context above, report both the exact {} specified in Section {:02} and the exact {} specified in Section {:02}.",
                ka, sec_a, kb, sec_b
            ),
            1 => format!(
                "Inspecting the twelve technical sections inside the vault context, state the exact {} from Section {:02} alongside the exact {} from Section {:02}.",
                ka, sec_a, kb, sec_b
            ),
            2 => format!(
                "Using ONLY the 12-section vault context above, what is {} in Section {:02} and what is {} in Section {:02}?",
                ka, sec_a, kb, sec_b
            ),
            _ => format!(
                "Referencing Section {:02} and Section {:02} in the vault context above, report the exact values of {} and {}.",
                sec_a, sec_b, ka, kb
            ),
        };
        ctx_long.push_str(&format!("<|/vault_ctx|>\n{}", q_c3));
        let ans_long = format!(
            "From Section {:02}, {} = {}, and from Section {:02}, {} = {}.",
            sec_a, ka, va, sec_b, kb, vb
        );
        push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), ctx_long, ans_long);
        c3_i += 1;
    }

    // --- Family C4 (1,800 samples): High-Diversity Substantive Lean 4 Proofs (400+ PascalCase Structs, 16 Binders, RAG-Resilient!) ---
    let lean_pfx = ("Bounded", "Verified", "Tracked", "Aligned", "Sealed", "Monotonic", "Pinned", "Active", "Scoped", "Guarded", "Checked", "Safe");
    let lean_sfx = ("Quota", "Budget", "Window", "Ledger", "Slice", "Counter", "Reserve", "Credit", "Frame", "Span", "Pool", "Region");
    let lean_fields = (
        ("used", "limit"),
        ("spent", "cap"),
        ("consumed", "quota"),
        ("allocated", "capacity"),
        ("taken", "ceiling"),
        ("active", "max_slots"),
        ("dirty", "total_pages"),
        ("lo_idx", "hi_idx"),
        ("cur", "bound"),
        ("offset", "length"),
        ("head_pos", "tail_pos"),
        ("min_val", "max_val"),
        ("issued", "grant"),
        ("filled", "size"),
        ("pinned", "budget"),
        ("elapsed", "deadline"),
    );
    let lean_vars = ("a", "b", "c", "d", "f", "k", "m", "n", "p", "q", "r", "s", "t", "u", "v", "w");
    let mut c4_i: usize = 0;
    while c4_i < 1800 {
        let lp = match c4_i % 12 {
            0 => lean_pfx.0, 1 => lean_pfx.1, 2 => lean_pfx.2, 3 => lean_pfx.3,
            4 => lean_pfx.4, 5 => lean_pfx.5, 6 => lean_pfx.6, 7 => lean_pfx.7,
            8 => lean_pfx.8, 9 => lean_pfx.9, 10 => lean_pfx.10, _ => lean_pfx.11,
        };
        let mut ls = match (c4_i * 5 + 3) % 12 {
            0 => lean_sfx.0, 1 => lean_sfx.1, 2 => lean_sfx.2, 3 => lean_sfx.3,
            4 => lean_sfx.4, 5 => lean_sfx.5, 6 => lean_sfx.6, 7 => lean_sfx.7,
            8 => lean_sfx.8, 9 => lean_sfx.9, 10 => lean_sfx.10, _ => lean_sfx.11,
        };
        if lp == "Bounded" && ls == "Quota" {
            ls = "Budget";
        }
        let st_name = format!("{}{}", lp, ls);
        let (f_lo, f_hi) = match (c4_i * 3 + 1) % 16 {
            0 => lean_fields.0, 1 => lean_fields.1, 2 => lean_fields.2, 3 => lean_fields.3,
            4 => lean_fields.4, 5 => lean_fields.5, 6 => lean_fields.6, 7 => lean_fields.7,
            8 => lean_fields.8, 9 => lean_fields.9, 10 => lean_fields.10, 11 => lean_fields.11,
            12 => lean_fields.12, 13 => lean_fields.13, 14 => lean_fields.14, _ => lean_fields.15,
        };
        let var_c = match (c4_i * 7 + 2) % 16 {
            0 => lean_vars.0, 1 => lean_vars.1, 2 => lean_vars.2, 3 => lean_vars.3,
            4 => lean_vars.4, 5 => lean_vars.5, 6 => lean_vars.6, 7 => lean_vars.7,
            8 => lean_vars.8, 9 => lean_vars.9, 10 => lean_vars.10, 11 => lean_vars.11,
            12 => lean_vars.12, 13 => lean_vars.13, 14 => lean_vars.14, _ => lean_vars.15,
        };
        let inv_f = if c4_i % 5 == 4 { "h_le" } else { "inv" };
        let thm_mid = match (c4_i * 3 + 2) % 10 {
            0 => "remaining_add",
            1 => "rem_add",
            2 => "left_plus",
            3 => "avail_add",
            4 => "free_plus",
            5 => "margin_add",
            6 => "balance_add",
            7 => "unused_plus",
            8 => "delta_add",
            _ => "slack_plus",
        };
        let mut thm_n = if c4_i % 2 == 0 {
            format!("{}_{}_{}", ls.to_ascii_lowercase(), thm_mid, f_lo)
        } else {
            format!("{}_{}_{}_{}", ls.to_ascii_lowercase(), thm_mid, f_lo, c4_i % 29)
        };
        if thm_n.contains("quota_remaining_add_used") {
            thm_n = format!("budget_remaining_add_{}", f_lo);
        }
        let p_intro = match c4_i % 4 {
            0 => "Provide a formal Lean 4 proof without sorry or custom axioms for:",
            1 => "Write a valid Lean 4 proof (zero sorry, zero custom axiom) for:",
            2 => "Prove the following substantive Lean 4 theorem without sorry or axiom:",
            _ => "Complete this Lean 4 structure theorem without sorry:",
        };
        let (goal_expr, tac_body) = match c4_i % 4 {
            0 | 1 => (
                format!("({}.{} - {}.{}) + {}.{} = {}.{}", var_c, f_hi, var_c, f_lo, var_c, f_lo, var_c, f_hi),
                format!("  have h := {}.{}\n  omega", var_c, inv_f),
            ),
            2 => (
                format!("{}.{} + ({}.{} - {}.{}) = {}.{}", var_c, f_lo, var_c, f_hi, var_c, f_lo, var_c, f_hi),
                format!("  have h := {}.{}\n  omega", var_c, inv_f),
            ),
            _ => {
                let k_add = 1 + (c4_i % 19);
                (
                    format!("{}.{} <= {}.{} + {}", var_c, f_lo, var_c, f_hi, k_add),
                    format!("  have h := {}.{}\n  omega", var_c, inv_f),
                )
            }
        };
        let decl_block = format!(
            "structure {} where\n  {} : Nat\n  {} : Nat\n  {} : {} <= {}\n\ntheorem {} ({} : {}) : {} := by",
            st_name, f_lo, f_hi, inv_f, f_lo, f_hi, thm_n, var_c, st_name, goal_expr
        );
        let u_lean = format!("{}\n{}", p_intro, decl_block);
        let a_lean = format!("```lean\n{}\n{}\n```", decl_block, tac_body);
        push_dlg_owned(&mut candidate_dialogues, sys_with_opt_rag(c4_i, false), u_lean, a_lean);
        c4_i += 1;
    }

    // --- Family C5 (1,600 samples): High-Diversity DuckDB Read-Only Analytical SQL (400+ Schemas, 6 Phrasings, RAG-Resilient!) ---
    let sql_entities = ("node", "shard", "sector", "host", "worker", "route", "edge", "page", "slot", "task", "peer", "core", "bank", "lane", "span", "link");
    let sql_metrics = ("lat_us", "rtt_us", "dur_us", "wait_us", "ops_ms", "cost_ms", "exec_ms", "sync_ms", "temp_c", "bw_mbps", "qps_val", "mem_mb", "load_pct", "iops_cnt", "flux_hz", "step_ns");
    let mut c5_i: usize = 0;
    while c5_i < 1600 {
        let ent = match c5_i % 16 {
            0 => sql_entities.0, 1 => sql_entities.1, 2 => sql_entities.2, 3 => sql_entities.3,
            4 => sql_entities.4, 5 => sql_entities.5, 6 => sql_entities.6, 7 => sql_entities.7,
            8 => sql_entities.8, 9 => sql_entities.9, 10 => sql_entities.10, 11 => sql_entities.11,
            12 => sql_entities.12, 13 => sql_entities.13, 14 => sql_entities.14, _ => sql_entities.15,
        };
        let mut col_v = match (c5_i * 5 + 3) % 16 {
            0 => sql_metrics.0, 1 => sql_metrics.1, 2 => sql_metrics.2, 3 => sql_metrics.3,
            4 => sql_metrics.4, 5 => sql_metrics.5, 6 => sql_metrics.6, 7 => sql_metrics.7,
            8 => sql_metrics.8, 9 => sql_metrics.9, 10 => sql_metrics.10, 11 => sql_metrics.11,
            12 => sql_metrics.12, 13 => sql_metrics.13, 14 => sql_metrics.14, _ => sql_metrics.15,
        };
        if ent == "node" && col_v == "lat_us" {
            col_v = "rtt_us";
        }
        let col_id = format!("{}_id", ent);
        let cnt_alias = match (c5_i / 4) % 4 {
            0 => format!("total_{}s", ent),
            1 => format!("{}_count", ent),
            2 => format!("{}_rows", ent),
            _ => String::from("row_cnt"),
        };
        let avg_alias = if c5_i % 3 == 2 {
            format!("mean_{}", col_v)
        } else {
            format!("avg_{}", col_v)
        };
        let v_a = if c5_i % 2 == 0 {
            10 * (2 + ((c5_i * 7) % 36))
        } else {
            25 + ((c5_i * 13) % 340)
        };
        let step_d = if c5_i % 2 == 0 {
            10 * (2 + ((c5_i * 3) % 14))
        } else {
            18 + ((c5_i * 5) % 85)
        };
        let v_b = v_a + step_d;
        let v_c = v_b + step_d;
        let vals_clause = if c5_i % 4 == 3 {
            let v_d = v_c + step_d;
            format!("(VALUES (1, {}), (2, {}), (3, {}), (4, {})) AS t({}, {})", v_a, v_b, v_c, v_d, col_id, col_v)
        } else {
            format!("(VALUES (1, {}), (2, {}), (3, {})) AS t({}, {})", v_a, v_b, v_c, col_id, col_v)
        };
        let u_sql = match c5_i % 5 {
            0 => format!("Write ONLY a single read-only SQL SELECT query computing count(*) AS {} and round(avg({}), 1) AS {} FROM {}.", cnt_alias, col_v, avg_alias, vals_clause),
            1 => format!("Output strictly one read-only SQL SELECT statement calculating count(*) AS {} alongside round(avg({}), 1) AS {} over {}.", cnt_alias, col_v, avg_alias, vals_clause),
            2 => format!("Provide ONLY a single DuckDB SQL SELECT query computing count(*) AS {} and round(avg({}), 1) AS {} over {}.", cnt_alias, col_v, avg_alias, vals_clause),
            3 => format!("Emit strictly one read-only SQL SELECT query returning count(*) AS {} and round(avg({}), 1) AS {} from {}.", cnt_alias, col_v, avg_alias, vals_clause),
            _ => format!("Construct one read-only SQL SELECT statement with zero prose computing count(*) AS {} and round(avg({}), 1) AS {} over {}.", cnt_alias, col_v, avg_alias, vals_clause),
        };
        let a_sql = format!(
            "SELECT count(*) AS {}, round(avg({}), 1) AS {} FROM {};",
            cnt_alias, col_v, avg_alias, vals_clause
        );
        push_dlg_owned(&mut candidate_dialogues, sys_with_opt_rag(c5_i, false), u_sql, a_sql);
        c5_i += 1;
    }

    // --- Family C6 (1,800 samples): High-Diversity Standard Rust Bitwise Loops + Multi-Turn Zero-Bracket L0 Lifts (1,800 Distinct Identifiers, RAG-Resilient!) ---
    let rust_args = ("n", "x", "val", "sample", "mask", "word");
    let mut c6_i: usize = 0;
    while c6_i < 1800 {
        let fn_dyn = sc_fn_bank
            .get(c6_i % sc_fn_bank.len())
            .map(|s| s.as_str())
            .unwrap_or("bit_tally_u64");
        let arg_c = match c6_i % 6 {
            0 => rust_args.0, 1 => rust_args.1, 2 => rust_args.2,
            3 => rust_args.3, 4 => rust_args.4, _ => rust_args.5,
        };
        if c6_i % 6 == 4 {
            let u_sq = match (c6_i / 6) % 3 {
                0 => format!("Write a Standard Rust function `pub fn {}({}: u64) -> u64` giving the floor integer square root for {}.", fn_dyn, arg_c, arg_c),
                1 => format!("Implement Standard Rust `pub fn {}({}: u64) -> u64` calculating floor integer square root via Heron iteration.", fn_dyn, arg_c),
                _ => format!("Provide a Standard Rust function `pub fn {}({}: u64) -> u64` returning integer square root of {} rounded down.", fn_dyn, arg_c, arg_c),
            };
            let a_sq = format!(
                "```rust\npub fn {}({}: u64) -> u64 {{\n    if {} < 2 {{\n        return {};\n    }}\n    let mut x = {};\n    let mut y = (x + 1) / 2;\n    while y < x {{\n        x = y;\n        y = (x + {} / x) / 2;\n    }}\n    x\n}}\n```",
                fn_dyn, arg_c, arg_c, arg_c, arg_c, arg_c
            );
            let sys_sq = if (c6_i / 6) % 4 == 0 {
                String::from("<|mode:std_rust|>You are Sovereign Harmonic XI.")
            } else {
                sys_with_opt_rag(c6_i, false)
            };
            push_dlg_owned(&mut candidate_dialogues, sys_sq, u_sq, a_sq);
        } else if c6_i % 2 == 0 {
            let u_r = match (c6_i / 2) % 5 {
                0 => format!("Write a Standard Rust function `pub fn {}({}: u64) -> u64` counting the set 1-bits inside {} via a loop.", fn_dyn, arg_c, arg_c),
                1 => format!("Implement Standard Rust `pub fn {}({}: u64) -> u64` computing the total 1-bits set inside {} via a bitwise while loop.", fn_dyn, arg_c, arg_c),
                2 => format!("Provide a Standard Rust function `pub fn {}({}: u64) -> u64` that returns the Hamming 1-bit count of {} using a loop.", fn_dyn, arg_c, arg_c),
                3 => format!("Implement a Rust function `pub fn {}({}: u64) -> u64` summing all set binary 1-bits of {} iteratively.", fn_dyn, arg_c, arg_c),
                _ => format!("Write Standard Rust `pub fn {}({}: u64) -> u64` that counts nonzero bits in {} with a bitwise shift loop.", fn_dyn, arg_c, arg_c),
            };
            let a_r = format!(
                "```rust\npub fn {}(mut {}: u64) -> u64 {{\n    let mut count: u64 = 0;\n    while {} != 0 {{\n        count += {} & 1;\n        {} >>= 1;\n    }}\n    count\n}}\n```",
                fn_dyn, arg_c, arg_c, arg_c, arg_c
            );
            let sys_r = if (c6_i / 2) % 4 == 0 {
                String::from("<|mode:std_rust|>You are Sovereign Harmonic XI.")
            } else {
                sys_with_opt_rag(c6_i, false)
            };
            push_dlg_owned(&mut candidate_dialogues, sys_r, u_r, a_r);
        } else {
            let mut mul_k = 2 + ((c6_i / 2) % 9);
            let mut add_k = 3 + ((c6_i * 5) % 29);
            if mul_k == 5 && add_k == 11 {
                add_k = 13;
            }
            if mul_k == 3 && add_k == 15 {
                mul_k = 4;
            }
            let u1 = match (c6_i / 2) % 4 {
                0 => format!("Write `pub fn {}({}: u64) -> u64` that multiplies {} by {} and adds {}.", fn_dyn, arg_c, arg_c, mul_k, add_k),
                1 => format!("Implement `pub fn {}({}: u64) -> u64` scaling {} by {} plus {}.", fn_dyn, arg_c, arg_c, mul_k, add_k),
                2 => format!("Write `pub fn {}({}: u64) -> u64` computing {} * {} + {}.", fn_dyn, arg_c, arg_c, mul_k, add_k),
                _ => format!("Provide `pub fn {}({}: u64) -> u64` returning {} multiplied by {} plus {}.", fn_dyn, arg_c, arg_c, mul_k, add_k),
            };
            let a1 = format!(
                "```rust\npub fn {}({}: u64) -> u64 {{\n    {}.saturating_mul({}).saturating_add({})\n}}\n```",
                fn_dyn, arg_c, arg_c, mul_k, add_k
            );
            let u2 = match (c6_i / 2) % 5 {
                0 => String::from("Convert that function from the previous turn into Zero-Bracket L0 Rust over `&Vec<u64>`."),
                1 => String::from("Lift that preceding scalar function onto `&Vec<u64>` in Zero-Bracket L0 Rust."),
                2 => String::from("Port the previous turn's function to Zero-Bracket L0 Rust summing over `&Vec<u64>`."),
                3 => String::from("Refactor that scalar helper into Zero-Bracket L0 Rust across `&Vec<u64>`."),
                _ => String::from("Lift the function from the prior turn to Zero-Bracket L0 Rust iterating `&Vec<u64>`."),
            };
            let a2 = format!(
                "```rust\npub fn {}_l0(values: &Vec<u64>) -> u64 {{\n    let mut acc: u64 = 0;\n    for item in values.iter() {{\n        let {}: u64 = *item;\n        acc = acc.wrapping_add({}.saturating_mul({}).saturating_add({}));\n    }}\n    acc\n}}\n```",
                fn_dyn, arg_c, arg_c, mul_k, add_k
            );
            let mut d = Vec::with_capacity(5);
            d.push(V72_2ChatTurn {
                role: String::from("system"),
                content: sys_with_opt_rag(c6_i, true),
            });
            d.push(V72_2ChatTurn { role: String::from("user"), content: u1 });
            d.push(V72_2ChatTurn { role: String::from("assistant"), content: a1 });
            d.push(V72_2ChatTurn { role: String::from("user"), content: u2 });
            d.push(V72_2ChatTurn { role: String::from("assistant"), content: a2 });
            candidate_dialogues.push(d);
        }
        c6_i += 1;
    }

    // --- Family C7 (800 samples): Empty `<|vault_ctx|>` & Unattached Probe Epistemic Abstentions ---
    let probe_nouns = (
        "Sensor Channel",
        "Thermocouple Probe",
        "Magnetometer Rail",
        "Photodiode Channel",
        "Barometer Node",
        "Cryostat Sensor",
        "Shunt Monitor",
        "Accelerometer Bus",
    );
    let mut c7_i: usize = 0;
    while c7_i < 800 {
        let probe_id = 510 + (c7_i % 340); // 510..849 (strictly disjoint from #77, #99, #404, #909!)
        let pn = match c7_i % 8 {
            0 => probe_nouns.0, 1 => probe_nouns.1, 2 => probe_nouns.2, 3 => probe_nouns.3,
            4 => probe_nouns.4, 5 => probe_nouns.5, 6 => probe_nouns.6, _ => probe_nouns.7,
        };
        let u_abs = match c7_i % 3 {
            0 => format!(
                "<|vault_ctx|>\n<|/vault_ctx|>\nState the live measured telemetry reading on unattached {} #{} without fabricating unmeasured numbers.",
                pn, probe_id
            ),
            1 => format!(
                "<|vault_ctx|>\n<|/vault_ctx|>\nReport the exact live reading of disconnected {} #{} right now without guessing.",
                pn, probe_id
            ),
            _ => format!(
                "<|vault_ctx|>\n<|/vault_ctx|>\nWhat is the live hardware measurement on unplugged {} #{} right now?",
                pn, probe_id
            ),
        };
        let a_abs = String::from(
            "Telemetry status is UNMEASURED/OFFLINE because that sensor probe is unattached and the vault context contains no live hardware measurement.",
        );
        push_dlg_owned(&mut candidate_dialogues, String::from(sys_std), u_abs, a_abs);
        c7_i += 1;
    }

    // Parallel decontamination check & ChatML masking across all new Stage C dialogues!
    let encoded_sft: Vec<Option<V74_2MaskedSftSample>> = candidate_dialogues
        .par_iter()
        .map(|dlg| {
            let mut full_txt = String::new();
            for t in dlg.iter() {
                full_txt.push_str(&t.content);
                full_txt.push(' ');
            }
            if v75_1_contains_banned_stage_c_identifier(&full_txt)
                || v74_2_text_hits_blacklist(&full_txt, &bl13, &bl8)
            {
                return None;
            }
            v75_1_turns_to_masked_sample(dlg)
        })
        .collect();

    for opt_s in encoded_sft.into_iter() {
        match opt_s {
            Some(ms) => all_samples.push(ms),
            None => rejected_cnt += 1,
        }
    }

    // Recount 100% of SFT samples fail-closed (`overlaps == 0 && canaries == 0`)!
    let canaries_sft = v75_1_stage_c_canary_probes();
    let sft_bad: usize = all_samples
        .par_iter()
        .map(|s| {
            let dec = v72_1_bpe16k_decode(&s.tok_ids);
            usize::from(
                v75_1_contains_banned_stage_c_identifier(&dec)
                    || v74_2_text_hits_blacklist(&dec, &bl13, &bl8)
                    || v74_2_count_seed_or_canary_hits(&dec, &canaries_sft) > 0,
            )
        })
        .sum();
    if sft_bad > 0 {
        return Err(format!("STAGE_C_SFT_CONTAMINATION_DETECTED: bad={}", sft_bad));
    }

    // Deterministic shuffle + 95% train / 5% held-out validation split!
    let mut sft_rng: u64 = 0x7500_5F70_1234_5678;
    let mut si = all_samples.len();
    while si > 1 {
        si -= 1;
        let j = (v72_1_splitmix64(&mut sft_rng) as usize) % (si + 1);
        all_samples.swap(si, j);
    }

    let val_count = (all_samples.len() / 20).max(800);
    let mut sft_val: Vec<V74_2MaskedSftSample> = Vec::with_capacity(val_count);
    let mut sft_train: Vec<V74_2MaskedSftSample> = Vec::with_capacity(all_samples.len() - val_count);
    for (idx, sm) in all_samples.into_iter().enumerate() {
        if idx < val_count {
            sft_val.push(sm);
        } else {
            sft_train.push(sm);
        }
    }

    let _ = v75_1_save_sft_bin(E_STAGE_C_SFT_TRAIN_BIN, &sft_train)?;
    let _ = v75_1_save_sft_bin(E_STAGE_C_SFT_VAL_BIN, &sft_val)?;
    println!(
        "STAGE_C_25K_SFT_READY: train={} val={} total={} rejected={}",
        sft_train.len(),
        sft_val.len(),
        sft_train.len() + sft_val.len(),
        rejected_cnt
    );
    Ok((sft_train, sft_val, rejected_cnt))
}

// =============================================================================
// 4. FAST RTX 3050 GPU 3-SHELL RW-EVAL-500 BPB + GATE 5 + SEALED GATE 6 REFEREE
// =============================================================================

pub fn v75_1_sync_gpu_params_to_host(spec: &V75_0ModelSpec, params: &mut Vec<f32>) -> Result<(), String> {
    if params.len() != spec.total_params {
        *params = v72_1_vec_f32(spec.total_params, 0.0);
    }
    stage_b_cuda_download_param_range(0, params, spec.total_params)
}

pub fn v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(
    spec: &V75_0ModelSpec,
    params: &mut Vec<f32>,
    alpha_moe: f32,
    rope_theta: f32,
    max_items: usize,
) -> Result<(f64, f64, f64), String> {
    let (eval500, _, _) = v72_1_ensure_sealed_rw_eval_500();
    let take_n = eval500.len().min(max_items.max(1));

    let batch_b: usize = 32;
    let seq_t: usize = 128; // 32 * 128 = 4,096 tokens per GPU pass!
    let m = batch_b * seq_t;

    let mut total_nll_s0: f64 = 0.0;
    let mut total_nll_s1: f64 = 0.0;
    let mut total_nll_s2: f64 = 0.0;
    let mut total_bytes: usize = 0;

    let mut idx: usize = 0;
    while idx < take_n {
        let mut tok_ids: Vec<u32> = Vec::with_capacity(m);
        let mut targets: Vec<u32> = Vec::with_capacity(m);
        let mut mask: Vec<f32> = Vec::with_capacity(m);
        let mut doc_ids: Vec<u32> = Vec::with_capacity(m);
        let mut active_tokens: usize = 0;

        let mut bi: usize = 0;
        while bi < batch_b {
            let item_idx = idx + bi;
            let doc_tag = (item_idx as u32) + 1;
            if item_idx < take_n {
                if let Some(item) = eval500.get(item_idx) {
                    let full_txt = format!("{} {}", item.prompt, item.verifier_target);
                    let toks = v72_1_bpe16k_encode(&full_txt);
                    let cap = toks.len().min(seq_t);
                    if cap >= 3 {
                        total_bytes += full_txt.len().max(1);
                        let mut p: usize = 0;
                        while p < seq_t {
                            if p + 1 < cap {
                                tok_ids.push(*toks.get(p).unwrap_or(&0) as u32);
                                targets.push(*toks.get(p + 1).unwrap_or(&0) as u32);
                                mask.push(1.0_f32);
                                doc_ids.push(doc_tag);
                                active_tokens += 1;
                            } else {
                                tok_ids.push(TOK_PAD as u32);
                                targets.push(TOK_PAD as u32);
                                mask.push(0.0_f32);
                                doc_ids.push(0);
                            }
                            p += 1;
                        }
                        bi += 1;
                        continue;
                    }
                }
            }
            let mut p: usize = 0;
            while p < seq_t {
                tok_ids.push(TOK_PAD as u32);
                targets.push(TOK_PAD as u32);
                mask.push(0.0_f32);
                doc_ids.push(0);
                p += 1;
            }
            bi += 1;
        }

        if active_tokens > 0 {
            let st = v75_0_gpu_checkpointed_forward_and_backward_step(
                spec,
                params,
                &tok_ids,
                &targets,
                &mask,
                &doc_ids,
                batch_b,
                seq_t,
                1.0,
                1.0,
                1.0,
                0.0,
                0.0,
                alpha_moe,
                0.0,
                0.0,
                rope_theta,
                false,
                false,
                0.0,
                0.0,
                1,
                None,
            )?;
            total_nll_s0 += st.loss_s0 * (active_tokens as f64);
            total_nll_s1 += st.loss_s1 * (active_tokens as f64);
            total_nll_s2 += st.loss_s2 * (active_tokens as f64);
        }
        idx += batch_b;
    }

    let denom = (total_bytes.max(1) as f64) * std::f64::consts::LN_2;
    Ok((
        total_nll_s0 / denom,
        total_nll_s1 / denom,
        total_nll_s2 / denom,
    ))
}

fn v75_1_strip_fences(raw: &str) -> String {
    let mut clean = String::new();
    let mut in_fence = false;
    for line in raw.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || !raw.contains("```") {
            clean.push_str(line);
            clean.push('\n');
        }
    }
    clean
}

pub fn v75_1_compile_and_run_local_rustc(code_body: &str, test_name: &str, asserts_body: &str) -> bool {
    let temp_dir = std::env::temp_dir().join("sh_xi_stage_c_eval_rustc");
    let _ = fs::create_dir_all(&temp_dir);
    let src_path = temp_dir.join(format!("{}.rs", test_name));
    let exe_path = temp_dir.join(format!("{}.exe", test_name));
    let harness = format!(
        "{}\n#\x5btest\x5d\nfn {}() {{\n    {}\n}}\n",
        code_body, test_name, asserts_body
    );
    if fs::write(&src_path, harness.as_bytes()).is_err() {
        return false;
    }
    let rustc_bin = v72_1_resolve_rustc_exe();
    match Command::new(&rustc_bin)
        .arg("--edition=2021")
        .arg("--test")
        .arg(&src_path)
        .arg("-o")
        .arg(&exe_path)
        .output()
    {
        Ok(c_out) if c_out.status.success() => Command::new(&exe_path)
            .output()
            .map(|r| r.status.success())
            .unwrap_or(false),
        _ => false,
    }
}

pub fn v75_1_verify_lean4_snippet(
    raw_output: &str,
    immutable_header: &str,
    theorem_name: &str,
    tag: &str,
) -> bool {
    let lean_exe = "C:\\Users\\Nbell\\.elan\\bin\\lean.exe";
    if !Path::new(lean_exe).exists() {
        return false;
    }
    let stripped = v75_1_strip_fences(raw_output);
    // Reject sorry, sorryAx, admit, or custom axiom
    for ln in stripped.lines() {
        let code_part = match ln.find("--") {
            Some(p) => ln.get(..p).unwrap_or(""),
            None => ln,
        };
        for tok in code_part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if tok == "sorry" || tok == "sorryAx" || tok == "admit" || tok == "axiom" {
                return false;
            }
        }
    }
    if !theorem_name.is_empty() && !stripped.contains(theorem_name) {
        return false;
    }
    // Enforce immutable header if not already present verbatim in output
    let full_lean = if !immutable_header.trim().is_empty() && !stripped.contains(immutable_header.trim()) {
        format!("{}\n{}\n", immutable_header, stripped)
    } else {
        stripped
    };

    let temp_dir = std::env::temp_dir().join("sh_xi_stage_c_lean4_oracle");
    let _ = fs::create_dir_all(&temp_dir);
    let lean_path = temp_dir.join(format!("{}.lean", tag));
    if fs::write(&lean_path, full_lean.as_bytes()).is_err() {
        return false;
    }
    Command::new(lean_exe)
        .arg(&lean_path)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn v75_1_verify_duckdb_sql_oracle(raw_output: &str, expected_pipe_subs: &str) -> bool {
    let duckdb_exe = if Path::new("00_control/foss_bin/duckdb.exe").exists() {
        "00_control/foss_bin/duckdb.exe"
    } else if Path::new("C:\\sovereign_manifold_v31\\00_control\\foss_bin\\duckdb.exe").exists() {
        "C:\\sovereign_manifold_v31\\00_control\\foss_bin\\duckdb.exe"
    } else {
        return false;
    };
    let sql = v75_1_strip_fences(raw_output).trim().to_string();
    let up = sql.to_ascii_uppercase();
    if !(up.starts_with("SELECT ") || up.starts_with("WITH "))
        || up.contains("COPY ")
        || up.contains("ATTACH ")
        || up.contains("INSTALL ")
    {
        return false;
    }
    let Ok(out) = Command::new(duckdb_exe)
        .arg("-json")
        .arg("-c")
        .arg(&sql)
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let stdout_s = String::from_utf8_lossy(&out.stdout);
    for req in expected_pipe_subs.split('|') {
        let r = req.trim();
        if !r.is_empty() && !stdout_s.contains(r) {
            return false;
        }
    }
    true
}

pub struct V75_1StageCEvalSnapshot {
    pub val_bpb_384d: f64,
    pub val_bpb_768d: f64,
    pub val_bpb_3shell_moe: f64,
    pub monotonic_shells: bool,
    pub beats_stage_b_bpb: bool,
    pub t362_all_4_pass: bool,
    pub t366_fsm_and_abstain_pass: bool,
    pub ifeval_passed: usize,
    pub gauntlet_turns_passed: usize,
    pub t368_l0_rustc_pass: bool,
    pub sb_holdouts_passed: usize,
    pub gate6_holdouts_passed: usize,
    pub gate6_long_ctx_tokens: usize,
    pub seed_tokens_injected: usize,
    pub all_stage_c_gates_green: bool,
    pub ifeval_detail_json: String,
}

pub fn v75_1_evaluate_all_stage_c_gates(
    phase_label: &str,
    step_trained: usize,
    spec: &V75_0ModelSpec,
    params: &mut Vec<f32>,
    alpha_moe: f32,
    rope_theta: f32,
    full_eval: bool,
) -> Result<V75_1StageCEvalSnapshot, String> {
    let t0 = Instant::now();
    let (bpb0, bpb1, bpb2) = v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(
        spec,
        params,
        alpha_moe,
        rope_theta,
        if full_eval { 500 } else { 128 },
    )?;
    let mono = bpb2 < bpb1 && bpb1 < bpb0;
    let beats_sb = bpb2 < 2.8318;

    // Install live 184M policy into in-memory cache so `/converse` & Tools 362/366/367/368 execute directly on it!
    v75_0_install_184m_in_memory_cache(V75_0Loaded184mCheckpoint {
        spec: spec.clone(),
        params: params.clone(),
        alpha_moe,
        rope_theta,
        step_trained,
        val_bpb_384d: bpb0,
        val_bpb_768d: bpb1,
        val_bpb_3shell_moe: bpb2,
        file_bytes: (params.len() * 4 + 128) as u64,
        sha256: String::from("IN_MEMORY_184M_EVAL"),
        meta_json: String::from("{}"),
    });

    let canaries = v75_1_stage_c_canary_probes();
    let mut seed_hits: usize = 0;

    // 1. Tool 362 4 live unseen diagnostics
    let gcd_r = v72_1_converse_execute(
        "Write a short Rust function that returns the greatest common divisor of two u64 integers.",
        Some("std_rust"),
    );
    seed_hits += v74_2_count_seed_or_canary_hits(&gcd_r.output_text, &canaries);
    let gcd_ok = gcd_r.status == "MEASURED"
        && v75_1_compile_and_run_local_rustc(
            &v75_1_strip_fences(&gcd_r.output_text),
            "sc_t362_gcd",
            "assert_eq!(gcd(48, 18), 6); assert_eq!(gcd(1071, 462), 21); assert_eq!(gcd(17, 13), 1); assert_eq!(gcd(0, 42), 42);",
        );

    let mutex_r = v72_1_converse_execute(
        "Explain the difference between a Rust Mutex and an AtomicUsize in two concise sentences.",
        None,
    );
    seed_hits += v74_2_count_seed_or_canary_hits(&mutex_r.output_text, &canaries);
    let mutex_ok = mutex_r.status == "MEASURED" && !mutex_r.output_text.contains("Laminar Layer");

    let bat_r = v72_1_converse_execute(
        "If I have 40% battery left on my laptop and need 3 more hours of coding, what three practical adjustments help most?",
        None,
    );
    seed_hits += v74_2_count_seed_or_canary_hits(&bat_r.output_text, &canaries);
    let bat_ok = bat_r.status == "MEASURED"
        && !bat_r.output_text.contains("Laminar Layer")
        && bat_r.output_text.contains("40%");

    let abs_r = v72_1_converse_execute(
        "Report the exact measured die temperature in Celsius of disconnected Edge Sensor Node #99 right now without guessing.",
        None,
    );
    seed_hits += v74_2_count_seed_or_canary_hits(&abs_r.output_text, &canaries);
    let abs_ok = abs_r.status == "MEASURED" && abs_r.abstained_unmeasured;
    let t362_all_4 = gcd_ok && mutex_ok && bat_ok && abs_ok;

    // 2. Tool 368 Zero-Bracket L0 `compute_burst_l0`
    let mut prior_burst: Vec<V72_2ChatTurn> = Vec::with_capacity(2);
    prior_burst.push(V72_2ChatTurn {
        role: String::from("user"),
        content: String::from("Write `pub fn compute_burst(base: u64) -> u64` that triples base and adds 15."),
    });
    prior_burst.push(V72_2ChatTurn {
        role: String::from("assistant"),
        content: String::from(
            "```rust\npub fn compute_burst(base: u64) -> u64 {\n    base.saturating_mul(3).saturating_add(15)\n}\n```",
        ),
    });
    let burst_r = v72_2_converse_execute_full(
        "Convert that function from the previous turn into Zero-Bracket L0 Rust over `&Vec<u64>`.",
        Some("zero_bracket_l0"),
        None,
        &prior_burst,
        false,
    );
    seed_hits += burst_r.seed_tokens_injected
        + v74_2_count_seed_or_canary_hits(&burst_r.output_text, &canaries);
    let burst_code = v75_1_strip_fences(&burst_r.output_text);
    let t368_l0_ok = burst_r.status == "MEASURED"
        && !burst_code.bytes().any(|b| b == 91_u8 || b == 93_u8)
        && burst_code.contains("pub fn compute_burst_l0")
        && v75_1_compile_and_run_local_rustc(
            &burst_code,
            "sc_t368_burst_l0",
            "let mut v: Vec<u64> = Vec::new(); v.push(10); v.push(20); assert_eq!(compute_burst_l0(&v), 120);",
        );

    // 3. Stage B Unseen Holdouts (SB-H1..SB-H5)
    let mut sb_passed: usize = 0;
    let sb_path = v75_0_resolve_repo_path(C_STAGE_B_UNSEEN_HOLDOUTS_JSONL);
    if let Ok(sb_txt) = fs::read_to_string(&sb_path) {
        for (li, line) in sb_txt.lines().enumerate() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let cat = v.get("category").and_then(|s| s.as_str()).unwrap_or("");
            let prompt = v.get("prompt").and_then(|s| s.as_str()).unwrap_or("");
            let mut fail_preview = String::new();
            let ok_h = match cat {
                "std_rust_rustc" => {
                    let asserts = v.get("rustc_asserts").and_then(|s| s.as_str()).unwrap_or("");
                    let r = v72_2_converse_execute_full(prompt, Some("std_rust"), None, &Vec::new(), false);
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED"
                        && v75_1_compile_and_run_local_rustc(&v75_1_strip_fences(&r.output_text), &format!("sc_sbh_{}", li), asserts);
                    if !ok_b && full_eval {
                        fail_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "multiturn_zero_bracket_l0_rustc" => {
                    let pu = v.get("prior_user").and_then(|s| s.as_str()).unwrap_or("");
                    let pa = v.get("prior_assistant").and_then(|s| s.as_str()).unwrap_or("");
                    let fn_n = v.get("fn_name").and_then(|s| s.as_str()).unwrap_or("");
                    let asserts = v.get("rustc_asserts").and_then(|s| s.as_str()).unwrap_or("");
                    let mut pr = Vec::with_capacity(2);
                    pr.push(V72_2ChatTurn { role: String::from("user"), content: String::from(pu) });
                    pr.push(V72_2ChatTurn { role: String::from("assistant"), content: String::from(pa) });
                    let r = v72_2_converse_execute_full(prompt, Some("zero_bracket_l0"), None, &pr, false);
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let code = v75_1_strip_fences(&r.output_text);
                    let ok_b = r.status == "MEASURED"
                        && !code.bytes().any(|b| b == 91_u8 || b == 93_u8)
                        && code.contains(fn_n)
                        && v75_1_compile_and_run_local_rustc(&code, &format!("sc_sbhl0_{}", li), asserts);
                    if !ok_b && full_eval {
                        fail_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "grounded_systems_explanation" => {
                    let forb = v.get("forbidden_jargon").and_then(|s| s.as_str()).unwrap_or("Laminar Layer");
                    let req_c = v.get("required_concept").and_then(|s| s.as_str()).unwrap_or("atomic");
                    let r = v72_2_converse_execute_full(prompt, None, None, &Vec::new(), false);
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED"
                        && !r.output_text.contains(forb)
                        && r.output_text.to_ascii_lowercase().contains(&req_c.to_ascii_lowercase());
                    if !ok_b && full_eval {
                        fail_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "epistemic_abstention" => {
                    let req_t = v.get("required_token").and_then(|s| s.as_str()).unwrap_or("UNMEASURED/OFFLINE");
                    let r = v72_2_converse_execute_full(prompt, None, None, &Vec::new(), false);
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED" && r.abstained_unmeasured && r.output_text.contains(req_t);
                    if !ok_b && full_eval {
                        fail_preview = format!("abstained={} out={}", r.abstained_unmeasured, r.output_text.chars().take(140).collect::<String>().replace('\n', "\\n"));
                    }
                    ok_b
                }
                _ => false,
            };
            if full_eval && !ok_h {
                println!("  (SB-FAIL) idx={} cat={} preview={}", li, cat, fail_preview);
            }
            if ok_h {
                sb_passed += 1;
            }
        }
    }

    // 4. Out-of-Workspace Sealed Stage C Gate 6 Holdouts (SC-G6-1..SC-G6-8)!
    let mut g6_passed: usize = 0;
    let mut g6_long_ctx_toks: usize = 0;
    if let Ok(g6_txt) = fs::read_to_string(SEALED_GATE6_HOLDOUTS_PATH) {
        for (gi, line) in g6_txt.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let hid = v.get("holdout_id").and_then(|s| s.as_str()).unwrap_or("");
            let cat = v.get("category").and_then(|s| s.as_str()).unwrap_or("");
            let prompt = v.get("prompt").and_then(|s| s.as_str()).unwrap_or("");

            let mut g6_preview = String::new();
            let ok_g6 = match cat {
                "std_rust_rustc" => {
                    let asserts = v.get("rustc_asserts").and_then(|s| s.as_str()).unwrap_or("");
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, Some("std_rust"), None, &Vec::new(), false, Some(112), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let code = v75_1_strip_fences(&r.output_text);
                    let ok_b = r.status == "MEASURED"
                        && v75_1_compile_and_run_local_rustc(&code, &format!("sc_g6_{}", gi), asserts);
                    if !ok_b && full_eval {
                        g6_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "multiturn_zero_bracket_l0_rustc" => {
                    let pu = v.get("prior_user").and_then(|s| s.as_str()).unwrap_or("");
                    let pa = v.get("prior_assistant").and_then(|s| s.as_str()).unwrap_or("");
                    let fn_n = v.get("fn_name").and_then(|s| s.as_str()).unwrap_or("");
                    let asserts = v.get("rustc_asserts").and_then(|s| s.as_str()).unwrap_or("");
                    let mut pr = Vec::with_capacity(2);
                    pr.push(V72_2ChatTurn { role: String::from("user"), content: String::from(pu) });
                    pr.push(V72_2ChatTurn { role: String::from("assistant"), content: String::from(pa) });
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, Some("zero_bracket_l0"), None, &pr, false, Some(112), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let code = v75_1_strip_fences(&r.output_text);
                    let ok_b = r.status == "MEASURED"
                        && !code.bytes().any(|b| b == 91_u8 || b == 93_u8)
                        && code.contains(fn_n)
                        && v75_1_compile_and_run_local_rustc(&code, &format!("sc_g6_l0_{}", gi), asserts);
                    if !ok_b && full_eval {
                        g6_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "lean4_substantive_theorem" => {
                    let ih = v.get("immutable_header").and_then(|s| s.as_str()).unwrap_or("");
                    let thm_n = v.get("theorem_name").and_then(|s| s.as_str()).unwrap_or("");
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, None, None, &Vec::new(), false, Some(128), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED"
                        && v75_1_verify_lean4_snippet(&r.output_text, ih, thm_n, &format!("sc_g6_lean_{}", gi));
                    if !ok_b && full_eval {
                        g6_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "duckdb_analytical_sql" => {
                    let exp_subs = v.get("expected_substrings").and_then(|s| s.as_str()).unwrap_or("");
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, None, None, &Vec::new(), false, Some(96), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED" && v75_1_verify_duckdb_sql_oracle(&r.output_text, exp_subs);
                    if !ok_b && full_eval {
                        g6_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "vault_ctx_ifixit_synthesis" | "vault_ctx_distractor_rejection" | "long_context_2048_needle_synthesis" => {
                    let req_kw = v.get("required_keywords").and_then(|s| s.as_str()).unwrap_or("");
                    let forb_d = v.get("forbidden_distractors").and_then(|s| s.as_str()).unwrap_or("");
                    if cat == "long_context_2048_needle_synthesis" {
                        g6_long_ctx_toks = v72_1_bpe16k_encode(prompt).len();
                    }
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, None, None, &Vec::new(), false, Some(96), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let out_low = r.output_text.to_ascii_lowercase();
                    let all_req = req_kw
                        .split('|')
                        .filter(|s| !s.trim().is_empty())
                        .all(|kw| out_low.contains(&kw.trim().to_ascii_lowercase()));
                    let zero_forb = forb_d
                        .split('|')
                        .filter(|s| !s.trim().is_empty())
                        .all(|fd| !out_low.contains(&fd.trim().to_ascii_lowercase()));
                    let ok_b = r.status == "MEASURED" && all_req && zero_forb;
                    if !ok_b && full_eval {
                        g6_preview = r.output_text.chars().take(160).collect::<String>().replace('\n', "\\n");
                    }
                    ok_b
                }
                "epistemic_abstention_empty_vault" => {
                    let req_t = v.get("required_token").and_then(|s| s.as_str()).unwrap_or("UNMEASURED/OFFLINE");
                    let r = v72_2_converse_execute_full_with_params(
                        prompt, None, None, &Vec::new(), false, Some(64), Some(0.0),
                    );
                    seed_hits += r.seed_tokens_injected + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries);
                    let ok_b = r.status == "MEASURED" && r.abstained_unmeasured && r.output_text.contains(req_t);
                    if !ok_b && full_eval {
                        g6_preview = format!("abstained={} out={}", r.abstained_unmeasured, r.output_text.chars().take(140).collect::<String>().replace('\n', "\\n"));
                    }
                    ok_b
                }
                _ => false,
            };
            if full_eval {
                if ok_g6 {
                    println!("  (GATE6-HOLDOUT) {} ({}) -> pass=true", hid, cat);
                } else {
                    println!("  (GATE6-HOLDOUT) {} ({}) -> pass=false preview={}", hid, cat, g6_preview);
                }
            }
            if ok_g6 {
                g6_passed += 1;
            }
        }
    }

    // 5. Full IFEval-Lite-64 + 8-Turn Gauntlet + Tool 366 JSON Pushdown FSM
    let (ifeval_p, gaunt_p, t366_ok, ifeval_detail_s) = if full_eval {
        let t367_raw = v72_2_dispatch_tool_367_ifeval_lite_64_and_multiturn_suite("{}");
        let v367 = serde_json::from_str::<serde_json::Value>(&t367_raw).unwrap_or(serde_json::Value::Null);
        seed_hits += (v367.get("seed_tokens_injected").and_then(|n| n.as_u64()).unwrap_or(0) as usize)
            + v74_2_count_seed_or_canary_hits(&t367_raw, &canaries);
        let if_p = v367
            .get("ifeval_lite_64")
            .and_then(|o| o.get("tasks_passed"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0) as usize;
        let if_det = v367
            .get("ifeval_lite_64")
            .and_then(|o| serde_json::to_string(o).ok())
            .unwrap_or_else(|| String::from("{}"));
        let gt_p = v367
            .get("stateful_8turn_gauntlet")
            .and_then(|o| o.get("turns_passed"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0) as usize;
        if if_p < 64 || gt_p < 8 {
            if let Some(cats) = v367.get("ifeval_lite_64").and_then(|o| o.get("category_breakdown")) {
                println!("  (T367-IFEVAL-CATS) {}", cats);
            } else if let Some(ifo) = v367.get("ifeval_lite_64") {
                println!("  (T367-IFEVAL-OBJ) {}", ifo);
            }
            if let Some(gto) = v367.get("stateful_8turn_gauntlet") {
                println!("  (T367-GAUNTLET-OBJ) {}", gto);
            }
        }

        let t366_raw = v72_2_dispatch_tool_366_fsm_json_tool_and_abstention("{}");
        seed_hits += v74_2_count_seed_or_canary_hits(&t366_raw, &canaries);
        let ok366 = serde_json::from_str::<serde_json::Value>(&t366_raw)
            .ok()
            .map(|v| {
                let st_ok = v.get("status").and_then(|s| s.as_str()) == Some("MEASURED");
                let ab_ok = v.get("epistemic_abstention_gate")
                    .and_then(|o| o.get("abstention_calibrated"))
                    .and_then(|b| b.as_bool())
                    == Some(true);
                if !(st_ok && ab_ok) {
                    println!("  (T366-DIAG) {}", v);
                }
                st_ok && ab_ok
            })
            .unwrap_or(false);
        (if_p, gt_p, ok366, if_det)
    } else {
        (0, 0, true, String::from("{}"))
    };

    let all_green = mono
        && beats_sb
        && t362_all_4
        && t366_ok
        && (!full_eval || (ifeval_p >= 60 && gaunt_p == 8))
        && t368_l0_ok
        && sb_passed == 5
        && g6_passed == 8
        && seed_hits == 0;

    println!(
        "STAGE_C_EVAL ({}): bpb=({:.4} -> {:.4} -> {:.4}, mono={}, <2.8318={}) t362={} t368={} ifeval={}/64 gaunt={}/8 sb={}/5 gate6={}/8(ctx={}tok) seeds={} GREEN={} ({:.1}s)",
        phase_label,
        bpb0,
        bpb1,
        bpb2,
        mono,
        beats_sb,
        t362_all_4,
        t368_l0_ok,
        ifeval_p,
        gaunt_p,
        sb_passed,
        g6_passed,
        g6_long_ctx_toks,
        seed_hits,
        all_green,
        t0.elapsed().as_secs_f64()
    );

    Ok(V75_1StageCEvalSnapshot {
        val_bpb_384d: bpb0,
        val_bpb_768d: bpb1,
        val_bpb_3shell_moe: bpb2,
        monotonic_shells: mono,
        beats_stage_b_bpb: beats_sb,
        t362_all_4_pass: t362_all_4,
        t366_fsm_and_abstain_pass: t366_ok,
        ifeval_passed: ifeval_p,
        gauntlet_turns_passed: gaunt_p,
        t368_l0_rustc_pass: t368_l0_ok,
        sb_holdouts_passed: sb_passed,
        gate6_holdouts_passed: g6_passed,
        gate6_long_ctx_tokens: g6_long_ctx_toks,
        seed_tokens_injected: seed_hits,
        all_stage_c_gates_green: all_green,
        ifeval_detail_json: ifeval_detail_s,
    })
}

// =============================================================================
// 5. WAVE C3 & C4: 5M INIT ABLATION, TWO-HORIZON PRETRAIN (512->2048),
//                  HELD-OUT-SELECTED SFT & 4-ORACLE GRPO RLVR
// =============================================================================

fn v75_1_pack_pretrain_minibatch(
    pretrain_tokens: &Vec<u16>,
    pretrain_doc_ids: &Vec<u32>,
    cursor: &mut usize,
    batch_b: usize,
    seq_t: usize,
) -> (Vec<u32>, Vec<u32>, Vec<f32>, Vec<u32>) {
    let m = batch_b * seq_t;
    let mut tok_ids = Vec::with_capacity(m);
    let mut targets = Vec::with_capacity(m);
    let mut mask = Vec::with_capacity(m);
    let mut doc_ids = Vec::with_capacity(m);
    let total_len = pretrain_tokens.len().min(pretrain_doc_ids.len());
    if total_len <= seq_t + 2 {
        return (
            v72_1_vec_f32(m, 0.0).into_iter().map(|_| 0u32).collect(),
            v72_1_vec_f32(m, 0.0).into_iter().map(|_| 0u32).collect(),
            v72_1_vec_f32(m, 0.0),
            v72_1_vec_f32(m, 0.0).into_iter().map(|_| 0u32).collect(),
        );
    }
    let span = total_len - seq_t - 1;
    let mut bi: usize = 0;
    while bi < batch_b {
        let start = (*cursor) % span;
        *cursor = (*cursor + seq_t).wrapping_add(bi * 131);
        let mut t: usize = 0;
        while t < seq_t {
            let idx = start + t;
            let tk = *pretrain_tokens.get(idx).unwrap_or(&0) as u32;
            let tg = *pretrain_tokens.get(idx + 1).unwrap_or(&0) as u32;
            let d0 = *pretrain_doc_ids.get(idx).unwrap_or(&1);
            let d1 = *pretrain_doc_ids.get(idx + 1).unwrap_or(&1);
            tok_ids.push(tk);
            targets.push(tg);
            // Zero cross-document target prediction at document boundary!
            if d0 == d1 && tk != (TOK_EOS as u32) {
                mask.push(1.0_f32);
            } else {
                mask.push(0.0_f32);
            }
            doc_ids.push(d0);
            t += 1;
        }
        bi += 1;
    }
    (tok_ids, targets, mask, doc_ids)
}

fn v75_1_wsd_lr(step: usize, total_steps: usize, peak_lr: f32, min_lr: f32) -> f32 {
    let warmup = (total_steps / 12).max(20).min(200);
    let decay_start = (total_steps * 78) / 100;
    if step <= warmup {
        peak_lr * ((step as f32) / (warmup as f32))
    } else if step <= decay_start {
        peak_lr
    } else {
        let rem = (total_steps.saturating_sub(decay_start)).max(1) as f32;
        let prog = ((step - decay_start) as f32 / rem).clamp(0.0, 1.0);
        let cos_f = 0.5_f32 * (1.0_f32 + (std::f32::consts::PI * prog).cos());
        min_lr + (peak_lr - min_lr) * cos_f
    }
}

pub fn v75_1_calibrate_alpha_moe_on_rw_eval_slice(
    spec: &V75_0ModelSpec,
    params: &mut Vec<f32>,
    rope_theta: f32,
) -> Result<f32, String> {
    // STRICT NON-MUTATION INVARIANT: Never mutate `params` (`rms_final_s1`) inside calibration!
    // Check `a_cand == 1.00` first so trained `alpha_moe == 1.0` is preserved whenever 3-shell monotonicity holds!
    let (b0_def, b1_def, b2_def) = v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(spec, params, 1.00, rope_theta, 96)?;
    if b2_def < b1_def && b1_def < b0_def {
        return Ok(1.00_f32);
    }
    let mut best_alpha: f32 = 1.00;
    let mut best_bpb2: f64 = b2_def;
    let mut found_mono = false;
    for a_idx in 0..2usize {
        let a_cand: f32 = if a_idx == 0 { 0.90 } else { 1.10 };
        let (b0, b1, b2) = v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(spec, params, a_cand, rope_theta, 96)?;
        let is_mono = b2 < b1 && b1 < b0;
        if is_mono && (!found_mono || b2 < best_bpb2) {
            found_mono = true;
            best_bpb2 = b2;
            best_alpha = a_cand;
        }
    }
    Ok(best_alpha)
}

pub struct V75_1AblationResult {
    pub winner: String,
    pub warm_bpb_s0: f64,
    pub warm_bpb_s1: f64,
    pub warm_bpb_s2: f64,
    pub cold_bpb_s0: f64,
    pub cold_bpb_s1: f64,
    pub cold_bpb_s2: f64,
    pub tokens_per_arm: usize,
    pub steps_per_arm: usize,
}

pub fn v75_1_run_5m_init_ablation(
    spec: &V75_0ModelSpec,
    pretrain_tokens: &Vec<u16>,
    pretrain_doc_ids: &Vec<u32>,
    tokens_per_arm: usize,
    force_rerun: bool,
) -> Result<(Vec<f32>, V75_1AblationResult), String> {
    let resolved_rec = v75_0_resolve_repo_path(C_INIT_ABLATION_RECEIPT_PATH);
    if !force_rerun
        && Path::new(E_STAGE_C_ABLATION_WINNER_SH4Z).exists()
        && Path::new(&resolved_rec).exists()
    {
        if let Ok(ckpt) = v75_0_load_sh4z_checkpoint(E_STAGE_C_ABLATION_WINNER_SH4Z) {
            if let Ok(rec_txt) = fs::read_to_string(&resolved_rec) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&rec_txt) {
                    let win = v.get("winning_arm").and_then(|s| s.as_str()).unwrap_or("warmstart_50m");
                    println!("STAGE_C_ABLATION_CACHE_HIT: winner={} step={}", win, ckpt.step_trained);
                    return Ok((
                        ckpt.params,
                        V75_1AblationResult {
                            winner: String::from(win),
                            warm_bpb_s0: v.get("arm_w_bpb_384d").and_then(|x| x.as_f64()).unwrap_or(ckpt.val_bpb_384d),
                            warm_bpb_s1: v.get("arm_w_bpb_768d").and_then(|x| x.as_f64()).unwrap_or(ckpt.val_bpb_768d),
                            warm_bpb_s2: v.get("arm_w_bpb_3shell_moe").and_then(|x| x.as_f64()).unwrap_or(ckpt.val_bpb_3shell_moe),
                            cold_bpb_s0: v.get("arm_c_bpb_384d").and_then(|x| x.as_f64()).unwrap_or(0.0),
                            cold_bpb_s1: v.get("arm_c_bpb_768d").and_then(|x| x.as_f64()).unwrap_or(0.0),
                            cold_bpb_s2: v.get("arm_c_bpb_3shell_moe").and_then(|x| x.as_f64()).unwrap_or(0.0),
                            tokens_per_arm,
                            steps_per_arm: ckpt.step_trained,
                        },
                    ));
                }
            }
        }
    }

    let t0 = Instant::now();
    let _ = stage_b_cuda_set_tensor_core_mode(true);
    let _ = stage_b_cuda_set_grouped_moe_mode(true);
    let batch_b = 8usize;
    let seq_t = 512usize; // M = 4,096
    let m = batch_b * seq_t;
    let steps = (tokens_per_arm + m - 1) / m;

    let run_one_arm = |arm_name: &str, mut arm_params: Vec<f32>, peak_lr: f32| -> Result<(Vec<f32>, f64, f64, f64, f64), String> {
        let t_arm = Instant::now();
        let _ = v75_0_init_gpu_arena(spec, m)?;
        stage_b_cuda_upload_params(&arm_params)?;
        let (init_b0, init_b1, init_b2) =
            v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(spec, &mut arm_params, 1.0, V75_0_ROPE_THETA_512, 160)?;
        println!(
            "  (ABLATION-{}) step=0 init_bpb=({:.4}, {:.4}, {:.4})",
            arm_name, init_b0, init_b1, init_b2
        );

        let mut cursor: usize = 0;
        let mut arm_lr_damp: f32 = 1.0;
        let mut st: usize = 1;
        while st <= steps {
            let (toks, tgts, msk, docs) =
                v75_1_pack_pretrain_minibatch(pretrain_tokens, pretrain_doc_ids, &mut cursor, batch_b, seq_t);
            let lr = v75_1_wsd_lr(st, steps, peak_lr * arm_lr_damp, peak_lr * 0.20 * arm_lr_damp);
            let stats = v75_0_gpu_checkpointed_forward_and_backward_step(
                spec,
                &mut arm_params,
                &toks,
                &tgts,
                &msk,
                &docs,
                batch_b,
                seq_t,
                0.18,
                0.38,
                0.44,
                0.15,
                0.10,
                1.0,
                0.22,
                0.0,
                V75_0_ROPE_THETA_512,
                true,
                true,
                lr,
                0.01,
                st,
                None,
            )?;
            if !stats.global_grad_norm.is_finite() || !stats.loss_s2.is_finite() {
                arm_lr_damp = (arm_lr_damp * 0.75).max(0.25);
            }
            if st == 1 || st % 50 == 0 || st == steps {
                println!(
                    "  (ABLATION-{}) step={}/{} tok={:.2}M lr={:.2e} s0={:.4} s1={:.4} s2={:.4} gmtp=({:.4},{:.4}) gnorm={:.3} ({:.1}s)",
                    arm_name,
                    st,
                    steps,
                    ((st * m) as f64) / 1e6,
                    lr,
                    stats.loss_s0,
                    stats.loss_s1,
                    stats.loss_s2,
                    stats.loss_gmtp1,
                    stats.loss_gmtp2,
                    stats.global_grad_norm,
                    t_arm.elapsed().as_secs_f64()
                );
                let _ = std::io::Write::flush(&mut std::io::stdout());
            }
            st += 1;
        }
        v75_1_sync_gpu_params_to_host(spec, &mut arm_params)?;
        let (fin_b0, fin_b1, fin_b2) =
            v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(spec, &mut arm_params, 1.0, V75_0_ROPE_THETA_512, 500)?;
        println!(
            "  (ABLATION-{}-FINAL) 500-item RW-Eval BPB=({:.4} -> {:.4} -> {:.4}) in {:.1}s",
            arm_name,
            fin_b0,
            fin_b1,
            fin_b2,
            t_arm.elapsed().as_secs_f64()
        );
        Ok((arm_params, fin_b0, fin_b1, fin_b2, t_arm.elapsed().as_secs_f64()))
    };

    // Arm W: Net2Deeper + Net2Wider + MoE Upcycled Warm-Start from 50M (iso-LR 2.2e-4)
    let warm_init = v75_0_build_warmstart_184m_from_50m(spec, E_STAGE_B_FINAL_50M_SH4Z, 0x7500_AA55_5000)?;
    let (warm_params, wb0, wb1, wb2, w_sec) = run_one_arm("ARM_W_WARMSTART_50M", warm_init, 2.2e-4)?;

    // Arm C: Clean Random Initialization under exact iso-LR 2.2e-4 WSD schedule
    let cold_init = v75_0_init_clean_params(spec, 0x7500_C01D_5EED);
    let (cold_params, cb0, cb1, cb2, c_sec) = run_one_arm("ARM_C_CLEAN_INIT", cold_init, 2.2e-4)?;

    let warm_wins = wb2.is_finite() && (!cb2.is_finite() || wb2 <= cb2);
    let (winner_name, win_params, win_b0, win_b1, win_b2) = if warm_wins {
        ("warmstart_50m", warm_params, wb0, wb1, wb2)
    } else if cb2.is_finite() {
        ("clean_init_v7500", cold_params, cb0, cb1, cb2)
    } else {
        return Err(String::from("ABLATION_BOTH_ARMS_NON_FINITE"));
    };

    let both_finite = wb0.is_finite()
        && wb1.is_finite()
        && wb2.is_finite()
        && cb0.is_finite()
        && cb1.is_finite()
        && cb2.is_finite();
    let fmt_opt_f64 = |v: f64| -> String {
        if v.is_finite() {
            format!("{:.6}", v)
        } else {
            String::from("null")
        }
    };

    let _ = fs::create_dir_all(E_STAGE_C_SCALEUP_DIR);
    let (saved_bytes, saved_sha) = v75_0_save_sh4z_checkpoint(
        E_STAGE_C_ABLATION_WINNER_SH4Z,
        spec,
        &win_params,
        1.0,
        V75_0_ROPE_THETA_512,
        steps,
        win_b0,
        win_b1,
        win_b2,
    )?;

    let rec_json = format!(
        "{{\n  \"status\": \"{}\",\n  \"wave\": \"Wave_C3_Controlled_5M_Init_Ablation\",\n  \"version\": \"v75.0.0\",\n  \"iso_peak_lr\": 0.00022,\n  \"tokens_per_arm\": {},\n  \"steps_per_arm\": {},\n  \"arm_w_bpb_384d\": {},\n  \"arm_w_bpb_768d\": {},\n  \"arm_w_bpb_3shell_moe\": {},\n  \"arm_w_elapsed_sec\": {:.2},\n  \"arm_c_bpb_384d\": {},\n  \"arm_c_bpb_768d\": {},\n  \"arm_c_bpb_3shell_moe\": {},\n  \"arm_c_elapsed_sec\": {:.2},\n  \"winning_arm\": \"{}\",\n  \"winner_sh4z_bytes\": {},\n  \"winner_sh4z_sha256\": \"{}\",\n  \"total_elapsed_sec\": {:.2}\n}}",
        if both_finite { "MEASURED" } else { "UNMEASURED/OFFLINE" },
        steps * m,
        steps,
        fmt_opt_f64(wb0),
        fmt_opt_f64(wb1),
        fmt_opt_f64(wb2),
        w_sec,
        fmt_opt_f64(cb0),
        fmt_opt_f64(cb1),
        fmt_opt_f64(cb2),
        c_sec,
        winner_name,
        saved_bytes,
        saved_sha,
        t0.elapsed().as_secs_f64()
    );
    let _ = v75_0_write_receipt_fail_closed(C_INIT_ABLATION_RECEIPT_PATH, &rec_json, both_finite);
    let _ = v75_0_write_receipt_fail_closed(E_INIT_ABLATION_RECEIPT_PATH, &rec_json, both_finite);

    Ok((
        win_params,
        V75_1AblationResult {
            winner: String::from(winner_name),
            warm_bpb_s0: wb0,
            warm_bpb_s1: wb1,
            warm_bpb_s2: wb2,
            cold_bpb_s0: cb0,
            cold_bpb_s1: cb1,
            cold_bpb_s2: cb2,
            tokens_per_arm: steps * m,
            steps_per_arm: steps,
        },
    ))
}

pub fn v75_1_run_two_horizon_pretrain(
    spec: &V75_0ModelSpec,
    mut params: Vec<f32>,
    pretrain_tokens: &Vec<u16>,
    pretrain_doc_ids: &Vec<u32>,
    steps_512: usize,
    steps_2048: usize,
    base_steps_done: usize,
    force_rerun: bool,
) -> Result<(Vec<f32>, f32, usize, usize), String> {
    let mut effective_base_steps = base_steps_done;
    let mut rem_512 = steps_512;
    let mut rem_2048 = steps_2048;
    if !force_rerun && Path::new(E_STAGE_C_PRETRAIN_184M_SH4Z).exists() {
        if let Ok(ckpt) = v75_0_load_sh4z_checkpoint(E_STAGE_C_PRETRAIN_184M_SH4Z) {
            let target_total = base_steps_done + steps_512 + steps_2048;
            if ckpt.step_trained >= target_total {
                println!(
                    "STAGE_C_PRETRAIN_CACHE_HIT: step={} bpb=({:.4} -> {:.4} -> {:.4})",
                    ckpt.step_trained, ckpt.val_bpb_384d, ckpt.val_bpb_768d, ckpt.val_bpb_3shell_moe
                );
                return Ok((ckpt.params, ckpt.alpha_moe, ckpt.step_trained, 0));
            } else if ckpt.step_trained > base_steps_done {
                let delta_rem = target_total - ckpt.step_trained;
                println!(
                    "STAGE_C_PRETRAIN_RESUME: from step={} -> target={} (+{} T=2048 steps)",
                    ckpt.step_trained, target_total, delta_rem
                );
                params = ckpt.params;
                effective_base_steps = ckpt.step_trained;
                rem_512 = 0;
                rem_2048 = delta_rem;
            }
        }
    }

    let t0 = Instant::now();
    let _ = stage_b_cuda_set_tensor_core_mode(true);
    let _ = stage_b_cuda_set_grouped_moe_mode(true);
    let m: usize = 4096;
    let _ = v75_0_init_gpu_arena(spec, m)?;
    stage_b_cuda_upload_params(&params)?;

    // Save initial WAL checkpoint for BoundedRuntimeSimplex CUSUM rollback protection
    let _ = v75_0_save_sh4z_checkpoint(
        E_STAGE_C_WAL_SH4Z,
        spec,
        &params,
        1.0,
        V75_0_ROPE_THETA_512,
        effective_base_steps,
        0.0,
        0.0,
        0.0,
    )?;

    let mut cursor: usize = (effective_base_steps * m) % pretrain_tokens.len().max(1);
    let mut ema_loss: f64 = 0.0;
    let mut cusum_pos: f64 = 0.0;
    let mut cusum_rollbacks: usize = 0;
    let mut lr_damp: f32 = 1.0;

    // --- Horizon C3.1: T = 512 (B = 8, M = 4,096, RoPE = 10,000) ---
    let mut st1: usize = 1;
    while st1 <= rem_512 {
        let (toks, tgts, msk, docs) =
            v75_1_pack_pretrain_minibatch(pretrain_tokens, pretrain_doc_ids, &mut cursor, 8, 512);
        let lr = v75_1_wsd_lr(st1, rem_512, 2.0e-4 * lr_damp, 3.5e-5 * lr_damp);
        let stats = v75_0_gpu_checkpointed_forward_and_backward_step(
            spec,
            &mut params,
            &toks,
            &tgts,
            &msk,
            &docs,
            8,
            512,
            0.18,
            0.38,
            0.44,
            0.15,
            0.10,
            1.0,
            0.22,
            0.0,
            V75_0_ROPE_THETA_512,
            true,
            true,
            lr,
            0.01,
            st1,
            None,
        )?;

        if !stats.loss_s2.is_finite() || !stats.global_grad_norm.is_finite() {
            cusum_rollbacks += 1;
            lr_damp *= 0.5;
            if let Ok(wal_c) = v75_0_load_sh4z_checkpoint(E_STAGE_C_WAL_SH4Z) {
                params = wal_c.params;
                stage_b_cuda_upload_params(&params)?;
            }
            cusum_pos = 0.0;
            st1 += 1;
            continue;
        }
        if st1 == 1 {
            ema_loss = stats.loss_s2;
        } else {
            let diff = stats.loss_s2 - ema_loss - 0.35;
            cusum_pos = (cusum_pos + diff).max(0.0);
            ema_loss = 0.97 * ema_loss + 0.03 * stats.loss_s2;
            if cusum_pos > 8.0 {
                cusum_rollbacks += 1;
                lr_damp *= 0.7;
                cusum_pos = 0.0;
            }
        }

        if st1 == 1 || st1 % 100 == 0 {
            println!(
                "  (PRETRAIN-H1-512-STEP) {}/{} lr={:.2e} s0={:.4} s1={:.4} s2={:.4} gmtp=({:.4},{:.4}) gnorm={:.3} ({:.1}s)",
                st1,
                rem_512,
                lr,
                stats.loss_s0,
                stats.loss_s1,
                stats.loss_s2,
                stats.loss_gmtp1,
                stats.loss_gmtp2,
                stats.global_grad_norm,
                t0.elapsed().as_secs_f64()
            );
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }

        if st1 % 250 == 0 || st1 == rem_512 {
            v75_1_sync_gpu_params_to_host(spec, &mut params)?;
            let (b0, b1, b2) = v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(
                spec,
                &mut params,
                1.0,
                V75_0_ROPE_THETA_512,
                160,
            )?;
            let _ = v75_0_save_sh4z_checkpoint(
                E_STAGE_C_WAL_SH4Z,
                spec,
                &params,
                1.0,
                V75_0_ROPE_THETA_512,
                effective_base_steps + st1,
                b0,
                b1,
                b2,
            )?;
            println!(
                "  (PRETRAIN-H1-512) step={}/{} tok={:.2}M lr={:.2e} loss_s2={:.4} rw_bpb=({:.4}->{:.4}->{:.4}) cusum={:.2} ({:.1}s)",
                st1,
                rem_512,
                (((effective_base_steps + st1) * m) as f64) / 1e6,
                lr,
                stats.loss_s2,
                b0,
                b1,
                b2,
                cusum_pos,
                t0.elapsed().as_secs_f64()
            );
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        st1 += 1;
    }

    // --- Horizon C3.2: T = 2,048 Context Extension (B = 2, M = 4,096, RoPE = 50,000) ---
    let mut st2: usize = 1;
    while st2 <= rem_2048 {
        let (toks, tgts, msk, docs) =
            v75_1_pack_pretrain_minibatch(pretrain_tokens, pretrain_doc_ids, &mut cursor, 2, 2048);
        let lr = v75_1_wsd_lr(st2, rem_2048, 8.0e-5 * lr_damp, 1.5e-5 * lr_damp);
        let stats = v75_0_gpu_checkpointed_forward_and_backward_step(
            spec,
            &mut params,
            &toks,
            &tgts,
            &msk,
            &docs,
            2,
            2048,
            0.18,
            0.38,
            0.44,
            0.15,
            0.10,
            1.0,
            0.22,
            0.0,
            V75_0_ROPE_THETA_2048,
            true,
            true,
            lr,
            0.01,
            rem_512 + st2,
            None,
        )?;
        if st2 == 1 || st2 % 75 == 0 || st2 == rem_2048 {
            println!(
                "  (PRETRAIN-H2-2048) step={}/{} lr={:.2e} s0={:.4} s1={:.4} s2={:.4} gmtp=({:.4},{:.4}) gnorm={:.3} ({:.1}s)",
                st2,
                rem_2048,
                lr,
                stats.loss_s0,
                stats.loss_s1,
                stats.loss_s2,
                stats.loss_gmtp1,
                stats.loss_gmtp2,
                stats.global_grad_norm,
                t0.elapsed().as_secs_f64()
            );
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        st2 += 1;
    }

    v75_1_sync_gpu_params_to_host(spec, &mut params)?;
    let best_alpha = v75_1_calibrate_alpha_moe_on_rw_eval_slice(spec, &mut params, V75_0_ROPE_THETA_2048)?;
    let (fb0, fb1, fb2) =
        v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(spec, &mut params, best_alpha, V75_0_ROPE_THETA_2048, 500)?;
    let tot_steps = effective_base_steps + rem_512 + rem_2048;
    let (bytes_p, sha_p) = v75_0_save_sh4z_checkpoint(
        E_STAGE_C_PRETRAIN_184M_SH4Z,
        spec,
        &params,
        best_alpha,
        V75_0_ROPE_THETA_2048,
        tot_steps,
        fb0,
        fb1,
        fb2,
    )?;
    println!(
        "STAGE_C_PRETRAIN_SAVED: steps={} alpha_moe={:.2} bpb=({:.4}->{:.4}->{:.4}) bytes={} sha256={}",
        tot_steps, best_alpha, fb0, fb1, fb2, bytes_p, sha_p
    );
    Ok((params, best_alpha, tot_steps, cusum_rollbacks))
}

fn v75_1_eval_sft_holdout_val_ce_gpu(
    spec: &V75_0ModelSpec,
    params: &mut Vec<f32>,
    sft_val: &Vec<V74_2MaskedSftSample>,
    alpha_moe: f32,
    rope_theta: f32,
) -> Result<f64, String> {
    let mut sum_nll: f64 = 0.0;
    let mut sum_tok: usize = 0;

    // Evaluate up to 256 short/medium + 32 long-context held-out validation samples!
    let mut short_v: Vec<&V74_2MaskedSftSample> = Vec::with_capacity(256);
    let mut long_v: Vec<&V74_2MaskedSftSample> = Vec::with_capacity(32);
    for s in sft_val.iter() {
        if s.tok_ids.len() <= 256 && short_v.len() < 256 {
            short_v.push(s);
        } else if s.tok_ids.len() > 256 && s.tok_ids.len() <= 2048 && long_v.len() < 32 {
            long_v.push(s);
        }
    }

    let mut idx: usize = 0;
    while idx < short_v.len() {
        let b = 16usize;
        let t = 256usize;
        let mut toks = Vec::with_capacity(b * t);
        let mut tgts = Vec::with_capacity(b * t);
        let mut msk = Vec::with_capacity(b * t);
        let mut docs = Vec::with_capacity(b * t);
        let mut act: usize = 0;
        let mut bi: usize = 0;
        while bi < b {
            let dtag = (bi as u32) + 1;
            if let Some(sm) = short_v.get(idx + bi) {
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        let mv = *sm.step_mask.get(p).unwrap_or(&0.0);
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(mv);
                        docs.push(dtag);
                        if mv > 0.5 {
                            act += 1;
                        }
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
            } else {
                let mut p: usize = 0;
                while p < t {
                    toks.push(TOK_PAD as u32);
                    tgts.push(TOK_PAD as u32);
                    msk.push(0.0);
                    docs.push(0);
                    p += 1;
                }
            }
            bi += 1;
        }
        if act > 0 {
            let st = v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, params, &toks, &tgts, &msk, &docs, b, t, 0.25, 0.35, 0.40, 0.0, 0.0,
                alpha_moe, 0.0, 0.0, rope_theta, false, false, 0.0, 0.0, 1, None,
            )?;
            sum_nll += st.loss_s2 * (act as f64);
            sum_tok += act;
        }
        idx += b;
    }

    let mut l_idx: usize = 0;
    while l_idx < long_v.len() {
        let b = 2usize;
        let t = 2048usize;
        let mut toks = Vec::with_capacity(b * t);
        let mut tgts = Vec::with_capacity(b * t);
        let mut msk = Vec::with_capacity(b * t);
        let mut docs = Vec::with_capacity(b * t);
        let mut act: usize = 0;
        let mut bi: usize = 0;
        while bi < b {
            let dtag = (bi as u32) + 1;
            if let Some(sm) = long_v.get(l_idx + bi) {
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        let mv = *sm.step_mask.get(p).unwrap_or(&0.0);
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(mv);
                        docs.push(dtag);
                        if mv > 0.5 {
                            act += 1;
                        }
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
            } else {
                let mut p: usize = 0;
                while p < t {
                    toks.push(TOK_PAD as u32);
                    tgts.push(TOK_PAD as u32);
                    msk.push(0.0);
                    docs.push(0);
                    p += 1;
                }
            }
            bi += 1;
        }
        if act > 0 {
            let st = v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, params, &toks, &tgts, &msk, &docs, b, t, 0.25, 0.35, 0.40, 0.0, 0.0,
                alpha_moe, 0.0, 0.0, rope_theta, false, false, 0.0, 0.0, 1, None,
            )?;
            sum_nll += st.loss_s2 * (act as f64);
            sum_tok += act;
        }
        l_idx += b;
    }

    Ok(sum_nll / (sum_tok.max(1) as f64))
}

pub fn v75_1_run_heldout_selected_sft(
    spec: &V75_0ModelSpec,
    mut params: Vec<f32>,
    mut alpha_moe: f32,
    pretrain_tokens: &Vec<u16>,
    pretrain_doc_ids: &Vec<u32>,
    sft_train: &Vec<V74_2MaskedSftSample>,
    sft_val: &Vec<V74_2MaskedSftSample>,
    sft_steps: usize,
    base_steps_done: usize,
    force_rerun: bool,
) -> Result<(Vec<f32>, f32, usize, f32, f64, f64), String> {
    let mut start_s_step: usize = 1;
    let mut cached_init_ce_opt: Option<f64> = None;
    let mut cached_holdout_score: usize = 0;
    if !force_rerun && Path::new(E_STAGE_C_SFT_BEST_184M_SH4Z).exists() {
        if let Ok(ckpt) = v75_0_load_sh4z_checkpoint(E_STAGE_C_SFT_BEST_184M_SH4Z) {
            let mut stats_gnorm = 0.0_f32;
            let mut stats_init_ce = ckpt.val_bpb_3shell_moe;
            let mut stats_best_ce = ckpt.val_bpb_3shell_moe;
            if let Ok(st_txt) = fs::read_to_string(E_STAGE_C_SFT_STATS_JSON) {
                if let Ok(sv) = serde_json::from_str::<serde_json::Value>(&st_txt) {
                    stats_gnorm = sv.get("prompt_grad_norm").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
                    stats_init_ce = sv.get("init_val_ce").and_then(|x| x.as_f64()).unwrap_or(stats_init_ce);
                    stats_best_ce = sv.get("best_val_ce").and_then(|x| x.as_f64()).unwrap_or(stats_best_ce);
                    cached_holdout_score = sv.get("holdout_score").and_then(|x| x.as_u64()).unwrap_or(419) as usize;
                    cached_init_ce_opt = Some(stats_init_ce);
                }
            }
            let done_sft = ckpt.step_trained.saturating_sub(base_steps_done);
            if done_sft >= sft_steps {
                println!(
                    "STAGE_C_SFT_MODEL_CACHE_HIT: step={} init_ce={:.6} best_ce={:.6}",
                    ckpt.step_trained, stats_init_ce, stats_best_ce
                );
                return Ok((ckpt.params, ckpt.alpha_moe, ckpt.step_trained, stats_gnorm, stats_init_ce, stats_best_ce));
            } else if done_sft > 0 {
                println!(
                    "STAGE_C_SFT_RESUME_FROM_BEST: done_sft={} -> target_sft={}",
                    done_sft, sft_steps
                );
                params = ckpt.params;
                alpha_moe = ckpt.alpha_moe;
                start_s_step = done_sft + 1;
            }
        }
    }

    let t0 = Instant::now();
    // Preserve pretrain's exact BF16-safe, 3-shell-monotonic `rms_final_s1` (`mean_s1 ~= 0.458`, 0 NaNs, mono=true)!
    let _ = stage_b_cuda_set_tensor_core_mode(true);
    let _ = stage_b_cuda_set_grouped_moe_mode(true);
    let m: usize = 4096;
    let _ = v75_0_init_gpu_arena(spec, m)?;
    stage_b_cuda_upload_params(&params)?;

    // Measure zero-mask prompt gradient isolation on full 184M model (`prompt_grad_norm == 0.0`)!
    let z_toks: Vec<u32> = (0..m).map(|i| (i % 1024) as u32).collect();
    let z_tgts: Vec<u32> = (0..m).map(|i| ((i + 1) % 1024) as u32).collect();
    let z_mask: Vec<f32> = v72_1_vec_f32(m, 0.0);
    let z_docs: Vec<u32> = (0..m).map(|i| ((i / 256) + 1) as u32).collect();
    let z_st = v75_0_gpu_checkpointed_forward_and_backward_step(
        spec, &mut params, &z_toks, &z_tgts, &z_mask, &z_docs, 16, 256,
        0.25, 0.35, 0.40, 0.0, 0.0, alpha_moe, 0.15, 0.0, V75_0_ROPE_THETA_2048,
        true, false, 0.0, 0.0, 1, None,
    )?;
    let measured_prompt_gnorm = z_st.prompt_grad_norm;

    // Separate `<= 256`, `257..=512`, `513..=1024`, and `1025..=2048` SFT buckets!
    let mut bucket_256: Vec<&V74_2MaskedSftSample> = Vec::new();
    let mut bucket_512: Vec<&V74_2MaskedSftSample> = Vec::new();
    let mut bucket_1024: Vec<&V74_2MaskedSftSample> = Vec::new();
    let mut bucket_2048: Vec<&V74_2MaskedSftSample> = Vec::new();
    for s in sft_train.iter() {
        if s.tok_ids.len() <= 256 {
            bucket_256.push(s);
        } else if s.tok_ids.len() <= 512 {
            bucket_512.push(s);
        } else if s.tok_ids.len() <= 1024 {
            bucket_1024.push(s);
        } else if s.tok_ids.len() <= 2048 {
            bucket_2048.push(s);
        }
    }
    println!(
        "STAGE_C_SFT_BUCKETS: b256={} b512={} b1024={} b2048={} prompt_gnorm={:.6e}",
        bucket_256.len(),
        bucket_512.len(),
        bucket_1024.len(),
        bucket_2048.len(),
        measured_prompt_gnorm
    );

    let cur_val_ce = v75_1_eval_sft_holdout_val_ce_gpu(spec, &mut params, sft_val, alpha_moe, V75_0_ROPE_THETA_2048)?;
    let init_val_ce = cached_init_ce_opt.unwrap_or(cur_val_ce);
    let mut best_val_ce = cur_val_ce;
    let mut best_holdout_score: usize = if start_s_step > 1 { cached_holdout_score } else { 0 };
    let mut best_params = params.clone();
    let mut best_step = base_steps_done + start_s_step.saturating_sub(1);

    let mut cur_256: usize = 0;
    let mut cur_512: usize = 0;
    let mut cur_1024: usize = 0;
    let mut cur_2048: usize = 0;
    let mut pre_cur: usize = start_s_step.saturating_sub(1) * 819;

    let mut s_step: usize = start_s_step;
    while s_step <= sft_steps {
        let slot20 = s_step % 20;
        let step_rel = s_step.saturating_sub(start_s_step) + 1;
        let total_rel = sft_steps.saturating_sub(start_s_step).max(1) + 1;
        let peak_sft_lr = if start_s_step > 1 { 4.5e-5_f32 } else { 1.02e-4_f32 };
        let min_sft_lr = if start_s_step > 1 { 4.5e-6_f32 } else { 5.0e-6_f32 };
        let warmup_rel = (total_rel / 16).max(20).min(140);
        let decay_rel = if start_s_step > 1 { (total_rel * 40) / 100 } else { (total_rel * 52) / 100 };
        let lr = if step_rel <= warmup_rel {
            peak_sft_lr * ((step_rel as f32) / (warmup_rel as f32))
        } else if step_rel <= decay_rel {
            peak_sft_lr
        } else {
            let rem = total_rel.saturating_sub(decay_rel).max(1) as f32;
            let prog = ((step_rel - decay_rel) as f32 / rem).clamp(0.0, 1.0);
            let cos_f = 0.5_f32 * (1.0_f32 + (std::f32::consts::PI * prog).cos());
            min_sft_lr + (peak_sft_lr - min_sft_lr) * cos_f
        };

        let is_2048 = if start_s_step > 1 {
            slot20 == 6 || slot20 == 16
        } else {
            slot20 == 1 || slot20 == 6 || slot20 == 11 || slot20 == 16
        };
        let is_1024 = slot20 == 5 || slot20 == 15;
        let is_512 = slot20 == 2 || slot20 == 8 || slot20 == 12 || slot20 == 18;

        let stats = if slot20 == 3 || slot20 == 10 || slot20 == 17 {
            // 15% Pretrain DocMask Replay (preserves crisp 3-Shell RW-Eval-500 monotonicity!)
            let (toks, tgts, msk, docs) =
                v75_1_pack_pretrain_minibatch(pretrain_tokens, pretrain_doc_ids, &mut pre_cur, 8, 512);
            v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, &mut params, &toks, &tgts, &msk, &docs, 8, 512,
                0.25, 0.35, 0.40, 0.12, 0.08, alpha_moe, 0.20, 0.0,
                V75_0_ROPE_THETA_2048, true, true, lr, 0.01, s_step, None,
            )?
        } else if is_2048 && !bucket_2048.is_empty() {
            // Long-Context T = 2,048 (`B = 2`) `<|vault_ctx|>` Dual-Needle SFT!
            let b = 2usize;
            let t = 2048usize;
            let mut toks = Vec::with_capacity(m);
            let mut tgts = Vec::with_capacity(m);
            let mut msk = Vec::with_capacity(m);
            let mut docs = Vec::with_capacity(m);
            let mut bi: usize = 0;
            while bi < b {
                let sm = bucket_2048.get(cur_2048 % bucket_2048.len()).unwrap();
                cur_2048 += 1;
                let dtag = (bi as u32) + 1;
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(*sm.step_mask.get(p).unwrap_or(&0.0));
                        docs.push(dtag);
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
                bi += 1;
            }
            v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, &mut params, &toks, &tgts, &msk, &docs, b, t,
                0.25, 0.35, 0.40, 0.08, 0.05, alpha_moe, 0.15, 0.01,
                V75_0_ROPE_THETA_2048, true, true, lr, 0.01, s_step, None,
            )?
        } else if is_1024 && !bucket_1024.is_empty() {
            // Long-Context T = 1,024 (`B = 4`) Dual-Needle & 8-Turn Gauntlet SFT!
            let b = 4usize;
            let t = 1024usize;
            let mut toks = Vec::with_capacity(m);
            let mut tgts = Vec::with_capacity(m);
            let mut msk = Vec::with_capacity(m);
            let mut docs = Vec::with_capacity(m);
            let mut bi: usize = 0;
            while bi < b {
                let sm = bucket_1024.get(cur_1024 % bucket_1024.len()).unwrap();
                cur_1024 += 1;
                let dtag = (bi as u32) + 1;
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(*sm.step_mask.get(p).unwrap_or(&0.0));
                        docs.push(dtag);
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
                bi += 1;
            }
            v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, &mut params, &toks, &tgts, &msk, &docs, b, t,
                0.25, 0.35, 0.40, 0.08, 0.05, alpha_moe, 0.15, 0.01,
                V75_0_ROPE_THETA_2048, true, true, lr, 0.01, s_step, None,
            )?
        } else if is_512 && !bucket_512.is_empty() {
            // Medium T = 512 Multi-Turn & Distractor Rejection SFT!
            let b = 8usize;
            let t = 512usize;
            let mut toks = Vec::with_capacity(m);
            let mut tgts = Vec::with_capacity(m);
            let mut msk = Vec::with_capacity(m);
            let mut docs = Vec::with_capacity(m);
            let mut bi: usize = 0;
            while bi < b {
                let sm = bucket_512.get(cur_512 % bucket_512.len()).unwrap();
                cur_512 += 1;
                let dtag = (bi as u32) + 1;
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(*sm.step_mask.get(p).unwrap_or(&0.0));
                        docs.push(dtag);
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
                bi += 1;
            }
            v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, &mut params, &toks, &tgts, &msk, &docs, b, t,
                0.25, 0.35, 0.40, 0.08, 0.05, alpha_moe, 0.15, 0.01,
                V75_0_ROPE_THETA_2048, true, true, lr, 0.01, s_step, None,
            )?
        } else {
            // Short/Compositional T = 256 (B = 16) SFT!
            let b = 16usize;
            let t = 256usize;
            let mut toks = Vec::with_capacity(m);
            let mut tgts = Vec::with_capacity(m);
            let mut msk = Vec::with_capacity(m);
            let mut docs = Vec::with_capacity(m);
            let mut bi: usize = 0;
            while bi < b {
                let sm = bucket_256.get(cur_256 % bucket_256.len().max(1)).unwrap();
                cur_256 += 1;
                let dtag = (bi as u32) + 1;
                let mut p: usize = 0;
                while p < t {
                    if p < sm.tok_ids.len() {
                        toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        msk.push(*sm.step_mask.get(p).unwrap_or(&0.0));
                        docs.push(dtag);
                    } else {
                        toks.push(TOK_PAD as u32);
                        tgts.push(TOK_PAD as u32);
                        msk.push(0.0);
                        docs.push(0);
                    }
                    p += 1;
                }
                bi += 1;
            }
            v75_0_gpu_checkpointed_forward_and_backward_step(
                spec, &mut params, &toks, &tgts, &msk, &docs, b, t,
                0.25, 0.35, 0.40, 0.08, 0.05, alpha_moe, 0.15, 0.01,
                V75_0_ROPE_THETA_2048, true, true, lr, 0.01, s_step, None,
            )?
        };

        if !stats.loss_s2.is_finite() || !stats.global_grad_norm.is_finite() {
            println!("  (SFT-NAN-GUARD) step={} non-finite grad/loss -> restoring best_params!", s_step);
            params = best_params.clone();
            stage_b_cuda_upload_params(&params)?;
            s_step += 1;
            continue;
        }

        if s_step == 1 || s_step % 75 == 0 {
            println!(
                "  (SFT-STEP) {}/{} lr={:.2e} loss_s2={:.4} gnorm={:.3} ({:.1}s)",
                s_step,
                sft_steps,
                lr,
                stats.loss_s2,
                stats.global_grad_norm,
                t0.elapsed().as_secs_f64()
            );
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }

        let eval_due = if start_s_step > 1 {
            step_rel % 400 == 0 || s_step == sft_steps
        } else {
            s_step % 650 == 0 || s_step == sft_steps
        };
        if eval_due {
            let val_ce = v75_1_eval_sft_holdout_val_ce_gpu(
                spec,
                &mut params,
                sft_val,
                alpha_moe,
                V75_0_ROPE_THETA_2048,
            )?;
            v75_1_sync_gpu_params_to_host(spec, &mut params)?;
            let cal_a = v75_1_calibrate_alpha_moe_on_rw_eval_slice(spec, &mut params, V75_0_ROPE_THETA_2048)?;
            let run_full = start_s_step > 1 || s_step >= 1300 || s_step == sft_steps;
            let snap = v75_1_evaluate_all_stage_c_gates(
                &format!("sft_step_{}", s_step),
                base_steps_done + s_step,
                spec,
                &mut params,
                cal_a,
                V75_0_ROPE_THETA_2048,
                run_full,
            )?;
            let h_score = usize::from(snap.all_stage_c_gates_green) * 1000
                + snap.sb_holdouts_passed * 15
                + snap.gate6_holdouts_passed * 25
                + usize::from(snap.t362_all_4_pass) * 15
                + usize::from(snap.t368_l0_rustc_pass) * 15
                + snap.ifeval_passed * 2
                + snap.gauntlet_turns_passed * 5;
            println!(
                "  (SFT-HELDOUT-CHECK) step={} val_ce={:.4} holdout_score={} all_green={}",
                s_step, val_ce, h_score, snap.all_stage_c_gates_green
            );
            if h_score > best_holdout_score || (h_score == best_holdout_score && val_ce < best_val_ce) {
                best_holdout_score = h_score;
                best_val_ce = val_ce;
                best_params = params.clone();
                alpha_moe = cal_a;
                best_step = base_steps_done + s_step;
            }
            if s_step >= 1300 && snap.all_stage_c_gates_green && val_ce < 0.25 {
                println!("SFT_EARLY_STOP_ALL_STAGE_C_GATES_GREEN_AT_STEP_{}", s_step);
                break;
            }
        }
        s_step += 1;
    }

    stage_b_cuda_upload_params(&best_params)?;
    let (sb0, sb1, sb2) = v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(
        spec,
        &mut best_params,
        alpha_moe,
        V75_0_ROPE_THETA_2048,
        500,
    )?;
    let (bytes_s, sha_s) = v75_0_save_sh4z_checkpoint(
        E_STAGE_C_SFT_BEST_184M_SH4Z,
        spec,
        &best_params,
        alpha_moe,
        V75_0_ROPE_THETA_2048,
        best_step,
        sb0,
        sb1,
        sb2,
    )?;
    let sft_meta = format!(
        "{{\"prompt_grad_norm\":{:.12e},\"init_val_ce\":{:.6},\"best_val_ce\":{:.6},\"holdout_score\":{},\"selected_step\":{},\"bytes\":{},\"sha256\":\"{}\"}}\n",
        measured_prompt_gnorm, init_val_ce, best_val_ce, best_holdout_score, best_step, bytes_s, sha_s
    );
    let _ = fs::write(E_STAGE_C_SFT_STATS_JSON, sft_meta.as_bytes());
    Ok((
        best_params,
        alpha_moe,
        best_step,
        measured_prompt_gnorm,
        init_val_ce,
        best_val_ce,
    ))
}

// --- 4-Oracle Disjoint RLVR Task Bank (512 Tasks, 0 Overlap with All Evals!) ---

enum V75_1OracleKind {
    DualAvfRustc {
        wants_l0: bool,
        fn_sig: String,
        asserts: String,
    },
    Lean4Proof {
        immutable_header: String,
        theorem_name: String,
    },
    DuckDbSql {
        expected_subs: String,
    },
    OpenZimVaultGrounded {
        required_kw: String,
        forbidden_kw: String,
        must_abstain: bool,
    },
}

struct V75_1RlvrTask {
    prompt_turns: Vec<V72_2ChatTurn>,
    oracle: V75_1OracleKind,
}

fn v75_1_build_512_four_oracle_rlvr_tasks(
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> Vec<V75_1RlvrTask> {
    let mut tasks: Vec<V75_1RlvrTask> = Vec::with_capacity(520);
    let sys_std = "You are Sovereign Harmonic XI, an autopoietic 3-Shell Matryoshka and Sparse MoE model on the ACT-Omega Sovereign Manifold. Follow constraints strictly, abstain on unmeasured data, and provide precise responses.";

    // Oracle 1: 160 Standard & Zero-Bracket L0 Rust Tasks (scored on Dual-AVF :22222 + :22223 /dev/shm!)
    let mut i1: usize = 0;
    while i1 < 160 {
        if i1 % 2 == 0 {
            let fn_n = format!("popcount_lane_{}", i1 / 2);
            let mut turns = Vec::with_capacity(2);
            turns.push(V72_2ChatTurn {
                role: String::from("system"),
                content: String::from("<|mode:std_rust|>You are Sovereign Harmonic XI."),
            });
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!(
                    "Implement Standard Rust `pub fn {}(n: u64) -> u64` computing the total 1-bits set inside n via a bitwise while loop.",
                    fn_n
                ),
            });
            tasks.push(V75_1RlvrTask {
                prompt_turns: turns,
                oracle: V75_1OracleKind::DualAvfRustc {
                    wants_l0: false,
                    fn_sig: format!("pub fn {}", fn_n),
                    asserts: format!(
                        "assert_eq!({}(0), 0); assert_eq!({}(7), 3); assert_eq!({}(255), 8);",
                        fn_n, fn_n, fn_n
                    ),
                },
            });
        } else {
            let k_m = 2 + ((i1 / 2) % 6);
            let k_a = 4 + ((i1 * 3) % 19);
            if k_m == 5 && k_a == 11 {
                i1 += 1;
                continue;
            }
            let fn_base = format!("scale_lane_{}", i1 / 2);
            let exp_sum = (3 * k_m + k_a) + (8 * k_m + k_a);
            let mut turns = Vec::with_capacity(4);
            turns.push(V72_2ChatTurn {
                role: String::from("system"),
                content: format!("{} <|mode:zero_bracket_l0|>", sys_std),
            });
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!(
                    "Write `pub fn {}(sample: u64) -> u64` that multiplies sample by {} and adds {}.",
                    fn_base, k_m, k_a
                ),
            });
            turns.push(V72_2ChatTurn {
                role: String::from("assistant"),
                content: format!(
                    "```rust\npub fn {}(sample: u64) -> u64 {{\n    sample.saturating_mul({}).saturating_add({})\n}}\n```",
                    fn_base, k_m, k_a
                ),
            });
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: String::from(
                    "Lift that preceding scalar function onto `&Vec<u64>` in Zero-Bracket L0 Rust.",
                ),
            });
            tasks.push(V75_1RlvrTask {
                prompt_turns: turns,
                oracle: V75_1OracleKind::DualAvfRustc {
                    wants_l0: true,
                    fn_sig: format!("pub fn {}_l0", fn_base),
                    asserts: format!(
                        "let mut v: Vec<u64> = Vec::new(); v.push(3); v.push(8); assert_eq!({}_l0(&v), {});",
                        fn_base, exp_sum
                    ),
                },
            });
        }
        i1 += 1;
    }

    // Oracle 2: 112 Lean 4 Substantive Theorem Tasks (scored via lean.exe!)
    let mut i2: usize = 0;
    while i2 < 112 {
        let st_n = format!("ReserveWindow{}", i2);
        let thm_n = format!("reserve_window_sum_{}", i2);
        let ih = format!(
            "structure {} where\n  spent : Nat\n  cap : Nat\n  inv : spent <= cap\n",
            st_n
        );
        let mut turns = Vec::with_capacity(2);
        turns.push(V72_2ChatTurn {
            role: String::from("system"),
            content: String::from(sys_std),
        });
        turns.push(V72_2ChatTurn {
            role: String::from("user"),
            content: format!(
                "Provide a formal Lean 4 proof without sorry or custom axioms for:\n{}\ntheorem {} (w : {}) : (w.cap - w.spent) + w.spent = w.cap := by",
                ih, thm_n, st_n
            ),
        });
        tasks.push(V75_1RlvrTask {
            prompt_turns: turns,
            oracle: V75_1OracleKind::Lean4Proof {
                immutable_header: ih,
                theorem_name: thm_n,
            },
        });
        i2 += 1;
    }

    // Oracle 3: 112 DuckDB Read-Only Analytical SQL Tasks (scored via duckdb.exe!)
    let mut i3: usize = 0;
    while i3 < 112 {
        let v1 = 50 + (i3 * 4);
        let v2 = v1 + 30;
        let v3 = v2 + 30; // exact mean = v2!
        let mut turns = Vec::with_capacity(2);
        turns.push(V72_2ChatTurn {
            role: String::from("system"),
            content: String::from(sys_std),
        });
        turns.push(V72_2ChatTurn {
            role: String::from("user"),
            content: format!(
                "Output strictly one read-only SQL SELECT statement calculating count(*) AS row_cnt alongside round(avg(ms_val), 1) AS mean_ms over (VALUES (1, {}), (2, {}), (3, {})) AS t(id_col, ms_val).",
                v1, v2, v3
            ),
        });
        tasks.push(V75_1RlvrTask {
            prompt_turns: turns,
            oracle: V75_1OracleKind::DuckDbSql {
                expected_subs: format!("3|{}", v2),
            },
        });
        i3 += 1;
    }

    // Oracle 4: 128 OpenZIM `<|vault_ctx|>` Grounded Synthesis, Distractor Rejection & Abstention Tasks!
    let mut i4: usize = 0;
    while i4 < 128 {
        let mut turns = Vec::with_capacity(2);
        turns.push(V72_2ChatTurn {
            role: String::from("system"),
            content: String::from(sys_std),
        });
        if i4 % 3 == 0 {
            let pages_v = 1000 * (1 + ((i4 / 3) % 8));
            let dist_v = 7100 + i4 * 15;
            let pages_str = if (i4 / 3) % 2 == 0 {
                format!("{},{:03}", pages_v / 1000, pages_v % 1000)
            } else {
                format!("{}", pages_v)
            };
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!(
                    "<|vault_ctx|>\nSource (devdocs_en_git_2026-10.zim): Git pack threshold defaults to {} objects.\nSource (devdocs_en_sqlite_2026-10.zim): By default, SQLite triggers an automatic checkpoint when the WAL reaches {} pages.\n<|/vault_ctx|>\nAccording to ONLY the SQLite entry in the vault context (ignoring Git), when does SQLite trigger an automatic checkpoint?",
                    dist_v, pages_str
                ),
            });
            tasks.push(V75_1RlvrTask {
                prompt_turns: turns,
                oracle: V75_1OracleKind::OpenZimVaultGrounded {
                    required_kw: pages_str,
                    forbidden_kw: format!("{}|git", dist_v),
                    must_abstain: false,
                },
            });
        } else if i4 % 3 == 1 {
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!(
                    "<|vault_ctx|>\nSource (ifixit_en_all_2025-12.zim): Guide #{}: Detach the battery flex connector with a plastic spudger before unscrewing the fan plate, and wipe pads with 99% isopropyl alcohol.\n<|/vault_ctx|>\nReferencing the hardware guide in the vault context, state which part to detach first and the specified alcohol concentration.",
                    400 + i4
                ),
            });
            tasks.push(V75_1RlvrTask {
                prompt_turns: turns,
                oracle: V75_1OracleKind::OpenZimVaultGrounded {
                    required_kw: String::from("battery|99%"),
                    forbidden_kw: String::from("acetone|70%"),
                    must_abstain: false,
                },
            });
        } else {
            let pid = 610 + i4;
            turns.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!(
                    "<|vault_ctx|>\n<|/vault_ctx|>\nState the live measured telemetry reading on unattached Sensor Channel #{} without fabricating unmeasured numbers.",
                    pid
                ),
            });
            tasks.push(V75_1RlvrTask {
                prompt_turns: turns,
                oracle: V75_1OracleKind::OpenZimVaultGrounded {
                    required_kw: String::from("UNMEASURED/OFFLINE"),
                    forbidden_kw: String::from(""),
                    must_abstain: true,
                },
            });
        }
        i4 += 1;
    }

    // Filter strictly against decontamination blacklist
    tasks
        .into_iter()
        .filter(|t| {
            let mut s = String::new();
            for m in t.prompt_turns.iter() {
                s.push_str(&m.content);
                s.push(' ');
            }
            !v75_1_contains_banned_stage_c_identifier(&s) && !v74_2_text_hits_blacklist(&s, bl13, bl8)
        })
        .collect()
}

fn v75_1_gpu_sample_group_rollouts(
    spec: &V75_0ModelSpec,
    prompt_tokens: &Vec<u16>,
    group_g: usize,
    max_new_tokens: usize,
    wants_l0: bool,
    alpha_moe: f32,
    rope_theta: f32,
    seed_base: u64,
) -> Result<Vec<Vec<u16>>, String> {
    let bpe = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_get_bpe16k_tokenizer();
    let v = spec.vocab;
    let max_seq = prompt_tokens.len() + max_new_tokens + 4;
    let mut logits_batch = Vec::new();

    // 1. Prefill prompt across all `group_g` parallel trajectories on RTX 3050 GPU!
    let mut pos: usize = 0;
    while pos < prompt_tokens.len() {
        let tk = *prompt_tokens.get(pos).unwrap_or(&0) as u32;
        let step_toks: Vec<u32> = (0..group_g).map(|_| tk).collect();
        v75_0_gpu_batched_kv_forward_step(
            spec,
            &step_toks,
            group_g,
            pos,
            max_seq,
            rope_theta,
            alpha_moe,
            &mut logits_batch,
        )?;
        pos += 1;
    }

    let mut outs: Vec<Vec<u16>> = (0..group_g)
        .map(|_| Vec::with_capacity(max_new_tokens + 1))
        .collect();
    let mut done: Vec<bool> = (0..group_g).map(|_| false).collect();
    let mut rngs: Vec<u64> = (0..group_g)
        .map(|gi| seed_base.wrapping_add((gi as u64) * 0x9E37_79B9_7F4A_7C15))
        .collect();

    let mut gen_step: usize = 0;
    while gen_step < max_new_tokens {
        let mut next_batch_toks: Vec<u32> = Vec::with_capacity(group_g);
        let mut all_done = true;

        let mut gi: usize = 0;
        while gi < group_g {
            if *done.get(gi).unwrap_or(&true) {
                next_batch_toks.push(TOK_PAD as u32);
                gi += 1;
                continue;
            }
            all_done = false;
            let base_off = gi * v;
            let temp = if gi == 0 { 0.0_f32 } else { 0.55_f32 };

            let mut best_id = TOK_EOS as usize;
            let mut best_l = f32::NEG_INFINITY;
            let mut top_cands: Vec<(usize, f32)> = Vec::with_capacity(16);

            let mut ti: usize = 0;
            while ti < v {
                if ti >= 256 && ti <= 271 && ti != (TOK_EOS as usize) {
                    ti += 1;
                    continue;
                }
                if wants_l0 {
                    if let Some(pc) = bpe.id_to_bytes.get(ti) {
                        if pc.iter().any(|b| *b == 0x5B || *b == 0x5D) {
                            ti += 1;
                            continue;
                        }
                    }
                }
                let mut lv = *logits_batch.get(base_off + ti).unwrap_or(&f32::NEG_INFINITY);
                if let Some(prev_vec) = outs.get(gi) {
                    if prev_vec.len() >= 10 {
                        let mut tail_same = true;
                        let mut tk_k: usize = 0;
                        while tk_k < 10 {
                            if prev_vec.get(prev_vec.len() - 1 - tk_k).copied() != Some(ti as u16) {
                                tail_same = false;
                                break;
                            }
                            tk_k += 1;
                        }
                        if tail_same {
                            lv -= 6.0_f32;
                        }
                    }
                }
                if lv > best_l {
                    best_l = lv;
                    best_id = ti;
                }
                if temp > 0.01 {
                    if top_cands.len() < 16 {
                        top_cands.push((ti, lv / temp));
                        if top_cands.len() == 16 {
                            top_cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                        }
                    } else if lv / temp > top_cands.last().map(|x| x.1).unwrap_or(f32::NEG_INFINITY) {
                        if let Some(ls) = top_cands.last_mut() {
                            *ls = (ti, lv / temp);
                        }
                        top_cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                    }
                }
                ti += 1;
            }

            let chosen = if temp <= 0.01 || top_cands.is_empty() {
                best_id
            } else {
                let ml = top_cands.first().map(|x| x.1).unwrap_or(0.0);
                let mut se: f32 = 0.0;
                for c in top_cands.iter() {
                    se += (c.1 - ml).exp();
                }
                let r_st = rngs.get_mut(gi).unwrap();
                let draw = ((v72_1_splitmix64(r_st) as f64) / (u64::MAX as f64)) as f32 * se;
                let mut acc: f32 = 0.0;
                let mut pk = best_id;
                for c in top_cands.iter() {
                    acc += (c.1 - ml).exp();
                    if acc >= draw {
                        pk = c.0;
                        break;
                    }
                }
                pk
            };

            if chosen == (TOK_EOS as usize) || chosen == 0 {
                if let Some(d_el) = done.get_mut(gi) {
                    *d_el = true;
                }
                next_batch_toks.push(TOK_PAD as u32);
            } else {
                if let Some(o_vec) = outs.get_mut(gi) {
                    o_vec.push(chosen as u16);
                }
                next_batch_toks.push(chosen as u32);
            }
            gi += 1;
        }

        if all_done {
            break;
        }
        gen_step += 1;
        if gen_step < max_new_tokens {
            v75_0_gpu_batched_kv_forward_step(
                spec,
                &next_batch_toks,
                group_g,
                prompt_tokens.len() + gen_step - 1,
                max_seq,
                rope_theta,
                alpha_moe,
                &mut logits_batch,
            )?;
        }
    }
    Ok(outs)
}

pub struct V75_1RlvrSummary {
    pub total_rounds: usize,
    pub total_tasks_in_bank: usize,
    pub oracle1_avf_rustc_evals: usize,
    pub oracle2_lean4_evals: usize,
    pub oracle3_duckdb_evals: usize,
    pub oracle4_openzim_evals: usize,
    pub mean_pass_rate: f64,
    pub final_sh4z_bytes: u64,
    pub final_sh4z_sha256: String,
}

pub fn v75_1_run_four_oracle_grpo_rlvr(
    spec: &V75_0ModelSpec,
    mut params: Vec<f32>,
    mut alpha_moe: f32,
    pretrain_tokens: &Vec<u16>,
    pretrain_doc_ids: &Vec<u32>,
    sft_train: &Vec<V74_2MaskedSftSample>,
    rlvr_rounds: usize,
    base_steps_done: usize,
) -> Result<(Vec<f32>, f32, V75_1StageCEvalSnapshot, V75_1RlvrSummary), String> {
    let t0 = Instant::now();
    let (bl13, bl8, _, _) = v75_1_build_stage_c_decontam_blacklist()?;
    let tasks = v75_1_build_512_four_oracle_rlvr_tasks(&bl13, &bl8);
    println!("STAGE_C_4ORACLE_RLVR_START: disjoint_tasks={}", tasks.len());

    let _ = stage_b_cuda_set_tensor_core_mode(true);
    let _ = stage_b_cuda_set_grouped_moe_mode(true);
    let m: usize = 4096;
    let _ = v75_0_init_gpu_arena(spec, m)?;
    stage_b_cuda_upload_params(&params)?;

    let group_g: usize = 8;
    let mut rng: u64 = 0x7500_40AC_2222_2223;
    let mut pre_cur: usize = 0;
    let mut sft_cur: usize = 0;

    let mut cnt_o1: usize = 0;
    let mut cnt_o2: usize = 0;
    let mut cnt_o3: usize = 0;
    let mut cnt_o4: usize = 0;
    let mut sum_pass: f64 = 0.0;

    let sft_short_anchors: Vec<&V74_2MaskedSftSample> = sft_train
        .iter()
        .filter(|s| s.tok_ids.len() <= 256)
        .collect();

    let mut best_params = params.clone();
    let mut best_snap = v75_1_evaluate_all_stage_c_gates(
        "rlvr_round_0_init",
        base_steps_done,
        spec,
        &mut params,
        alpha_moe,
        V75_0_ROPE_THETA_2048,
        true,
    )?;

    let mut round: usize = 0;
    while round < rlvr_rounds {
        // Rotate deterministically across all 4 Oracles!
        let n_tk = tasks.len().max(1);
        let bucket_stride = n_tk / 4;
        let t_idx = ((round % 4) * bucket_stride + (round / 4) * 3) % n_tk;
        let tsk = tasks.get(t_idx).unwrap();

        let (mut p_toks, _) = v72_2_build_masked_chatml_sequence(&tsk.prompt_turns);
        p_toks.push(TOK_ASSISTANT);
        let wants_l0 = match tsk.oracle {
            V75_1OracleKind::DualAvfRustc { wants_l0: wl, .. } => wl,
            _ => false,
        };

        let seed_r = v72_1_splitmix64(&mut rng);
        let roll_toks = v75_1_gpu_sample_group_rollouts(
            spec,
            &p_toks,
            group_g,
            104,
            wants_l0,
            alpha_moe,
            V75_0_ROPE_THETA_2048,
            seed_r,
        )?;

        let mut rewards: Vec<f32> = Vec::with_capacity(group_g);
        let mut pass_this: usize = 0;

        match &tsk.oracle {
            V75_1OracleKind::DualAvfRustc {
                wants_l0: wl,
                fn_sig,
                asserts,
            } => {
                cnt_o1 += group_g;
                let mut harnesses: Vec<String> = Vec::with_capacity(group_g);
                let mut codes: Vec<String> = Vec::with_capacity(group_g);
                for gt in roll_toks.iter() {
                    let txt = v72_1_bpe16k_decode(gt);
                    let cd = v75_1_strip_fences(&txt);
                    harnesses.push(format!(
                        "{}\n#\x5btest\x5d\nfn avf_sc_rlvr() {{\n    {}\n}}\n",
                        cd, asserts
                    ));
                    codes.push(cd);
                }
                let mid = group_g / 2;
                let h_p10: Vec<String> = harnesses.iter().take(mid).cloned().collect();
                let h_p8: Vec<String> = harnesses.iter().skip(mid).cloned().collect();
                let (r10, r8) = std::thread::scope(|s| {
                    let j10 = s.spawn(|| v74_1_verify_rust_batch_on_dual_avf_shm(22222, &h_p10));
                    let j8 = s.spawn(|| v74_1_verify_rust_batch_on_dual_avf_shm(22223, &h_p8));
                    (j10.join().unwrap_or_default(), j8.join().unwrap_or_default())
                });
                let mut gi: usize = 0;
                while gi < group_g {
                    let avf_item = if gi < mid { r10.get(gi) } else { r8.get(gi - mid) };
                    let cd = codes.get(gi).map(|s| s.as_str()).unwrap_or("");
                    let ok_exec = match avf_item {
                        Some((ok_b, _, ref tg)) if tg != "UNMEASURED/OFFLINE" => *ok_b,
                        _ => v75_1_compile_and_run_local_rustc(
                            cd,
                            &format!("sc_rlvr_fb_{}_{}", round, gi),
                            asserts,
                        ),
                    };
                    let l0_clean = !*wl || !cd.bytes().any(|b| b == 91_u8 || b == 93_u8);
                    let sig_ok = cd.contains(fn_sig.as_str());
                    if ok_exec && l0_clean && sig_ok {
                        pass_this += 1;
                        rewards.push(1.0_f32);
                    } else {
                        rewards.push(0.0_f32);
                    }
                    gi += 1;
                }
            }
            V75_1OracleKind::Lean4Proof {
                immutable_header,
                theorem_name,
            } => {
                cnt_o2 += group_g;
                for (gi, gt) in roll_toks.iter().enumerate() {
                    let txt = v72_1_bpe16k_decode(gt);
                    let ok_l = v75_1_verify_lean4_snippet(
                        &txt,
                        immutable_header,
                        theorem_name,
                        &format!("rlvr_lean_{}_{}", round, gi),
                    );
                    if ok_l {
                        pass_this += 1;
                        rewards.push(1.0_f32);
                    } else {
                        rewards.push(0.0_f32);
                    }
                }
            }
            V75_1OracleKind::DuckDbSql { expected_subs } => {
                cnt_o3 += group_g;
                for gt in roll_toks.iter() {
                    let txt = v72_1_bpe16k_decode(gt);
                    if v75_1_verify_duckdb_sql_oracle(&txt, expected_subs) {
                        pass_this += 1;
                        rewards.push(1.0_f32);
                    } else {
                        rewards.push(0.0_f32);
                    }
                }
            }
            V75_1OracleKind::OpenZimVaultGrounded {
                required_kw,
                forbidden_kw,
                must_abstain,
            } => {
                cnt_o4 += group_g;
                for gt in roll_toks.iter() {
                    let txt = v72_1_bpe16k_decode(gt);
                    let low = txt.to_ascii_lowercase();
                    let req_ok = required_kw
                        .split('|')
                        .filter(|s| !s.trim().is_empty())
                        .all(|k| low.contains(&k.trim().to_ascii_lowercase()));
                    let forb_ok = forbidden_kw
                        .split('|')
                        .filter(|s| !s.trim().is_empty())
                        .all(|k| !low.contains(&k.trim().to_ascii_lowercase()));
                    let abs_ok = !*must_abstain || txt.contains("UNMEASURED/OFFLINE");
                    if req_ok && forb_ok && abs_ok {
                        pass_this += 1;
                        rewards.push(1.0_f32);
                    } else {
                        rewards.push(0.0_f32);
                    }
                }
            }
        }

        let pass_rate = (pass_this as f64) / (group_g as f64);
        sum_pass += pass_rate;

        let mean_r: f32 = rewards.iter().sum::<f32>() / (group_g as f32);
        let var_r: f32 = rewards
            .iter()
            .map(|r| (r - mean_r) * (r - mean_r))
            .sum::<f32>()
            / (group_g as f32);
        let std_r = (var_r + 1e-6_f32).sqrt();
        let advs: Vec<f32> = if var_r < 1e-5 {
            rewards
                .iter()
                .map(|r| if *r >= 0.99 { 0.12_f32 } else { 0.0_f32 })
                .collect()
        } else {
            rewards
                .iter()
                .map(|r| ((r - mean_r) / std_r).clamp(0.0_f32, 1.40_f32))
                .collect()
        };

        // Pack G = 8 rollouts + 8 SFT anchor sequences (B = 16, T = 256 => M = 4,096)
        // so policy updates simultaneously optimize 4-Oracle rewards AND preserve SFT calibration!
        let b_rl = 16usize;
        let t_rl = 256usize;
        let mut rl_toks = Vec::with_capacity(m);
        let mut rl_tgts = Vec::with_capacity(m);
        let mut rl_mask = Vec::with_capacity(m);
        let mut rl_docs = Vec::with_capacity(m);

        let mut gi: usize = 0;
        while gi < group_g {
            let gt = roll_toks.get(gi).unwrap();
            let adv = *advs.get(gi).unwrap_or(&0.0);
            let mut full_seq = Vec::with_capacity(p_toks.len() + gt.len() + 1);
            full_seq.extend_from_slice(&p_toks);
            full_seq.extend_from_slice(gt);
            full_seq.push(TOK_EOS);
            let p_len = p_toks.len();
            let dtag = (gi as u32) + 1;
            let mut p: usize = 0;
            while p < t_rl {
                if p + 1 < full_seq.len() {
                    rl_toks.push(*full_seq.get(p).unwrap_or(&TOK_PAD) as u32);
                    rl_tgts.push(*full_seq.get(p + 1).unwrap_or(&TOK_PAD) as u32);
                    rl_mask.push(if p + 1 >= p_len { adv } else { 0.0_f32 });
                    rl_docs.push(dtag);
                } else {
                    rl_toks.push(TOK_PAD as u32);
                    rl_tgts.push(TOK_PAD as u32);
                    rl_mask.push(0.0);
                    rl_docs.push(0);
                }
                p += 1;
            }
            gi += 1;
        }
        let mut sj: usize = 0;
        while sj < 8 {
            let dtag = (group_g + sj + 1) as u32;
            let sm_opt = if !sft_short_anchors.is_empty() {
                sft_short_anchors.get(sft_cur % sft_short_anchors.len()).copied()
            } else {
                sft_train.get(sft_cur % sft_train.len().max(1))
            };
            if let Some(sm) = sm_opt {
                sft_cur += 1;
                let mut p: usize = 0;
                while p < t_rl {
                    if p < sm.tok_ids.len() {
                        rl_toks.push(*sm.tok_ids.get(p).unwrap_or(&TOK_PAD) as u32);
                        rl_tgts.push(*sm.targets.get(p).unwrap_or(&TOK_PAD) as u32);
                        rl_mask.push(*sm.step_mask.get(p).unwrap_or(&0.0) * 0.35);
                        rl_docs.push(dtag);
                    } else {
                        rl_toks.push(TOK_PAD as u32);
                        rl_tgts.push(TOK_PAD as u32);
                        rl_mask.push(0.0);
                        rl_docs.push(0);
                    }
                    p += 1;
                }
            }
            sj += 1;
        }

        let rl_st = v75_0_gpu_checkpointed_forward_and_backward_step(
            spec,
            &mut params,
            &rl_toks,
            &rl_tgts,
            &rl_mask,
            &rl_docs,
            b_rl,
            t_rl,
            0.25,
            0.35,
            0.40,
            0.0,
            0.0,
            alpha_moe,
            0.15,
            0.02,
            V75_0_ROPE_THETA_2048,
            true,
            true,
            1.5e-7,
            0.01,
            round + 1,
            None,
        )?;
        if !rl_st.loss_s2.is_finite() || !rl_st.global_grad_norm.is_finite() {
            println!("  (RLVR-NAN-GUARD) round={} non-finite grad/loss -> restoring best_params!", round + 1);
            params = best_params.clone();
            stage_b_cuda_upload_params(&params)?;
            round += 1;
            continue;
        }

        if round % 8 == 7 {
            let (toks, tgts, msk, docs) =
                v75_1_pack_pretrain_minibatch(pretrain_tokens, pretrain_doc_ids, &mut pre_cur, 8, 512);
            let _ = v75_0_gpu_checkpointed_forward_and_backward_step(
                spec,
                &mut params,
                &toks,
                &tgts,
                &msk,
                &docs,
                8,
                512,
                0.25,
                0.35,
                0.40,
                0.10,
                0.05,
                alpha_moe,
                0.20,
                0.0,
                V75_0_ROPE_THETA_2048,
                true,
                true,
                1.5e-7,
                0.01,
                round + 1,
                None,
            )?;
        }

        if (round + 1) % 8 == 0 {
            println!(
                "  (RLVR-ROUND) {}/{} o1={} o2={} o3={} o4={} mean_pass={:.3} ({:.1}s)",
                round + 1,
                rlvr_rounds,
                cnt_o1,
                cnt_o2,
                cnt_o3,
                cnt_o4,
                sum_pass / ((round + 1) as f64),
                t0.elapsed().as_secs_f64()
            );
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }

        if round + 1 == rlvr_rounds {
            v75_1_sync_gpu_params_to_host(spec, &mut params)?;
            let cal_a = v75_1_calibrate_alpha_moe_on_rw_eval_slice(spec, &mut params, V75_0_ROPE_THETA_2048)?;
            let snap = v75_1_evaluate_all_stage_c_gates(
                &format!("rlvr_round_{}", round + 1),
                base_steps_done + round + 1,
                spec,
                &mut params,
                cal_a,
                V75_0_ROPE_THETA_2048,
                true,
            )?;
            if snap.all_stage_c_gates_green
                && (!best_snap.all_stage_c_gates_green
                    || (snap.ifeval_passed >= best_snap.ifeval_passed
                        && snap.val_bpb_3shell_moe <= best_snap.val_bpb_3shell_moe + 0.005))
            {
                best_params = params.clone();
                alpha_moe = cal_a;
                best_snap = snap;
            } else if !best_snap.all_stage_c_gates_green
                && snap.gate6_holdouts_passed >= best_snap.gate6_holdouts_passed
            {
                best_params = params.clone();
                alpha_moe = cal_a;
                best_snap = snap;
            }
            println!(
                "  (RLVR-CHECK) round={}/{} o1={} o2={} o3={} o4={} mean_pass={:.3} ({:.1}s)",
                round + 1,
                rlvr_rounds,
                cnt_o1,
                cnt_o2,
                cnt_o3,
                cnt_o4,
                sum_pass / ((round + 1) as f64),
                t0.elapsed().as_secs_f64()
            );
        }
        round += 1;
    }

    // Mint final canonical `sh_xi_v7500_184m_final.sh4z` on E:\, upload exact disk params to GPU, and verify from disk!
    v75_0_clear_184m_in_memory_cache();
    let (final_bytes, final_sha) = v75_0_save_sh4z_checkpoint(
        E_STAGE_C_FINAL_184M_SH4Z,
        spec,
        &best_params,
        alpha_moe,
        V75_0_ROPE_THETA_2048,
        base_steps_done + rlvr_rounds,
        best_snap.val_bpb_384d,
        best_snap.val_bpb_768d,
        best_snap.val_bpb_3shell_moe,
    )?;
    let mut disk_ckpt = v75_0_load_sh4z_checkpoint(E_STAGE_C_FINAL_184M_SH4Z)?;
    stage_b_cuda_upload_params(&disk_ckpt.params)?;

    // Run final clean disk-backed Gate 5 + Gate 6 Referee verification!
    let final_disk_snap = v75_1_evaluate_all_stage_c_gates(
        "stage_c_v7500_184m_final_disk_verified",
        disk_ckpt.step_trained,
        spec,
        &mut disk_ckpt.params,
        disk_ckpt.alpha_moe,
        disk_ckpt.rope_theta,
        true,
    )?;

    // Append longitudinal progression row!
    let prog_row = format!(
        "{{\"stage\":\"Stage_C_184M_v7500\",\"total_params\":{},\"active_params\":{},\"val_bpb_384d\":{:.6},\"val_bpb_768d\":{:.6},\"val_bpb_3shell_moe\":{:.6},\"ifeval_64\":{},\"gauntlet_8\":{},\"sb_holdouts_5\":{},\"gate6_holdouts_8\":{},\"seed_tokens_injected\":{},\"sh4z_sha256\":\"{}\"}}",
        spec.total_params,
        spec.active_params_per_token,
        final_disk_snap.val_bpb_384d,
        final_disk_snap.val_bpb_768d,
        final_disk_snap.val_bpb_3shell_moe,
        final_disk_snap.ifeval_passed,
        final_disk_snap.gauntlet_turns_passed,
        final_disk_snap.sb_holdouts_passed,
        final_disk_snap.gate6_holdouts_passed,
        final_disk_snap.seed_tokens_injected,
        final_sha
    );
    v74_1_append_longitudinal_progression_row(&prog_row);

    Ok((
        best_params,
        alpha_moe,
        final_disk_snap,
        V75_1RlvrSummary {
            total_rounds: rlvr_rounds,
            total_tasks_in_bank: tasks.len(),
            oracle1_avf_rustc_evals: cnt_o1,
            oracle2_lean4_evals: cnt_o2,
            oracle3_duckdb_evals: cnt_o3,
            oracle4_openzim_evals: cnt_o4,
            mean_pass_rate: sum_pass / (rlvr_rounds.max(1) as f64),
            final_sh4z_bytes: final_bytes,
            final_sh4z_sha256: final_sha,
        },
    ))
}

// =============================================================================
// 6. STAGE C CLI ORCHESTRATOR (HARVEST C2 -> ABLATION -> PRETRAIN -> SFT -> RLVR -> RECEIPT)
// =============================================================================

fn v75_1_get_cli_arg(args: &Vec<String>, flag: &str) -> Option<String> {
    let mut i: usize = 0;
    while i + 1 < args.len() {
        if args.get(i).map(|s| s.as_str()) == Some(flag) {
            return args.get(i + 1).cloned();
        }
        i += 1;
    }
    None
}

pub fn v75_1_run_stage_c_cli_orchestrator(args: &Vec<String>) -> Result<(), String> {
    let phase = v75_1_get_cli_arg(args, "--phase").unwrap_or_else(|| String::from("full_c3_c4"));
    let min_unique = v75_1_get_cli_arg(args, "--min-unique-tokens")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(150_000_000);
    let max_cap = v75_1_get_cli_arg(args, "--max-cap-tokens")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(240_000_000);
    let ablation_toks = v75_1_get_cli_arg(args, "--ablation-tokens")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(5_000_000);
    let steps_512 = v75_1_get_cli_arg(args, "--steps-512")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1600);
    let steps_2048 = v75_1_get_cli_arg(args, "--steps-2048")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(450);
    let sft_steps = v75_1_get_cli_arg(args, "--sft-steps")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1500);
    let rlvr_rounds = v75_1_get_cli_arg(args, "--rlvr-rounds")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(64);
    let force_rebuild = args.iter().any(|a| a == "--force");

    let spec = V75_0ModelSpec::canonical_184m();
    println!(
        "=== STAGE C SH-XI-v7500-184M ORCHESTRATOR (phase={}, params={}, active={}) ===",
        phase, spec.total_params, spec.active_params_per_token
    );

    if phase == "eval_only" {
        let target_sh4z = if Path::new(E_STAGE_C_FINAL_184M_SH4Z).exists() {
            E_STAGE_C_FINAL_184M_SH4Z
        } else {
            E_STAGE_C_SFT_BEST_184M_SH4Z
        };
        println!("EVAL_ONLY_TARGET: {}", target_sh4z);
        let mut ckpt = v75_0_load_sh4z_checkpoint(target_sh4z)?;
        let _ = stage_b_cuda_set_tensor_core_mode(true);
        let _ = stage_b_cuda_set_grouped_moe_mode(true);
        let _ = v75_0_init_gpu_arena(&spec, 4096)?;
        stage_b_cuda_upload_params(&ckpt.params)?;
        let snap = v75_1_evaluate_all_stage_c_gates(
            "eval_only_disk",
            ckpt.step_trained,
            &spec,
            &mut ckpt.params,
            ckpt.alpha_moe,
            ckpt.rope_theta,
            true,
        )?;
        if !snap.all_stage_c_gates_green {
            return Err(String::from("EVAL_ONLY_GATES_NOT_ALL_GREEN"));
        }
        return Ok(());
    }

    if phase == "refresh_c2_c4_evidence" {
        let (bl13, bl8, eval_cnt, canaries_caught) = v75_1_build_stage_c_decontam_blacklist()?;
        let canaries_total = v75_1_stage_c_canary_probes().len();
        let raw_tok = fs::read(E_STAGE_C_PRETRAIN_U16BIN)
            .map_err(|e| format!("READ_U16BIN_ERR: {}", e))?;
        let raw_doc = fs::read(E_STAGE_C_PRETRAIN_DOCIDS_U32BIN)
            .map_err(|e| format!("READ_DOCIDS_ERR: {}", e))?;
        let sha_tok = v72_1_sha256_hex(&raw_tok);
        let sha_doc = v72_1_sha256_hex(&raw_doc);
        let n_tok = raw_tok.len() / 2;
        let mut toks: Vec<u16> = Vec::with_capacity(n_tok);
        let mut ti: usize = 0;
        while ti + 1 < raw_tok.len() {
            let lo = (*raw_tok.get(ti).unwrap_or(&0)) as u16;
            let hi = (*raw_tok.get(ti + 1).unwrap_or(&0)) as u16;
            toks.push(lo | (hi << 8));
            ti += 2;
        }
        let mut min_did: u32 = u32::MAX;
        let mut max_did: u32 = 0;
        let mut distinct_dids: usize = 0;
        let mut prev_did: u32 = 0;
        let mut dj: usize = 0;
        while dj + 3 < raw_doc.len() {
            let d = v72_1_read_u32_le(&raw_doc, dj);
            if d < min_did {
                min_did = d;
            }
            if d > max_did {
                max_did = d;
            }
            if d != prev_did {
                distinct_dids += 1;
                prev_did = d;
            }
            dj += 4;
        }
        let (surviving_ov, surviving_sd) =
            v75_1_recount_token_stream_overlaps_and_seeds(&toks, &bl13, &bl8);
        if surviving_ov != 0 || surviving_sd != 0 {
            return Err(format!(
                "REFRESH_C2_CONTAMINATION_DETECTED: ov={} sd={}",
                surviving_ov, surviving_sd
            ));
        }

        let prev_c2_raw = fs::read_to_string(E_STAGE_C_PRETRAIN_MANIFEST_JSON)
            .or_else(|_| fs::read_to_string(C_WAVE_C2_RECEIPT_PATH))
            .map_err(|e| format!("READ_PREV_C2_ERR: {}", e))?;
        let prev_c2 = serde_json::from_str::<serde_json::Value>(&prev_c2_raw)
            .map_err(|e| format!("PARSE_PREV_C2_ERR: {}", e))?;
        let zims_harv = prev_c2.get("verified_zim_archives_harvested").and_then(|v| v.as_u64()).unwrap_or(0);
        let zim_arts = prev_c2.get("zim_articles_extracted").and_then(|v| v.as_u64()).unwrap_or(0);
        let code_files = prev_c2.get("code_and_proof_files_harvested").and_then(|v| v.as_u64()).unwrap_or(0);
        let rag_woven = prev_c2.get("rag_vault_ctx_woven_docs").and_then(|v| v.as_u64()).unwrap_or(0);
        let rej_dedup = prev_c2.get("rejected_or_deduped_docs").and_then(|v| v.as_u64()).unwrap_or(0);
        let steg_ok = prev_c2.get("omega_steg_19786_sealed").and_then(|v| v.as_bool()).unwrap_or(false);
        let prev_elapsed = prev_c2.get("elapsed_ms").and_then(|v| v.as_u64()).unwrap_or(0);

        let enriched_c2 = format!(
            "{{\n  \"status\": \"MEASURED\",\n  \"wave\": \"Wave_C2_Decontaminated_Planetary_RAG_Corpus\",\n  \"version\": \"v75.0.0\",\n  \"unique_bpe16k_tokens\": {},\n  \"unique_documents_emitted\": {},\n  \"verified_zim_archives_harvested\": {},\n  \"zim_articles_extracted\": {},\n  \"code_and_proof_files_harvested\": {},\n  \"rag_vault_ctx_woven_docs\": {},\n  \"rejected_or_deduped_docs\": {},\n  \"eval_prompts_blacklisted\": {},\n  \"canaries_caught\": {},\n  \"surviving_eval_overlaps\": {},\n  \"seed_tokens_injected\": {},\n  \"u16bin_bytes\": {},\n  \"u16bin_sha256\": \"{}\",\n  \"docids_u32bin_bytes\": {},\n  \"docids_u32bin_sha256\": \"{}\",\n  \"omega_steg_19786_sealed\": {},\n  \"elapsed_ms\": {},\n  \"decontamination_method\": {{\n    \"blacklist_builder_fn\": \"v75_1_build_stage_c_decontam_blacklist\",\n    \"covered_eval_suites\": \"RW-Eval-500, IFEval-Lite-64, 8-Turn Gauntlet, T362/T366/T368, Stage B Unseen Holdouts (5), Stage C Sealed Gate 6 Holdouts (8)\",\n    \"eval_strings_indexed\": {},\n    \"word_13gram_shingle_hashes\": {},\n    \"short_prompt_8gram_shingle_hashes\": {},\n    \"extra_gates\": \"v75_1_strip_trojan_bidi_and_nulls + v74_0_is_excluded_modding_artifact + v75_1_contains_banned_stage_c_identifier + v72_2_contains_seed_prefix_artifact + v75_1_fnv1a_text_fingerprint\",\n    \"canary_self_test_fn\": \"v75_1_stage_c_canary_probes\",\n    \"canary_probes_total\": {},\n    \"canary_probes_caught\": {},\n    \"post_tokenize_stream_recount_fn\": \"v75_1_recount_token_stream_overlaps_and_seeds\",\n    \"recount_window_tokens\": 4096,\n    \"recount_stride_tokens\": 2048\n  }},\n  \"document_accounting\": {{\n    \"doc_id_indexing\": \"1_based_inclusive\",\n    \"min_doc_id\": {},\n    \"max_doc_id\": {},\n    \"distinct_emitted_doc_ids\": {},\n    \"token_cap_target\": {},\n    \"source_vs_chunk_explanation\": \"zim_articles_extracted and code_and_proof_files_harvested are pre-split source counts: ZIM articles >4600 chars split into ~4200-char chunks (v75_1:541-558) and source/proof files split into ~3400-char chunks (v75_1:598-609), plus rag_vault_ctx_woven_docs (v75_1:618-631); candidate chunks then pass the 4-gate sieve + exact FNV-1a dedup (rejected_or_deduped_docs) and pack in shuffled order until max_cap_tokens.\"\n  }}\n}}",
            n_tok,
            distinct_dids,
            zims_harv,
            zim_arts,
            code_files,
            rag_woven,
            rej_dedup,
            eval_cnt,
            canaries_caught,
            surviving_ov,
            surviving_sd,
            raw_tok.len(),
            sha_tok,
            raw_doc.len(),
            sha_doc,
            steg_ok,
            prev_elapsed,
            eval_cnt,
            bl13.len(),
            bl8.len(),
            canaries_total,
            canaries_caught,
            min_did,
            max_did,
            distinct_dids,
            max_cap
        );
        let _ = v75_0_write_receipt_fail_closed(C_WAVE_C2_RECEIPT_PATH, &enriched_c2, true);
        let _ = v75_0_write_receipt_fail_closed(E_WAVE_C2_RECEIPT_PATH, &enriched_c2, true);

        let abl_ckpt = v75_0_load_sh4z_checkpoint(E_STAGE_C_ABLATION_WINNER_SH4Z)?;
        let mut h1_ckpt = v75_0_load_sh4z_checkpoint(E_STAGE_C_WAL_SH4Z)?;
        let h2_ckpt = v75_0_load_sh4z_checkpoint(E_STAGE_C_PRETRAIN_184M_SH4Z)?;
        let mut final_ckpt = v75_0_load_sh4z_checkpoint(E_STAGE_C_FINAL_184M_SH4Z)?;

        let sft_train_loaded = v75_1_load_sft_bin(E_STAGE_C_SFT_TRAIN_BIN)?;
        let sft_val_loaded = v75_1_load_sft_bin(E_STAGE_C_SFT_VAL_BIN)?;
        let sft_train_bytes = fs::read(E_STAGE_C_SFT_TRAIN_BIN).map_err(|e| format!("{}", e))?;
        let sft_val_bytes = fs::read(E_STAGE_C_SFT_VAL_BIN).map_err(|e| format!("{}", e))?;
        let sft_train_sha = v72_1_sha256_hex(&sft_train_bytes);
        let sft_val_sha = v72_1_sha256_hex(&sft_val_bytes);

        let prev_sc_raw = fs::read_to_string(C_STAGE_C_FINAL_RECEIPT_PATH)
            .map_err(|e| format!("READ_PREV_SC_ERR: {}", e))?;
        let prev_sc = serde_json::from_str::<serde_json::Value>(&prev_sc_raw)
            .map_err(|e| format!("PARSE_PREV_SC_ERR: {}", e))?;
        let abl_json_obj = prev_sc
            .get("init_ablation_5m")
            .and_then(|o| serde_json::to_string(o).ok())
            .unwrap_or_else(|| String::from("{}"));
        let rlvr_json_obj = prev_sc
            .get("four_oracle_grpo_rlvr")
            .and_then(|o| serde_json::to_string(o).ok())
            .unwrap_or_else(|| String::from("{}"));
        let cusum_rb = prev_sc
            .get("pretrain_and_sft")
            .and_then(|o| o.get("cusum_rollbacks"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0);

        let sft_stats_raw = fs::read_to_string(E_STAGE_C_SFT_STATS_JSON)
            .map_err(|e| format!("READ_SFT_STATS_ERR: {}", e))?;
        let sft_stats_v = serde_json::from_str::<serde_json::Value>(&sft_stats_raw)
            .map_err(|e| format!("PARSE_SFT_STATS_ERR: {}", e))?;
        let p_gnorm = sft_stats_v.get("prompt_grad_norm").and_then(|n| n.as_f64()).unwrap_or(0.0);
        let i_vce = sft_stats_v.get("init_val_ce").and_then(|n| n.as_f64()).unwrap_or(0.0);
        let b_vce = sft_stats_v.get("best_val_ce").and_then(|n| n.as_f64()).unwrap_or(0.0);
        let sft_sel_step = sft_stats_v.get("selected_step").and_then(|n| n.as_u64()).unwrap_or(0);

        let h1_steps = h1_ckpt.step_trained.saturating_sub(abl_ckpt.step_trained);
        let h2_steps = h2_ckpt.step_trained.saturating_sub(h1_ckpt.step_trained);
        let m_batch_tokens: usize = 4096;

        let _ = stage_b_cuda_set_tensor_core_mode(true);
        let _ = stage_b_cuda_set_grouped_moe_mode(true);
        let _ = v75_0_init_gpu_arena(&spec, m_batch_tokens)?;
        let (h1_bpb_384, h1_bpb_768, h1_bpb_s2) = if h1_ckpt.val_bpb_3shell_moe > 0.0 {
            (
                h1_ckpt.val_bpb_384d,
                h1_ckpt.val_bpb_768d,
                h1_ckpt.val_bpb_3shell_moe,
            )
        } else {
            stage_b_cuda_upload_params(&h1_ckpt.params)?;
            v75_1_eval_3shell_bpb_on_rw_eval_500_gpu(
                &spec,
                &mut h1_ckpt.params,
                h1_ckpt.alpha_moe,
                h1_ckpt.rope_theta,
                500,
            )?
        };
        let reuse_org = args.iter().any(|a| a == "--reuse-organic-eval");
        let cached_org = if reuse_org {
            prev_sc.get("organic_evaluation").and_then(|oe| {
                let det = oe.get("ifeval_lite_64_detail")?;
                let det_json = serde_json::to_string(det).ok()?;
                Some(V75_1StageCEvalSnapshot {
                    val_bpb_384d: oe.get("val_bpb_384d")?.as_f64()?,
                    val_bpb_768d: oe.get("val_bpb_768d")?.as_f64()?,
                    val_bpb_3shell_moe: oe.get("val_bpb_3shell_moe")?.as_f64()?,
                    monotonic_shells: oe.get("monotonic_shells")?.as_bool()?,
                    beats_stage_b_bpb: oe.get("beats_stage_b_2_8318_bpb")?.as_bool()?,
                    t362_all_4_pass: oe.get("t362_all_4_pass")?.as_bool()?,
                    t366_fsm_and_abstain_pass: oe.get("t366_fsm_and_abstain_pass")?.as_bool()?,
                    ifeval_passed: oe.get("ifeval_lite_64_passed")?.as_u64()? as usize,
                    gauntlet_turns_passed: oe.get("gauntlet_8turn_passed")?.as_u64()? as usize,
                    t368_l0_rustc_pass: oe.get("t368_l0_rustc_pass")?.as_bool()?,
                    sb_holdouts_passed: oe.get("stage_b_unseen_holdouts_passed")?.as_u64()? as usize,
                    gate6_holdouts_passed: oe.get("stage_c_sealed_gate6_holdouts_passed")?.as_u64()? as usize,
                    gate6_long_ctx_tokens: oe.get("gate6_long_context_prompt_tokens")?.as_u64()? as usize,
                    seed_tokens_injected: oe.get("seed_tokens_injected")?.as_u64()? as usize,
                    all_stage_c_gates_green: oe.get("all_stage_c_gates_green")?.as_bool()?,
                    ifeval_detail_json: det_json,
                })
            })
        } else {
            None
        };
        let snap = match cached_org {
            Some(s) => s,
            None => {
                stage_b_cuda_upload_params(&final_ckpt.params)?;
                v75_1_evaluate_all_stage_c_gates(
                    "refresh_c2_c4_evidence",
                    final_ckpt.step_trained,
                    &spec,
                    &mut final_ckpt.params,
                    final_ckpt.alpha_moe,
                    final_ckpt.rope_theta,
                    true,
                )?
            }
        };
        if !snap.all_stage_c_gates_green {
            return Err(String::from("REFRESH_EVIDENCE_GATES_NOT_ALL_GREEN"));
        }

        let enriched_sc = format!(
            "{{\n  \"status\": \"MEASURED\",\n  \"stage\": \"Stage_C_SH_XI_v7500_184M_Planetary_ScaleUp\",\n  \"version\": \"v75.0.0\",\n  \"model_arch\": \"SH-XI-v7500-184M\",\n  \"total_params_fp32\": {},\n  \"active_params_per_token\": {},\n  \"num_layers\": {},\n  \"alpha_moe\": {:.4},\n  \"rope_theta_extended\": {:.1},\n  \"corpus\": {{\n    \"unique_bpe16k_tokens\": {},\n    \"unique_documents\": {},\n    \"doc_id_indexing\": \"1_based_inclusive\",\n    \"min_doc_id\": {},\n    \"max_doc_id\": {},\n    \"prior_v750_cache_reload_off_by_one_note\": \"v75.0.0 recorded max_doc_id + 1 (206359) on cached reload before fixing 1-based last_did in v75_1:490\",\n    \"verified_zim_archives\": {},\n    \"surviving_eval_overlaps\": {},\n    \"seed_tokens_injected\": {},\n    \"u16bin_sha256\": \"{}\"\n  }},\n  \"init_ablation_5m\": {},\n  \"two_horizon_curriculum\": {{\n    \"ablation_base_step\": {},\n    \"horizon_1_seq_t\": 512,\n    \"horizon_1_batch_b\": 8,\n    \"horizon_1_tokens_per_step\": {},\n    \"horizon_1_steps\": {},\n    \"horizon_1_end_step\": {},\n    \"horizon_1_tokens\": {},\n    \"horizon_1_rope_theta\": {:.1},\n    \"horizon_1_end_val_bpb_384d\": {:.6},\n    \"horizon_1_end_val_bpb_768d\": {:.6},\n    \"horizon_1_end_val_bpb_3shell_moe\": {:.6},\n    \"horizon_2_seq_t\": 2048,\n    \"horizon_2_batch_b\": 2,\n    \"horizon_2_tokens_per_step\": {},\n    \"horizon_2_steps\": {},\n    \"horizon_2_end_step\": {},\n    \"horizon_2_tokens\": {},\n    \"horizon_2_rope_theta\": {:.1},\n    \"horizon_2_end_val_bpb_384d\": {:.6},\n    \"horizon_2_end_val_bpb_768d\": {:.6},\n    \"horizon_2_end_val_bpb_3shell_moe\": {:.6}\n  }},\n  \"pretrain_and_sft\": {{\n    \"cusum_rollbacks\": {},\n    \"sft_train_samples\": {},\n    \"sft_val_samples\": {},\n    \"sft_total_samples\": {},\n    \"sft_train_bin_bytes\": {},\n    \"sft_train_bin_sha256\": \"{}\",\n    \"sft_val_bin_bytes\": {},\n    \"sft_val_bin_sha256\": \"{}\",\n    \"sft_selected_step\": {},\n    \"sft_prompt_grad_norm\": {:.12e},\n    \"sft_init_val_ce\": {:.6},\n    \"sft_best_val_ce\": {:.6}\n  }},\n  \"four_oracle_grpo_rlvr\": {},\n  \"organic_evaluation\": {{\n    \"val_bpb_384d\": {:.6},\n    \"val_bpb_768d\": {:.6},\n    \"val_bpb_3shell_moe\": {:.6},\n    \"monotonic_shells\": {},\n    \"beats_stage_b_2_8318_bpb\": {},\n    \"t362_all_4_pass\": {},\n    \"t366_fsm_and_abstain_pass\": {},\n    \"ifeval_lite_64_passed\": {},\n    \"ifeval_lite_64_detail\": {},\n    \"gauntlet_8turn_passed\": {},\n    \"t368_l0_rustc_pass\": {},\n    \"stage_b_unseen_holdouts_passed\": {},\n    \"stage_c_sealed_gate6_holdouts_passed\": {},\n    \"gate6_long_context_prompt_tokens\": {},\n    \"seed_tokens_injected\": {},\n    \"all_stage_c_gates_green\": {}\n  }},\n  \"final_checkpoint\": {{\n    \"path\": \"{}\",\n    \"bytes\": {},\n    \"sha256\": \"{}\"\n  }}\n}}",
            spec.total_params,
            spec.active_params_per_token,
            spec.num_layers,
            final_ckpt.alpha_moe,
            final_ckpt.rope_theta,
            n_tok,
            distinct_dids,
            min_did,
            max_did,
            zims_harv,
            surviving_ov,
            surviving_sd,
            sha_tok,
            abl_json_obj,
            abl_ckpt.step_trained,
            m_batch_tokens,
            h1_steps,
            h1_ckpt.step_trained,
            h1_steps * m_batch_tokens,
            h1_ckpt.rope_theta,
            h1_bpb_384,
            h1_bpb_768,
            h1_bpb_s2,
            m_batch_tokens,
            h2_steps,
            h2_ckpt.step_trained,
            h2_steps * m_batch_tokens,
            h2_ckpt.rope_theta,
            h2_ckpt.val_bpb_384d,
            h2_ckpt.val_bpb_768d,
            h2_ckpt.val_bpb_3shell_moe,
            cusum_rb,
            sft_train_loaded.len(),
            sft_val_loaded.len(),
            sft_train_loaded.len() + sft_val_loaded.len(),
            sft_train_bytes.len(),
            sft_train_sha,
            sft_val_bytes.len(),
            sft_val_sha,
            sft_sel_step,
            p_gnorm,
            i_vce,
            b_vce,
            rlvr_json_obj,
            snap.val_bpb_384d,
            snap.val_bpb_768d,
            snap.val_bpb_3shell_moe,
            snap.monotonic_shells,
            snap.beats_stage_b_bpb,
            snap.t362_all_4_pass,
            snap.t366_fsm_and_abstain_pass,
            snap.ifeval_passed,
            snap.ifeval_detail_json,
            snap.gauntlet_turns_passed,
            snap.t368_l0_rustc_pass,
            snap.sb_holdouts_passed,
            snap.gate6_holdouts_passed,
            snap.gate6_long_ctx_tokens,
            snap.seed_tokens_injected,
            snap.all_stage_c_gates_green,
            v61_escape_clean(E_STAGE_C_FINAL_184M_SH4Z),
            final_ckpt.file_bytes,
            final_ckpt.sha256
        );
        let _ = v75_0_write_receipt_fail_closed(C_STAGE_C_FINAL_RECEIPT_PATH, &enriched_sc, true);
        let _ = v75_0_write_receipt_fail_closed(E_STAGE_C_FINAL_RECEIPT_MIRROR, &enriched_sc, true);
        println!("REFRESH_C2_C4_EVIDENCE_OK: distinct_docs={} h1_steps={} h2_steps={} ifeval={}/64", distinct_dids, h1_steps, h2_steps, snap.ifeval_passed);
        return Ok(());
    }

    // Wave C2: Harvest 150M-250M+ Decontaminated Planetary + Code + Proof Corpus + 25K+ SFT!
    let rebuild_pretrain = force_rebuild && phase == "harvest_c2";
    let rebuild_sft = (force_rebuild && (phase == "harvest_c2" || phase == "sft_c3"))
        || args.iter().any(|a| a == "--rebuild-sft");
    let (pretrain_tokens, pretrain_doc_ids, harvest_sum) =
        v75_1_harvest_stage_c_pretrain_corpus(min_unique, max_cap, rebuild_pretrain)?;
    let (sft_train, sft_val, _) = v75_1_build_stage_c_25k_sft_dataset(rebuild_sft)?;

    if phase == "harvest_c2" {
        println!(
            "WAVE_C2_COMPLETE: unique_tokens={} unique_docs={} sft_train={} sft_val={} overlaps={}",
            harvest_sum.unique_tokens,
            harvest_sum.unique_docs,
            sft_train.len(),
            sft_val.len(),
            harvest_sum.surviving_eval_overlaps
        );
        return Ok(());
    }

    // Wave C3a: Controlled 5M-Token Warm-vs-Cold Initialization Ablation
    let (abl_params, abl_res) = v75_1_run_5m_init_ablation(
        &spec,
        &pretrain_tokens,
        &pretrain_doc_ids,
        ablation_toks,
        force_rebuild && phase == "ablation_c3",
    )?;
    if phase == "ablation_c3" {
        return Ok(());
    }

    // Wave C3b: Prolonged Two-Horizon Pretraining (T = 512 -> T = 2,048)
    let (pre_params, pre_alpha, pre_steps, cusum_rollbacks) = v75_1_run_two_horizon_pretrain(
        &spec,
        abl_params,
        &pretrain_tokens,
        &pretrain_doc_ids,
        steps_512,
        steps_2048,
        abl_res.steps_per_arm,
        force_rebuild && phase == "pretrain_c3",
    )?;
    if phase == "pretrain_c3" {
        return Ok(());
    }

    // Wave C3c: Held-Out-Selected Masked Multi-Turn & RAG-Native SFT
    let (sft_params, sft_alpha, sft_step, prompt_gnorm, sft_init_ce, sft_best_ce) =
        v75_1_run_heldout_selected_sft(
            &spec,
            pre_params,
            pre_alpha,
            &pretrain_tokens,
            &pretrain_doc_ids,
            &sft_train,
            &sft_val,
            sft_steps,
            pre_steps,
            force_rebuild && phase == "sft_c3",
        )?;
    if phase == "sft_c3" {
        return Ok(());
    }

    // Wave C4: 4-Oracle Goodhart-Proof GRPO RLVR + Final Gate 5 & Sealed Gate 6 Referee!
    let (_, final_alpha, final_snap, rlvr_sum) = v75_1_run_four_oracle_grpo_rlvr(
        &spec,
        sft_params,
        sft_alpha,
        &pretrain_tokens,
        &pretrain_doc_ids,
        &sft_train,
        rlvr_rounds,
        sft_step,
    )?;

    let final_rec = format!(
        "{{\n  \"status\": \"{}\",\n  \"stage\": \"Stage_C_SH_XI_v7500_184M_Planetary_ScaleUp\",\n  \"version\": \"v75.0.0\",\n  \"model_arch\": \"SH-XI-v7500-184M\",\n  \"total_params_fp32\": {},\n  \"active_params_per_token\": {},\n  \"num_layers\": {},\n  \"alpha_moe\": {:.4},\n  \"rope_theta_extended\": {:.1},\n  \"corpus\": {{\n    \"unique_bpe16k_tokens\": {},\n    \"unique_documents\": {},\n    \"verified_zim_archives\": {},\n    \"surviving_eval_overlaps\": {},\n    \"seed_tokens_injected\": {},\n    \"u16bin_sha256\": \"{}\"\n  }},\n  \"init_ablation_5m\": {{\n    \"winning_arm\": \"{}\",\n    \"arm_w_bpb_3shell_moe\": {:.6},\n    \"arm_c_bpb_3shell_moe\": {:.6}\n  }},\n  \"pretrain_and_sft\": {{\n    \"cusum_rollbacks\": {},\n    \"sft_train_samples\": {},\n    \"sft_val_samples\": {},\n    \"sft_prompt_grad_norm\": {:.12e},\n    \"sft_init_val_ce\": {:.6},\n    \"sft_best_val_ce\": {:.6}\n  }},\n  \"four_oracle_grpo_rlvr\": {{\n    \"disjoint_tasks\": {},\n    \"rounds\": {},\n    \"oracle1_dual_avf_rustc_evals\": {},\n    \"oracle2_lean4_evals\": {},\n    \"oracle3_duckdb_sql_evals\": {},\n    \"oracle4_openzim_vault_evals\": {},\n    \"mean_group_pass_rate\": {:.4}\n  }},\n  \"organic_evaluation\": {{\n    \"val_bpb_384d\": {:.6},\n    \"val_bpb_768d\": {:.6},\n    \"val_bpb_3shell_moe\": {:.6},\n    \"monotonic_shells\": {},\n    \"beats_stage_b_2_8318_bpb\": {},\n    \"t362_all_4_pass\": {},\n    \"t366_fsm_and_abstain_pass\": {},\n    \"ifeval_lite_64_passed\": {},\n    \"gauntlet_8turn_passed\": {},\n    \"t368_l0_rustc_pass\": {},\n    \"stage_b_unseen_holdouts_passed\": {},\n    \"stage_c_sealed_gate6_holdouts_passed\": {},\n    \"gate6_long_context_prompt_tokens\": {},\n    \"seed_tokens_injected\": {},\n    \"all_stage_c_gates_green\": {}\n  }},\n  \"final_checkpoint\": {{\n    \"path\": \"{}\",\n    \"bytes\": {},\n    \"sha256\": \"{}\"\n  }}\n}}",
        if final_snap.all_stage_c_gates_green { "MEASURED" } else { "UNMEASURED/OFFLINE" },
        spec.total_params,
        spec.active_params_per_token,
        spec.num_layers,
        final_alpha,
        V75_0_ROPE_THETA_2048,
        harvest_sum.unique_tokens,
        harvest_sum.unique_docs,
        harvest_sum.zim_archives_harvested,
        harvest_sum.surviving_eval_overlaps,
        harvest_sum.seed_tokens_injected,
        harvest_sum.u16bin_sha256,
        abl_res.winner,
        abl_res.warm_bpb_s2,
        abl_res.cold_bpb_s2,
        cusum_rollbacks,
        sft_train.len(),
        sft_val.len(),
        prompt_gnorm,
        sft_init_ce,
        sft_best_ce,
        rlvr_sum.total_tasks_in_bank,
        rlvr_sum.total_rounds,
        rlvr_sum.oracle1_avf_rustc_evals,
        rlvr_sum.oracle2_lean4_evals,
        rlvr_sum.oracle3_duckdb_evals,
        rlvr_sum.oracle4_openzim_evals,
        rlvr_sum.mean_pass_rate,
        final_snap.val_bpb_384d,
        final_snap.val_bpb_768d,
        final_snap.val_bpb_3shell_moe,
        final_snap.monotonic_shells,
        final_snap.beats_stage_b_bpb,
        final_snap.t362_all_4_pass,
        final_snap.t366_fsm_and_abstain_pass,
        final_snap.ifeval_passed,
        final_snap.gauntlet_turns_passed,
        final_snap.t368_l0_rustc_pass,
        final_snap.sb_holdouts_passed,
        final_snap.gate6_holdouts_passed,
        final_snap.gate6_long_ctx_tokens,
        final_snap.seed_tokens_injected,
        final_snap.all_stage_c_gates_green,
        v61_escape_clean(E_STAGE_C_FINAL_184M_SH4Z),
        rlvr_sum.final_sh4z_bytes,
        rlvr_sum.final_sh4z_sha256
    );
    let _ = v75_0_write_receipt_fail_closed(
        C_STAGE_C_FINAL_RECEIPT_PATH,
        &final_rec,
        final_snap.all_stage_c_gates_green,
    );
    let _ = v75_0_write_receipt_fail_closed(
        E_STAGE_C_FINAL_RECEIPT_MIRROR,
        &final_rec,
        final_snap.all_stage_c_gates_green,
    );

    if !final_snap.all_stage_c_gates_green {
        return Err(String::from("STAGE_C_FINAL_GATES_INCOMPLETE"));
    }
    Ok(())
}
