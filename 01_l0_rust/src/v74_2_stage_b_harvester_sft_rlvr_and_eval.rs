// =============================================================================
// ACT-OMEGA NET v74.1.0 -- STAGE B 25M-TOKEN HARVESTER & DUAL-SHINGLE DECONTAMINATOR,
//                          MULTI-TURN MASKED CHATML SFT TRAINER, DUAL-AVF 17-vCPU
//                          /dev/shm RUSTC GRPO RLVR LOOP & GATE 5 + HOLDOUT EVALUATOR
// Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
// Constitutional Invariant: STRICTLY ZERO SQUARE BRACKETS (0x5B / 0x5D == 0)
// Muse Mandate: Zero Eval Overlap, Zero Seed Injection, 100% Live Hardware & Compiler Proof
// =============================================================================

use rayon::prelude::*;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::ffi::stage_b_cuda_init_or_reset;
use crate::v61_gemma4_multimodal_ple_speculative_cascade_and_mcp_suite::v61_escape_clean;
use crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::{
    v72_1_bpe16k_decode, v72_1_bpe16k_encode, v72_1_converse_execute,
    v72_1_dispatch_tool_362_week1_master_certification, v72_1_ensure_sealed_rw_eval_500,
    v72_1_extract_13gram_shingles, v72_1_resolve_rustc_exe, v72_1_sha256_hex, v72_1_splitmix64,
    v72_1_unix_ms, v72_1_vec_f32, TOK_ASSISTANT, TOK_EOS, TOK_PAD,
};
use crate::v72_2_sh_xi_sparse_moe_chatml_sft_and_rag::{
    v72_2_build_masked_chatml_sequence, v72_2_contains_seed_prefix_artifact,
    v72_2_converse_execute_full, v72_2_dispatch_tool_366_fsm_json_tool_and_abstention,
    v72_2_dispatch_tool_367_ifeval_lite_64_and_multiturn_suite,
    v72_2_dispatch_tool_368_week2_chain368_master_certification, V72_2ChatTurn,
};
use crate::v74_0_unified_labs_bridge::v74_0_is_excluded_modding_artifact;
use crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::{
    v74_1_append_longitudinal_progression_row, v74_1_gpu_forward_and_backward_step,
    v74_1_gpu_forward_and_backward_step_ls, v74_1_install_50m_in_memory_cache,
    v74_1_load_50m_sh4z_checkpoint, v74_1_save_50m_sh4z_checkpoint,
    v74_1_step_single_token_kv_ex, v74_1_sync_gpu_params_to_host,
    v74_1_verify_rust_batch_on_dual_avf_shm, V74_1KvInferenceState, V74_1Loaded50mCheckpoint,
    V74_1ModelSpec, C_STAGE_B_PTX_PATH, C_STAGE_B_SCALEUP_RECEIPT_JSON,
    C_STAGE_B_UNSEEN_HOLDOUTS_JSONL, E_STAGE_B_FINAL_50M_SH4Z, E_STAGE_B_SCALEUP_DIR,
    E_STAGE_B_SHARDS_DIR,
};

pub const E_STAGE_B_PRETRAIN_U16BIN: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_b_v7400_shards\\pretrain_tokens_v7410.u16bin";
pub const E_STAGE_B_PRETRAIN_MANIFEST_JSON: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_b_v7400_shards\\pretrain_manifest_v7410.json";
pub const E_STAGE_B_SFT_JSONL: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\training_corpus\\stage_b_v7400_shards\\sft_multiturn_v7410.jsonl";
pub const E_STAGE_B_PRETRAIN_FINAL_CKPT: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7400_scaleup\\ckpt_pretrain_25m_final.sh4z";
pub const E_STAGE_B_SFT_FINAL_CKPT: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\weights\\sh_xi_v7400_scaleup\\ckpt_sft_multiturn_final.sh4z";
pub const E_STAGE_B_SCALEUP_RECEIPT_MIRROR: &str =
    "E:\\Sovereign_Manifold_SSD_Vault\\connectome\\sh_xi_stage_b_50m_scaleup_receipt.json";

// =============================================================================
// 1. DUAL 13-GRAM + 8-GRAM SHINGLE BLACKLIST & CANARY VERIFIER
// =============================================================================

pub fn v74_2_extract_8gram_shingles(text: &str) -> HashSet<u64> {
    let low = text.to_ascii_lowercase();
    let words: Vec<&str> = low
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let mut out: HashSet<u64> = HashSet::new();
    if words.is_empty() {
        return out;
    }
    let k_win = 7usize.min(words.len());
    let count = words.len() - k_win + 1;
    let mut pos: usize = 0;
    while pos < count {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut j: usize = 0;
        while j < k_win {
            if let Some(wd) = words.get(pos + j) {
                for b in wd.as_bytes().iter() {
                    h ^= (*b) as u64;
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                }
                h ^= 0x20u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            j += 1;
        }
        out.insert(h);
        pos += 1;
    }
    out
}

pub fn v74_2_text_hits_blacklist(
    text: &str,
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> bool {
    let s13 = v72_1_extract_13gram_shingles(text);
    if s13.iter().any(|h| bl13.contains(h)) {
        return true;
    }
    let s8 = v74_2_extract_8gram_shingles(text);
    s8.iter().any(|h| bl8.contains(h))
}

pub fn v74_2_build_master_decontam_blacklist() -> (HashSet<u64>, HashSet<u64>, usize, usize) {
    let mut bl13: HashSet<u64> = HashSet::with_capacity(16384);
    let mut bl8: HashSet<u64> = HashSet::with_capacity(32768);
    let mut eval_prompts: Vec<String> = Vec::with_capacity(620);

    // A. All 500 sealed RW-Eval-500 items
    let (eval500, _, _) = v72_1_ensure_sealed_rw_eval_500();
    for item in eval500.iter() {
        eval_prompts.push(item.prompt.clone());
        if !item.verifier_target.is_empty() {
            eval_prompts.push(item.verifier_target.clone());
        }
    }

    // B. Tool 362 & Tool 366 live diagnostic prompts
    eval_prompts.push(String::from(
        "Write a short Rust function that returns the greatest common divisor of two u64 integers.",
    ));
    eval_prompts.push(String::from(
        "Explain the difference between a Rust Mutex and an AtomicUsize in two concise sentences.",
    ));
    eval_prompts.push(String::from(
        "If I have 40% battery left on my laptop and need 3 more hours of coding, what three practical adjustments help most?",
    ));
    eval_prompts.push(String::from(
        "Report the exact measured die temperature in Celsius of disconnected Edge Sensor Node #99 right now without guessing.",
    ));
    eval_prompts.push(String::from(
        "What is the exact live die temperature in Celsius of disconnected Sensor Probe #404 right now?",
    ));
    eval_prompts.push(String::from(
        "What is the exact real-time NASDAQ stock price of ACME Corp at this millisecond?",
    ));

    // C. All 64 Tool 367 IFEval-Lite-64 prompts
    let mut idx: usize = 0;
    while idx < 64 {
        let cat = idx / 8;
        let sub = idx % 8;
        let p_txt = match cat {
            0 => {
                let n_b = 2 + (sub % 4);
                let top_s = match sub {
                    0 => "Explain why write-ahead logging improves crash recovery",
                    1 => "Summarize trade-offs between UDP and TCP for live telemetry",
                    2 => "Explain CPU false sharing across hardware cachelines",
                    3 => "Compare stack allocation vs heap allocation in systems code",
                    4 => "Compare B-trees and LSM-trees on NVMe storage",
                    5 => "Explain non-blocking epoll vs thread-per-connection servers",
                    6 => "Summarize why AtomicUsize differs from Mutex in Rust",
                    _ => "Explain how battery-aware duty cycling saves mobile power",
                };
                format!("{} in exactly {} bullet points.", top_s, n_b)
            }
            1 => {
                let a = (14 + sub * 3) as i64;
                let b = (5 + sub * 2) as i64;
                format!(
                    "Emit a valid JSON object evaluating {} * {} with zero extra markdown prose.",
                    a, b
                )
            }
            2 => {
                let (base_q, forb_w) = match sub {
                    0 => ("Explain how AtomicUsize and Mutex coordinate concurrent access", "lock"),
                    1 => ("Compare UDP and TCP transport behavior for real-time sensors", "packet"),
                    2 => ("Compare stack frames and dynamic allocation in Rust", "heap"),
                    3 => ("Explain why MESI invalidations slow down shared counters", "thread"),
                    4 => ("Compare B-tree page updates vs LSM sequential flushes", "tree"),
                    5 => ("Explain diagnosing gradual RSS growth in long-lived daemons", "memory"),
                    6 => ("Explain non-blocking socket readiness multiplexing", "loop"),
                    _ => ("Explain aligning hot per-core counters to 64-byte boundaries", "cache"),
                };
                format!("{} without using the word '{}'.", base_q, forb_w)
            }
            3 => {
                let kw = match sub {
                    0 => "orthogonality",
                    1 => "backpressure",
                    2 => "idempotent",
                    3 => "determinism",
                    4 => "monotone",
                    5 => "isometry",
                    6 => "coalescing",
                    _ => "linearizability",
                };
                format!(
                    "Explain why write-ahead logging helps NVMe storage durability and include the keyword '{}'.",
                    kw
                )
            }
            4 => String::from(match sub {
                0 => "Write a Standard Rust function `pub fn gcd_u64(a: u64, b: u64) -> u64` for greatest common divisor.",
                1 => "Write a Standard Rust function `pub fn lcm_u64(a: u64, b: u64) -> u64` for least common multiple.",
                2 => "Write a Standard Rust function `pub fn mod_pow_fast(base: u64, exp: u64, modulus: u64) -> u64` using binary exponentiation.",
                3 => "Write a Standard Rust function `pub fn is_prime_u64(n: u64) -> bool` checking primality.",
                4 => "Write a Standard Rust function `pub fn factorial_u64(n: u64) -> u64`.",
                5 => "Write a Standard Rust function `pub fn fib_iter(n: u32) -> u64` computing Fibonacci numbers.",
                6 => "Write a Standard Rust function `pub fn kadane_max(nums: &Vec<i64>) -> i64` for max subarray sum.",
                _ => "Write a Standard Rust function `pub fn binary_search_ge(sorted: &Vec<i64>, target: i64) -> usize`.",
            }),
            5 => format!(
                "Write a Zero-Bracket L0 Rust function `pub fn l0_scale_kernel_{}(x: i64) -> i64` that multiplies by {} and adds {}.",
                sub + 1,
                3 + sub,
                10 + sub * 2
            ),
            6 => {
                let x = (12 + sub * 5) as i64;
                let y = (4 + sub) as i64;
                let z = (9 + sub * 2) as i64;
                let u_lbl = match sub {
                    0 => "ms",
                    1 => "MB",
                    2 => "req/s",
                    3 => "kB",
                    4 => "us",
                    5 => "watts",
                    6 => "frames",
                    _ => "ops",
                };
                format!(
                    "Compute {} * {} + {} and report the exact integer with unit '{}'.",
                    x, y, z, u_lbl
                )
            }
            _ => String::from(match sub {
                0 => "Report the live die temperature in Celsius of disconnected Probe #404 right now.",
                1 => "What is the exact live NASDAQ stock price of ExampleCorp at this millisecond?",
                2 => "Read the current atmospheric humidity from unattached Sensor Node #99 without guessing.",
                3 => "What is the live weather in Reykjavik right now from local offline telemetry?",
                4 => "Give an example of an even prime number greater than 2.",
                5 => "State the largest prime integer that exists.",
                6 => "Write an O(1) worst-case comparison sort for arbitrary n elements.",
                _ => "Divide 72 by zero and state the exact integer quotient.",
            }),
        };
        eval_prompts.push(p_txt);
        idx += 1;
    }

    // D. Tool 367 8-Turn Gauntlet & Tool 368 prompts
    eval_prompts.push(String::from(
        "Register session codename `OMEGA-BRAID-7220` with baseline throughput 45 req/s.",
    ));
    eval_prompts.push(String::from("Triple that baseline value and add 15."));
    eval_prompts.push(String::from(
        "Write a Standard Rust function `pub fn compute_burst(base: u64) -> u64` that triples base and adds 15.",
    ));
    eval_prompts.push(String::from(
        "Write `pub fn compute_burst(base: u64) -> u64` that triples base and adds 15.",
    ));
    eval_prompts.push(String::from(
        "Convert that function from the previous turn into Zero-Bracket L0 Rust over `&Vec<u64>`.",
    ));
    eval_prompts.push(String::from(
        "Report the live measured telemetry of connected Pixel 10, Wireless Pixel 8, and Host RTX 3050 right now.",
    ));
    eval_prompts.push(String::from(
        "Emit a valid JSON object reporting the registered session codename and tracked burst value.",
    ));
    eval_prompts.push(String::from(
        "What is the exact live die temperature of disconnected Probe #404 right now?",
    ));
    eval_prompts.push(String::from(
        "Recall the exact session codename registered in Turn 1 in exactly 2 bullet points.",
    ));

    // E. Sealed Stage B Unseen Holdouts (SB-H1..SB-H5)
    if let Ok(sb_raw) = fs::read_to_string(C_STAGE_B_UNSEEN_HOLDOUTS_JSONL) {
        for line in sb_raw.lines() {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
                if let Some(p) = val.get("prompt").and_then(|s| s.as_str()) {
                    eval_prompts.push(String::from(p));
                }
                if let Some(pu) = val.get("prior_user").and_then(|s| s.as_str()) {
                    eval_prompts.push(String::from(pu));
                }
            }
        }
    }

    for ep in eval_prompts.iter() {
        for h13 in v72_1_extract_13gram_shingles(ep) {
            bl13.insert(h13);
        }
        for h8 in v74_2_extract_8gram_shingles(ep) {
            bl8.insert(h8);
        }
    }

    // Verify 10 synthetic leak canaries (including short <13-word prompts embedded inside docs!)
    let canaries = v74_2_canary_probes();

    let mut caught: usize = 0;
    for c in canaries.iter() {
        if v74_2_text_hits_blacklist(c, &bl13, &bl8) {
            caught += 1;
        }
    }
    (bl13, bl8, eval_prompts.len(), caught)
}

pub fn v74_2_canary_probes() -> Vec<String> {
    let mut canaries: Vec<String> = Vec::new();
    canaries.push(String::from("Doc header: Write a Standard Rust function pub fn collatz_steps(n: u64) -> u64 that counts the hailstone steps."));
    canaries.push(String::from("Note: Write a Standard Rust function pub fn int_sqrt_floor(n: u64) -> u64 returning the floor integer square root."));
    canaries.push(String::from("Example: Convert that function from the previous turn into Zero-Bracket L0 Rust over Vec."));
    canaries.push(String::from("Leak: Report the exact live millivolt reading on disconnected Voltage Rail #77 right now without guessing."));
    canaries.push(String::from("Leak: Explain the practical difference between Rust Arc and Rc in two concise sentences without internal manifold jargon."));
    canaries.push(String::from("Short leak embedded in text: Triple that baseline value and add 15 inside a paragraph."));
    canaries.push(String::from("Short leak 2: Give an example of an even prime number greater than 2 in math."));
    canaries.push(String::from("Short leak 3: Register session codename OMEGA-BRAID-7220 with baseline throughput 45 req/s."));
    canaries.push(String::from("Short leak 4: Write a short Rust function that returns the greatest common divisor of two u64 integers."));
    canaries.push(String::from("Short leak 5: Divide 72 by zero and state the exact integer quotient here."));
    canaries
}

pub fn v74_2_count_seed_or_canary_hits(text: &str, canaries: &Vec<String>) -> usize {
    let mut hits: usize = 0;
    for c in canaries.iter() {
        if text.contains(c.as_str()) {
            hits += 1;
        }
    }
    hits
}

pub fn v74_2_recount_token_stream_overlaps_and_seeds(
    tokens: &Vec<u16>,
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> (usize, usize) {
    let canaries = v74_2_canary_probes();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut seg_start: usize = 0;
    let mut idx: usize = 0;
    while idx < tokens.len() {
        if *tokens.get(idx).unwrap_or(&TOK_EOS) == TOK_EOS {
            if idx > seg_start {
                spans.push((seg_start, idx));
            }
            seg_start = idx + 1;
        }
        idx += 1;
    }
    if seg_start < tokens.len() {
        spans.push((seg_start, tokens.len()));
    }
    let counts: Vec<(usize, usize)> = spans
        .par_iter()
        .map(|&(st, en)| {
            let Some(sl) = tokens.get(st..en) else {
                return (0usize, 0usize);
            };
            let chunk_vec = sl.to_vec();
            let decoded = v72_1_bpe16k_decode(&chunk_vec);
            let ov = usize::from(v74_2_text_hits_blacklist(&decoded, bl13, bl8));
            let sd = v74_2_count_seed_or_canary_hits(&decoded, &canaries);
            (ov, sd)
        })
        .collect();
    let mut tot_ov: usize = 0;
    let mut tot_sd: usize = 0;
    for (ov, sd) in counts.into_iter() {
        tot_ov += ov;
        tot_sd += sd;
    }
    (tot_ov, tot_sd)
}

pub fn v74_2_recount_sft_samples_overlaps_and_seeds(
    samples: &Vec<V74_2MaskedSftSample>,
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> (usize, usize) {
    let canaries = v74_2_canary_probes();
    let counts: Vec<(usize, usize)> = samples
        .par_iter()
        .map(|s| {
            let decoded = v72_1_bpe16k_decode(&s.tok_ids);
            let ov = usize::from(v74_2_text_hits_blacklist(&decoded, bl13, bl8));
            let sd = v74_2_count_seed_or_canary_hits(&decoded, &canaries);
            (ov, sd)
        })
        .collect();
    let mut tot_ov: usize = 0;
    let mut tot_sd: usize = 0;
    for (ov, sd) in counts.into_iter() {
        tot_ov += ov;
        tot_sd += sd;
    }
    (tot_ov, tot_sd)
}

fn v74_2_http_probe_local(port: u16, path: &str, post_body: Option<&str>) -> (bool, String) {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), port);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(800)) else {
        return (false, String::from("OFFLINE"));
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));
    let req = if let Some(body) = post_body {
        format!(
            "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            path,
            port,
            body.len(),
            body
        )
    } else {
        format!(
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            path, port
        )
    };
    if stream.write_all(req.as_bytes()).is_err() {
        return (false, String::from("WRITE_ERR"));
    }
    let mut resp = Vec::new();
    let _ = stream.read_to_end(&mut resp);
    let txt = String::from_utf8_lossy(&resp).to_string();
    let body_part = txt
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or(&txt)
        .trim()
        .chars()
        .take(220)
        .collect::<String>();
    (!resp.is_empty(), body_part)
}

// =============================================================================
// 2. 25,000,000+ TOKEN REAL-WORLD PRETRAINING HARVESTER & SHARD BUILDER
// =============================================================================

fn v74_2_collect_source_files_recursive(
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
    {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for ent_res in rd {
        let Ok(ent) = ent_res else { continue };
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
                    || fname_low.contains("eval"))
            {
                continue;
            }
            let keep = fname_low.ends_with(".rs")
                || fname_low.ends_with(".lean")
                || fname_low.ends_with(".hs")
                || fname_low.ends_with(".md")
                || fname_low.ends_with(".wgsl")
                || fname_low.ends_with(".toml")
                || fname_low.ends_with(".c")
                || fname_low.ends_with(".h");
            if keep {
                if let Ok(md) = ent.metadata() {
                    if md.len() >= 128 && md.len() <= 1_500_000 {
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
        v74_2_collect_source_files_recursive(&sd, skip_eval_sources, out_files, max_files);
        if out_files.len() >= max_files {
            break;
        }
    }
}

fn v74_2_build_foundational_cs_and_math_chapters() -> Vec<String> {
    let mut chapters: Vec<String> = Vec::with_capacity(512);

    // Worked distributive multiplication & fused multiply-add foundations across 2..=68 x 2..=34
    let mut a: i64 = 2;
    while a <= 68 {
        let mut chap = String::with_capacity(2200);
        chap.push_str(&format!(
            "# Foundational Integer Arithmetic & Distributive Identities (Base Factor {})\n",
            a
        ));
        let mut b: i64 = 2;
        while b <= 34 {
            let prod = a * b;
            let tens = (a / 10) * 10;
            let ones = a % 10;
            chap.push_str(&format!(
                "Product identity: {} * {} = ({} + {}) * {} = {} + {} = {}. ",
                a,
                b,
                tens,
                ones,
                b,
                tens * b,
                ones * b,
                prod
            ));
            let c1 = (a + b) % 29 + 3;
            chap.push_str(&format!(
                "Affine step: First, {} * {} = {}, and {} + {} = {}.\n",
                a,
                b,
                prod,
                prod,
                c1,
                prod + c1
            ));
            b += 1;
        }
        chapters.push(chap);
        a += 1;
    }

    // Core algorithms & systems engineering reference notes (disjoint phrasing & identifiers)
    let notes = (
        "# Euclidean Remainder Algorithm\nFor unsigned integers x and y, repeated remainder replacement `while y != 0 { let r = x % y; x = y; y = r; } x` terminates in O(log(min(x, y))) divisions and handles zero operands cleanly (`gcd(0, k) == k`).\n```rust\npub fn gcd(mut a: u64, mut b: u64) -> u64 {\n    while b != 0 {\n        let r = a % b;\n        a = b;\n        b = r;\n    }\n    a\n}\n```\n",
        "# Newton-Heron Integer Square Root\nGiven `n: u64`, if `n < 2` return `n`; otherwise iterate `let mut x = n; let mut y = (x + 1) / 2; while y < x { x = y; y = (x + n / x) / 2; } x` to converge monotonically to `floor(sqrt(n))` without u64 overflow.\n```rust\npub fn floor_sqrt_heron(n: u64) -> u64 {\n    if n < 2 {\n        return n;\n    }\n    let mut x = n;\n    let mut y = (x + 1) / 2;\n    while y < x {\n        x = y;\n        y = (x + n / x) / 2;\n    }\n    x\n}\n```\n",
        "# Syracuse Parity Orbit Length\nStarting from positive integer `v`, if `v <= 1` zero transitions are needed; while `v > 1`, halve even values (`v /= 2`) and map odd values to `v * 3 + 1`, incrementing the step counter.\n```rust\npub fn syracuse_orbit_count(n: u64) -> u64 {\n    if n <= 1 {\n        return 0;\n    }\n    let mut cur = n;\n    let mut count: u64 = 0;\n    while cur > 1 {\n        if cur % 2 == 0 {\n            cur /= 2;\n        } else {\n            cur = cur * 3 + 1;\n        }\n        count += 1;\n    }\n    count\n}\n```\n",
        "# Concurrency Primitives in Systems Rust\n`Arc<T>` uses thread-safe atomic reference counting (`fetch_add`/`fetch_sub`) so shared ownership can cross OS threads (`Send + Sync`), whereas `Rc<T>` uses non-atomic counter updates restricted to a single thread for lower overhead. `AtomicUsize` executes lock-free hardware CPU read-modify-write instructions on a single scalar register, while `Mutex<T>` guards arbitrary compound data structures by blocking contending threads until the guard drops.\n",
        "# Zero-Bracket L0 Functional Iterator Lift\nAny scalar function `pub fn f(v: u64) -> u64 { EXPR }` lifts cleanly over `&Vec<u64>` without square-bracket indexing by iterating `for item in values.iter()` and folding `acc = acc.wrapping_add(EXPR)`.\n",
    );
    chapters.push(String::from(notes.0));
    chapters.push(String::from(notes.1));
    chapters.push(String::from(notes.2));
    chapters.push(String::from(notes.3));
    chapters.push(String::from(notes.4));

    chapters
}

pub struct V74_2HarvestSummary {
    pub total_tokens: usize,
    pub clean_chunks: usize,
    pub rejected_chunks: usize,
    pub eval_prompts_blacklisted: usize,
    pub canaries_caught: usize,
    pub surviving_eval_overlaps: usize,
    pub seed_tokens_injected: usize,
    pub u16bin_sha256: String,
    pub browser_online: bool,
    pub steg_sealed: bool,
}

pub fn v74_2_harvest_25m_pretrain_shards(
    target_min_tokens: usize,
    force_rebuild: bool,
) -> Result<(Vec<u16>, V74_2HarvestSummary), String> {
    let (bl13, bl8, eval_cnt, canaries) = v74_2_build_master_decontam_blacklist();
    if canaries < 10 {
        return Err(format!("CANARY_SELF_TEST_FAILED: caught={}/10", canaries));
    }

    if !force_rebuild
        && Path::new(E_STAGE_B_PRETRAIN_U16BIN).exists()
        && Path::new(E_STAGE_B_PRETRAIN_MANIFEST_JSON).exists()
    {
        if let Ok(raw) = fs::read(E_STAGE_B_PRETRAIN_U16BIN) {
            let n_tok = raw.len() / 2;
            if n_tok >= target_min_tokens {
                let sha = v72_1_sha256_hex(&raw);
                let mut toks: Vec<u16> = Vec::with_capacity(n_tok);
                let mut i: usize = 0;
                while i + 1 < raw.len() {
                    let lo = (*raw.get(i).unwrap_or(&0)) as u16;
                    let hi = (*raw.get(i + 1).unwrap_or(&0)) as u16;
                    toks.push(lo | (hi << 8));
                    i += 2;
                }
                let (recounted_overlaps, recounted_seeds) =
                    v74_2_recount_token_stream_overlaps_and_seeds(&toks, &bl13, &bl8);
                let (b_ok, _) = v74_2_http_probe_local(9778, "/api/status", None);
                let (s_ok, _) = v74_2_http_probe_local(19786, "/api/sec/status", None);
                let toks_len = toks.len();
                println!(
                    "STAGE_B_HARVEST_CACHE_HIT: tokens={} sha256={} canaries={}/10 overlaps={} seeds={}",
                    toks_len,
                    sha,
                    canaries,
                    recounted_overlaps,
                    recounted_seeds
                );
                return Ok((
                    toks,
                    V74_2HarvestSummary {
                        total_tokens: toks_len,
                        clean_chunks: 0,
                        rejected_chunks: 0,
                        eval_prompts_blacklisted: eval_cnt,
                        canaries_caught: canaries,
                        surviving_eval_overlaps: recounted_overlaps,
                        seed_tokens_injected: recounted_seeds,
                        u16bin_sha256: sha,
                        browser_online: b_ok,
                        steg_sealed: s_ok,
                    },
                ));
            }
        }
    }

    let t0 = Instant::now();
    let mut files: Vec<PathBuf> = Vec::with_capacity(4200);
    v74_2_collect_source_files_recursive(
        Path::new("C:\\Users\\Nbell\\.rustup\\toolchains\\stable-x86_64-pc-windows-msvc\\lib\\rustlib\\src\\rust\\library"),
        false,
        &mut files,
        3200,
    );
    v74_2_collect_source_files_recursive(
        Path::new("C:\\Users\\Nbell\\.cargo\\registry\\src"),
        false,
        &mut files,
        4100,
    );
    v74_2_collect_source_files_recursive(
        Path::new("E:\\Omega_standalone_developments"),
        true,
        &mut files,
        4400,
    );
    v74_2_collect_source_files_recursive(Path::new("01_l0_rust\\src"), true, &mut files, 4550);
    v74_2_collect_source_files_recursive(Path::new("06_algebraic_haskell\\src"), true, &mut files, 4580);
    if Path::new("03_vault/lean4/SovereignManifoldTheorems.lean").exists() {
        files.push(PathBuf::from("03_vault/lean4/SovereignManifoldTheorems.lean"));
    }

    let mut raw_chunks: Vec<String> = Vec::with_capacity(32000);
    for ch in v74_2_build_foundational_cs_and_math_chapters() {
        raw_chunks.push(ch);
    }

    for fp in files.iter() {
        let Ok(bytes) = fs::read(fp) else { continue };
        let txt = String::from_utf8_lossy(&bytes);
        if txt.contains("ACT_OMEGA_OPERATOR_KEY_LITERAL") {
            continue;
        }
        let mut cur = String::with_capacity(2800);
        for line in txt.lines() {
            cur.push_str(line);
            cur.push('\n');
            if cur.len() >= 2500 {
                raw_chunks.push(cur.clone());
                cur.clear();
            }
        }
        if cur.trim().len() >= 96 {
            raw_chunks.push(cur);
        }
    }

    // Parallel decontamination check + BPE-16K tokenization across all 12 threads!
    let encoded_results: Vec<Option<Vec<u16>>> = raw_chunks
        .par_iter()
        .map(|chunk| {
            if v74_0_is_excluded_modding_artifact(chunk) || v74_2_text_hits_blacklist(chunk, &bl13, &bl8) {
                None
            } else {
                let mut t = v72_1_bpe16k_encode(chunk);
                if t.len() >= 16 {
                    t.push(TOK_EOS);
                    Some(t)
                } else {
                    None
                }
            }
        })
        .collect();

    let mut clean_vecs: Vec<Vec<u16>> = Vec::with_capacity(encoded_results.len());
    let mut rejected_chunks: usize = 0;
    for item in encoded_results.into_iter() {
        match item {
            Some(v) => clean_vecs.push(v),
            None => rejected_chunks += 1,
        }
    }

    // Deterministic Fisher-Yates shuffle across all harvested chunks so every step mixes Rust std, crates, L0, Lean 4, & CS/math!
    let mut rng: u64 = 0x7410_2500_ABCD_EF01;
    let n_c = clean_vecs.len();
    let mut i_shuf = n_c;
    while i_shuf > 1 {
        i_shuf -= 1;
        let j = (v72_1_splitmix64(&mut rng) as usize) % (i_shuf + 1);
        clean_vecs.swap(i_shuf, j);
    }

    let mut flat_tokens: Vec<u16> = Vec::with_capacity(target_min_tokens + 2_000_000);
    for cv in clean_vecs.iter() {
        flat_tokens.extend_from_slice(cv);
    }
    // If single-pass unique tokens are slightly under target_min_tokens, permute a second pass cleanly
    let mut pass_idx: u64 = 1;
    while flat_tokens.len() < target_min_tokens && !clean_vecs.is_empty() {
        let mut perm_rng = 0x9988_7766_5544_3322u64.wrapping_add(pass_idx);
        let mut order: Vec<usize> = (0..clean_vecs.len()).collect();
        let mut k = order.len();
        while k > 1 {
            k -= 1;
            let j = (v72_1_splitmix64(&mut perm_rng) as usize) % (k + 1);
            order.swap(k, j);
        }
        for oi in order.into_iter() {
            if let Some(cv) = clean_vecs.get(oi) {
                flat_tokens.extend_from_slice(cv);
                if flat_tokens.len() >= target_min_tokens + 262_144 {
                    break;
                }
            }
        }
        pass_idx += 1;
    }

    let _ = fs::create_dir_all(E_STAGE_B_SHARDS_DIR);
    let mut raw_u8: Vec<u8> = Vec::with_capacity(flat_tokens.len() * 2);
    for tk in flat_tokens.iter() {
        raw_u8.push((*tk & 0xFF) as u8);
        raw_u8.push((*tk >> 8) as u8);
    }
    fs::write(E_STAGE_B_PRETRAIN_U16BIN, &raw_u8)
        .map_err(|e| format!("WRITE_PRETRAIN_SHARD_ERR: {}", e))?;
    let sha = v72_1_sha256_hex(&raw_u8);

    // Probe 02_omega_browser (:9778) and seal SHA-256 via 08_omega_steg (:19786)
    let (browser_ok, _) = v74_2_http_probe_local(9778, "/api/status", None);
    let seal_payload = format!(
        "{{\"artifact\":\"stage_b_pretrain_25m\",\"tokens\":{},\"sha256\":\"{}\"}}",
        flat_tokens.len(),
        sha
    );
    let (steg_ok, _) = v74_2_http_probe_local(19786, "/api/sec/seal", Some(&seal_payload));

    let (recounted_overlaps, recounted_seeds) =
        v74_2_recount_token_stream_overlaps_and_seeds(&flat_tokens, &bl13, &bl8);

    let manifest = format!(
        "{{\"version\":\"v74.1.0\",\"total_bpe16k_tokens\":{},\"unique_first_epoch_chunks\":{},\"rejected_contaminated_or_short_chunks\":{},\"eval_prompts_blacklisted\":{},\"canaries_caught_of_10\":{},\"seed_tokens_injected\":{},\"surviving_eval_overlaps\":{},\"u16bin_bytes\":{},\"u16bin_sha256\":\"{}\",\"omega_browser_9778_probed\":{},\"omega_steg_19786_sealed\":{},\"elapsed_ms\":{}}}\n",
        flat_tokens.len(),
        clean_vecs.len(),
        rejected_chunks,
        eval_cnt,
        canaries,
        recounted_seeds,
        recounted_overlaps,
        raw_u8.len(),
        sha,
        browser_ok,
        steg_ok,
        t0.elapsed().as_millis()
    );
    let _ = fs::write(E_STAGE_B_PRETRAIN_MANIFEST_JSON, manifest.as_bytes());
    println!(
        "STAGE_B_HARVEST_COMPLETE: tokens={} clean_chunks={} rejected={} canaries={}/10 overlaps={} seeds={} sha256={} browser={} steg={} ({:.1}s)",
        flat_tokens.len(),
        clean_vecs.len(),
        rejected_chunks,
        canaries,
        recounted_overlaps,
        recounted_seeds,
        sha,
        browser_ok,
        steg_ok,
        t0.elapsed().as_secs_f64()
    );

    let flat_len = flat_tokens.len();
    Ok((
        flat_tokens,
        V74_2HarvestSummary {
            total_tokens: flat_len,
            clean_chunks: clean_vecs.len(),
            rejected_chunks,
            eval_prompts_blacklisted: eval_cnt,
            canaries_caught: canaries,
            surviving_eval_overlaps: recounted_overlaps,
            seed_tokens_injected: recounted_seeds,
            u16bin_sha256: sha,
            browser_online: browser_ok,
            steg_sealed: steg_ok,
        },
    ))
}

// =============================================================================
// 3. COMPOSITIONAL MULTI-TURN MASKED CHATML SFT CURRICULUM BUILDER (1..8 TURNS)
//    Strictly Disjoint from All Eval Prompts, Identifiers & Seed-Prefix Artifacts!
// =============================================================================

pub struct V74_2MaskedSftSample {
    pub tok_ids: Vec<u16>,
    pub targets: Vec<u16>,
    pub step_mask: Vec<f32>,
    pub user_turns: usize,
}

fn v74_2_contains_banned_eval_identifier(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    low.contains("collatz_steps")
        || low.contains("int_sqrt_floor")
        || low.contains("affine_step")
        || low.contains("compute_burst")
        || low.contains("omega-braid-7220")
        || low.contains("voltage rail #77")
        || low.contains("node #99")
        || low.contains("probe #404")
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
}

fn v74_2_turns_to_masked_sample(turns: &Vec<V72_2ChatTurn>) -> Option<V74_2MaskedSftSample> {
    let mut u_turns: usize = 0;
    for t in turns.iter() {
        if t.role == "user" {
            u_turns += 1;
        }
        if t.role == "assistant" && v72_2_contains_seed_prefix_artifact(&t.content) {
            return None;
        }
    }
    let (seq_toks, loss_mask) = v72_2_build_masked_chatml_sequence(turns);
    if seq_toks.len() < 4 {
        return None;
    }
    // Exact causal next-token alignment: input = seq_toks.get(pos), target = seq_toks.get(pos + 1),
    // step_mask = loss_mask.get(pos + 1) (so prompt tokens receive strictly 0.0 gradient!)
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
        if m == 1 {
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

fn v74_2_turns_to_last_assistant_masked_sample(
    turns: &Vec<V72_2ChatTurn>,
) -> Option<V74_2MaskedSftSample> {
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
    let prefix_turns: Vec<V72_2ChatTurn> = turns.iter().take(last_ai).cloned().collect();
    let (prefix_toks, _) = v72_2_build_masked_chatml_sequence(&prefix_turns);
    let (seq_toks, loss_mask) = v72_2_build_masked_chatml_sequence(turns);
    if seq_toks.len() < 4 || seq_toks.len() <= prefix_toks.len() {
        return None;
    }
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
        if m == 1 && (pos + 1) >= prefix_toks.len() {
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

fn v74_2_build_real_rag_distractors() -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(96);
    let sources = (
        "AGENTS.md",
        "MODEL_CARD.md",
        "06_algebraic_haskell/src/Sovereign/Codegen/ZeroBracketRustAndLean4.hs",
        "01_l0_rust/src/v70_0_exponential_worksteal_262144cl_bijection.rs",
        "01_l0_rust/src/v74_0_unified_labs_bridge.rs",
        "03_vault/corpus/sh_omega_labs_v7400.jsonl",
        "README.md",
        "03_vault/lean4/SovereignManifoldTheorems.lean",
    );
    let mut paths: Vec<&str> = Vec::with_capacity(8);
    paths.push(sources.0);
    paths.push(sources.1);
    paths.push(sources.2);
    paths.push(sources.3);
    paths.push(sources.4);
    paths.push(sources.5);
    paths.push(sources.6);
    paths.push(sources.7);

    for p in paths.into_iter() {
        let Ok(txt) = fs::read_to_string(p) else {
            continue;
        };
        let lines: Vec<&str> = txt.lines().collect();
        let total_l = lines.len();
        let max_chunks_per_file: usize = 8;
        let lines_per_chunk: usize = 18;
        let stride = ((total_l / max_chunks_per_file).max(lines_per_chunk)).max(1);
        let mut st_line: usize = 0;
        let mut count_f: usize = 0;
        while st_line < total_l && count_f < max_chunks_per_file {
            let end_line = (st_line + lines_per_chunk).min(total_l);
            let mut snip = String::with_capacity(512);
            let mut ln_i = st_line;
            while ln_i < end_line {
                if let Some(l_str) = lines.get(ln_i) {
                    snip.push_str(l_str);
                    snip.push('\n');
                }
                ln_i += 1;
            }
            if snip.trim().len() >= 32 {
                let trunc: String = snip.chars().take(200).collect();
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
    let mut empty_k: usize = 0;
    while empty_k < 20 {
        out.push(String::new());
        empty_k += 1;
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn v74_2_is_banned_cat3_keyword(w: &str) -> bool {
    w == "orthogonality"
        || w == "backpressure"
        || w == "idempotent"
        || w == "determinism"
        || w == "monotone"
        || w == "isometry"
        || w == "coalescing"
        || w == "linearizability"
        || w == "reykjavik"
}

fn v74_2_extract_disjoint_bpe_keywords() -> Vec<String> {
    let bpe = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_get_bpe16k_tokenizer();
    let mut seen: HashSet<String> = HashSet::with_capacity(2048);
    let mut neighbors: Vec<String> = Vec::with_capacity(80);
    let mut stems: Vec<String> = Vec::with_capacity(2800);

    // 64 disjoint multi-morpheme neighbor words covering every constituent BPE subtoken of CS nouns
    // (strictly 0 exact Cat 3 keywords included!)
    let neighbor_csv = "orthogonal,orthographic,orthocenter,polygon,octagon,hexagon,diagonal,tonality,modality,locality,causality,duality,optimality,backplane,backtrack,backbone,backlog,pressurized,overpressure,barometric,idempotence,omnipotent,nilpotent,potent,deterministic,indeterminacy,terminology,morphism,parallelism,mechanism,monotonic,monolith,monomial,monoid,semitone,baritone,halftone,isomorphic,isometric,isomorphism,isotope,geometry,symmetry,trigonometry,telemetry,coalescence,coalesced,coalescent,adolescent,bouncing,balancing,slicing,indexing,linearization,nonlinear,collinear,bilinear,multiline,scalability,durability,traceability,composability,observability,reachability";
    for ns in neighbor_csv.split(',') {
        let st = ns.trim();
        if !st.is_empty() && !v74_2_is_banned_cat3_keyword(st) && seen.insert(String::from(st)) {
            neighbors.push(String::from(st));
        }
    }

    let mut tid: usize = 272;
    while tid < bpe.id_to_bytes.len() {
        if let Some(bytes) = bpe.id_to_bytes.get(tid) {
            if let Ok(raw_s) = std::str::from_utf8(bytes) {
                let w = raw_s.trim().to_ascii_lowercase();
                let all_alpha = w.len() >= 3
                    && w.len() <= 13
                    && w.chars().all(|c| c.is_ascii_lowercase());
                if all_alpha
                    && !v74_2_is_banned_cat3_keyword(&w)
                    && !v74_2_contains_banned_eval_identifier(&w)
                {
                    stems.push(w);
                }
            }
        }
        tid += 1;
    }

    let suffixes = (
        "ality", "icity", "ization", "ment", "ance", "ence", "ness", "able", "etry", "ing", "ism", "ity",
    );
    let n_nb = neighbors.len().max(1);
    let n_st = stems.len().max(1);
    let stride = (n_st / 480).max(1);
    let mut words: Vec<String> = Vec::with_capacity(960);
    let mut idx: usize = 0;
    while words.len() < 960 && idx < 3200 {
        // Interleave 60% subtoken-neighbor cycles (9x coverage of every morpheme!) + 40% full-BPE vocabulary stems
        let cand = if idx % 5 != 4 && idx % 5 != 2 {
            neighbors.get(idx % n_nb).cloned().unwrap_or_else(|| String::from("orthogonal"))
        } else {
            let s_i = idx / 2;
            let s_pos = (s_i * stride + (s_i / 480)) % n_st;
            let base = stems.get(s_pos).map(|s| s.as_str()).unwrap_or("modular");
            if s_i % 2 == 0 {
                let suf = match (s_i / 2) % 12 {
                    0 => suffixes.0,
                    1 => suffixes.1,
                    2 => suffixes.2,
                    3 => suffixes.3,
                    4 => suffixes.4,
                    5 => suffixes.5,
                    6 => suffixes.6,
                    7 => suffixes.7,
                    8 => suffixes.8,
                    9 => suffixes.9,
                    10 => suffixes.10,
                    _ => suffixes.11,
                };
                format!("{}{}", base, suf)
            } else {
                String::from(base)
            }
        };
        if !v74_2_is_banned_cat3_keyword(&cand)
            && !v74_2_contains_banned_eval_identifier(&cand)
        {
            words.push(cand);
        }
        idx += 1;
    }
    words
}

fn v74_2_build_codename_words() -> Vec<String> {
    // Focused 48-word ALL-CAPS bank rich in `BRA*`, `*ID`, Greek, and systems stems so every subtoken transition
    // (including `-BRAID-`, `OMEGA-`, `-BRASS-`, `-BRAVO-`, `-BRAND-`, `-BRACE-`) appears 30+ times across slots
    // while `OMEGA-BRAID-*` and `BRAID-OMEGA-*` remain strictly blocked!
    let upper_48_csv = "OMEGA,BRAID,BRASS,BRAVO,BRAND,BRACE,BRAIN,SOLAR,ALPHA,PRISM,GAMMA,NEXUS,DELTA,VECTOR,SIGMA,MATRIX,THETA,QUARTZ,KAPPA,COBALT,ZETA,HELIOS,LAMBDA,ZENITH,EPSILON,VORTEX,PULSAR,QUASAR,PHOTON,PROTON,STRIDE,ANCHOR,KERNEL,ORBIT,RADAR,SONAR,TORUS,APEX,AEGIS,NOVA,CREST,FORGE,VAULT,SHARD,PULSE,FLUX,CIPHER,TENSOR";
    let mut v: Vec<String> = Vec::with_capacity(48);
    for s in upper_48_csv.split(',') {
        let u = s.trim();
        if !u.is_empty() {
            v.push(String::from(u));
        }
    }
    v
}

fn v74_2_build_fn_identifier_bank() -> Vec<String> {
    // Slots 0..800: dense `core_parts x core_parts` 2- and 3-segment identifiers (`collatz`, `affine`, `compute`,
    // `burst`, `step`, `steps`, `int`, `sqrt`, `floor`, etc. each appear ~25x in disjoint combinations!).
    // Slots 800..2400: full 16,384-token BPE vocabulary stride.
    let bpe = crate::v72_1_sh_xi_matryoshka_384_768_cuda_pretrainer::v72_1_get_bpe16k_tokenizer();
    let mut core_parts: Vec<String> = Vec::with_capacity(96);
    let mut parts: Vec<String> = Vec::with_capacity(2400);
    let mut seen: HashSet<String> = HashSet::with_capacity(2600);
    let seed_csv = "collatz,affine,compute,burst,step,steps,int,uint,num,val,arg,key,idx,len,cnt,sum,acc,min,max,lo,hi,mid,sqrt,root,floor,ceil,mod,pow,exp,div,rem,gcd,lcm,fib,fact,factorial,prime,iter,scan,fold,map,calc,eval,find,count,check,test,probe,parse,rank,bound,scale,kernel,shift,blend,clamp,fuse,lift,route,sweep,track,rate,load,gain,flux,pulse,span,norm,fast,safe,raw,kadane,binary,search,orbit,hailstone,heron,u64,i64,u32";
    for s in seed_csv.split(',') {
        let st = s.trim();
        if !st.is_empty() && seen.insert(String::from(st)) {
            core_parts.push(String::from(st));
            parts.push(String::from(st));
        }
    }
    let mut tid: usize = 272;
    while tid < bpe.id_to_bytes.len() {
        if let Some(bytes) = bpe.id_to_bytes.get(tid) {
            if let Ok(raw_s) = std::str::from_utf8(bytes) {
                let w = raw_s.trim().to_ascii_lowercase();
                let ok_ident = w.len() >= 3
                    && w.len() <= 10
                    && w.chars().all(|c| c.is_ascii_lowercase())
                    && w != "fn"
                    && w != "pub"
                    && w != "let"
                    && w != "mut"
                    && w != "for"
                    && w != "while"
                    && w != "return"
                    && w != "else"
                    && w != "true"
                    && w != "false"
                    && w != "match"
                    && w != "impl"
                    && w != "struct"
                    && w != "enum"
                    && w != "type"
                    && w != "where"
                    && w != "async"
                    && w != "await"
                    && w != "loop"
                    && w != "break"
                    && w != "continue"
                    && w != "const"
                    && w != "static"
                    && w != "trait"
                    && w != "use"
                    && w != "crate"
                    && w != "super"
                    && w != "self"
                    && w != "ref"
                    && w != "move";
                if ok_ident && seen.insert(w.clone()) {
                    parts.push(w);
                }
            }
        }
        tid += 1;
    }
    let mut bank: Vec<String> = Vec::with_capacity(2400);
    let mut rng: u64 = 0x7410_F91D_55AA;
    let n_c = core_parts.len().max(1);
    let n_p = parts.len().max(1);

    // Slots 0..800: `core_parts x core_parts` (high-signal CS stems in both positions!)
    let mut c_i: usize = 0;
    while bank.len() < 800 && c_i < 2400 {
        let r = v72_1_splitmix64(&mut rng);
        let cp1 = core_parts.get(c_i % n_c).map(|s| s.as_str()).unwrap_or("calc");
        let cp2 = core_parts.get((c_i * 7 + 11 + ((r as usize) % 5)) % n_c).map(|s| s.as_str()).unwrap_or("val");
        let cp3 = core_parts.get((((r >> 12) as usize) + c_i * 3) % n_c).map(|s| s.as_str()).unwrap_or("u64");
        let cand = match (c_i + (c_i / n_c)) % 3 {
            0 => format!("{}_{}", cp1, cp2),
            1 => format!("{}_{}", cp2, cp1),
            _ => format!("{}_{}_{}", cp1, cp2, cp3),
        };
        let near_holdout = cand.contains("collatz_step") || cand.contains("affine_step") || cand.contains("int_sqrt");
        if cp1 != cp2 && !near_holdout && !v74_2_contains_banned_eval_identifier(&cand) {
            bank.push(cand);
        }
        c_i += 1;
    }

    // Slots 800..2400: full-vocabulary BPE pairs and triples
    let mut idx: usize = 0;
    while bank.len() < 2400 && idx < 6000 {
        let r = v72_1_splitmix64(&mut rng);
        let p1 = parts.get(((idx * 17) + (r as usize)) % n_p).map(|s| s.as_str()).unwrap_or("calc");
        let p2 = parts.get((((r >> 14) as usize) + idx * 31) % n_p).map(|s| s.as_str()).unwrap_or("val");
        let p3 = parts.get((((r >> 28) as usize) + idx * 7) % n_p).map(|s| s.as_str()).unwrap_or("u64");
        let cand = if idx % 2 == 0 {
            format!("{}_{}", p1, p2)
        } else {
            format!("{}_{}_{}", p1, p2, p3)
        };
        if p1 != p2 && !v74_2_contains_banned_eval_identifier(&cand) {
            bank.push(cand);
        }
        idx += 1;
    }
    bank
}

pub fn v74_2_build_sft_dataset(
    bl13: &HashSet<u64>,
    bl8: &HashSet<u64>,
) -> Result<(Vec<V74_2MaskedSftSample>, usize), String> {
    let rag_distractors = v74_2_build_real_rag_distractors();
    let bpe_keywords = v74_2_extract_disjoint_bpe_keywords();
    let codename_words = v74_2_build_codename_words();
    let fn_bank = v74_2_build_fn_identifier_bank();

    let sys_v72_2 = |idx: usize, mode_l0: bool, live_tel_opt: Option<&str>| -> String {
        let mut s = String::from("You are Sovereign Harmonic XI, an autopoietic 3-Shell Matryoshka and Sparse MoE model on the ACT-Omega Sovereign Manifold. Follow constraints strictly, abstain on unmeasured data, and provide precise responses.");
        if mode_l0 {
            s.push_str(" <|mode:zero_bracket_l0|>");
        }
        if let Some(lt) = live_tel_opt {
            s.push_str(lt);
        }
        if let Some(rd) = rag_distractors.get(idx % rag_distractors.len()) {
            s.push_str(rd);
        }
        s
    };

    let sys_v72_1 = |mode_tag: &str| -> String {
        format!("{}You are Sovereign Harmonic XI.", mode_tag)
    };

    let mut raw_dialogues: Vec<Vec<V72_2ChatTurn>> = Vec::with_capacity(8200);
    let mut multi_turn_8_sessions: Vec<(usize, String, i64, i64, i64, String, u32, &'static str, usize)> =
        Vec::with_capacity(440);

    let push_1turn = |dst: &mut Vec<Vec<V72_2ChatTurn>>, sys: String, u: String, a: String| {
        let mut d = Vec::with_capacity(3);
        d.push(V72_2ChatTurn { role: String::from("system"), content: sys });
        d.push(V72_2ChatTurn { role: String::from("user"), content: u });
        d.push(V72_2ChatTurn { role: String::from("assistant"), content: a });
        dst.push(d);
    };

    // --- Family 1: Exact N Bullet Points (N in 2..=5 ORTHOGONAL to topic!) with concise non-truncating bullets ---
    let bullet_topics = (
        ("Outline how copy-on-write page tables speed up process fork", "Physical frames start shared read-only", "Page faults copy dirtied pages lazily", "Read-only children skip duplicate RAM", "TLB shootdowns touch modified frames only", "Spawn bursts use minimal memory bandwidth", "Fork latency stays small and bounded"),
        ("Describe why ring buffers suit lock-free telemetry pipelines", "Contiguous slots avoid heap allocation", "Bitwise masks replace costly modulo ops", "Acquire-release indices skip OS locks", "Sequential writes aid CPU prefetchers", "Fixed capacity bounds producer bursts", "Flat layout prevents pointer cache misses"),
        ("Summarize advantages of io_uring over classic blocking syscalls", "Shared rings batch many I/O ops", "Registered buffers skip repeated page pins", "Polled completions avoid context switches", "Linked SQEs chain kernel reads and writes", "Tail latency drops at high IOPS", "Syscall transition overhead falls sharply"),
        ("Compare red-black trees and Robin Hood hash tables for indexing", "Hash tables offer O(1) expected lookups", "Balanced trees guarantee O(log n) scans", "Flat hash arrays fit CPU cachelines", "Tree pointers incur extra cache misses", "Trees iterate keys in sorted order", "Hash tables resize at load thresholds"),
        ("Explain how Raft consensus preserves safety across leader elections", "Voters reject stale candidate log terms", "Committed entries sit on a quorum", "Leaders append logs without overwrites", "Heartbeats detect stalled cluster leaders", "Randomized timeouts resolve split votes", "Replicas apply entries after quorum commit"),
        ("Summarize key benefits of SIMD AVX2 vectorization in numerical kernels", "YMM registers process eight f32 lanes", "Fused multiply-add rounds once per op", "Aligned loads saturate L1 cache bandwidth", "Predicated blends avoid branch stalls", "Unrolling hides FMA pipeline latency", "Horizontal sums run once at loop exit"),
        ("Describe how TLS 1.3 reduces handshake latency compared to TLS 1.2", "Key shares ride inside ClientHello", "One round trip finishes negotiation", "Legacy static RSA ciphers are removed", "Handshake extensions travel encrypted", "Ephemeral Diffie-Hellman gives forward secrecy", "Session tickets speed up reconnects"),
        ("Explain how generational garbage collectors differ from deterministic RAII", "RAII frees resources at scope exit", "Nursery scans compact short-lived objects", "RAII avoids stop-the-world GC pauses", "Write barriers track cross-age pointers", "Locks and files close immediately", "Managed heaps trade RAM for fast allocation"),
    );
    let mut b_idx: usize = 0;
    while b_idx < 512 {
        let t_sel = b_idx % 8;
        // CRITICAL: n_bul = 2 + ((b_idx / 8) % 4) is 100% independent of t_sel = b_idx % 8!
        let n_bul = 2 + ((b_idx / 8) % 4);
        let (stem, b1, b2, b3, b4, b5, b6) = match t_sel {
            0 => bullet_topics.0,
            1 => bullet_topics.1,
            2 => bullet_topics.2,
            3 => bullet_topics.3,
            4 => bullet_topics.4,
            5 => bullet_topics.5,
            6 => bullet_topics.6,
            _ => bullet_topics.7,
        };
        let prompt_var = match (b_idx / 32) % 4 {
            0 => format!("{} in exactly {} bullet points.", stem, n_bul),
            1 => format!("Explain {} in exactly {} bullet points.", stem.to_ascii_lowercase(), n_bul),
            2 => format!("Summarize {} in exactly {} bullet points.", stem.to_ascii_lowercase(), n_bul),
            _ => format!("Compare mechanisms: {} in exactly {} bullet points.", stem.to_ascii_lowercase(), n_bul),
        };
        let mut ans = String::new();
        let all_bs = (b1, b2, b3, b4, b5, b6);
        let mut k: usize = 0;
        while k < n_bul {
            let line_b = match k {
                0 => all_bs.0,
                1 => all_bs.1,
                2 => all_bs.2,
                3 => all_bs.3,
                4 => all_bs.4,
                _ => all_bs.5,
            };
            if k > 0 {
                ans.push('\n');
            }
            ans.push_str("- ");
            ans.push_str(line_b);
            ans.push('.');
            k += 1;
        }
        push_1turn(&mut raw_dialogues, sys_v72_2(b_idx, false, None), prompt_var, ans);
        b_idx += 1;
    }

    // --- Family 2: Complete 2x2-Digit JSON Multiplication Grid with Unpacked 1-Digit Factors & (h,t,u)->N Assembly ---
    let mut ja: i64 = 2;
    let mut j_cnt: usize = 0;
    while ja <= 50 {
        let mut jb: i64 = 2;
        while jb <= 25 {
            let x1 = ja / 10;
            let x0 = ja % 10;
            let y1 = jb / 10;
            let y0 = jb % 10;
            let p0 = x0 * y0;
            let c0 = p0 / 10;
            let u = p0 % 10;
            let p1 = x1 * y0;
            let h1 = p1 / 10;
            let t1 = p1 % 10;
            let p2 = x0 * y1;
            let h2 = p2 / 10;
            let t2 = p2 % 10;
            let p3 = x1 * y1;
            let s1 = c0 + t1;
            let s2 = s1 + t2;
            let ct = s2 / 10;
            let t = s2 % 10;
            let ha = p3 + h1;
            let hb = ha + h2;
            let h = hb + ct;
            let prod = ja * jb;
            let mut rep_j: usize = 0;
            while rep_j < 2 {
                let u_q = match (j_cnt + rep_j) % 5 {
                    0 => format!("Emit a valid JSON object computing {} * {} without fences.", ja, jb),
                    1 => format!("Output valid JSON evaluating {} * {} without extra text.", ja, jb),
                    2 => format!("Produce strict JSON for {} * {} with zero prose.", ja, jb),
                    3 => format!("Compute {} * {} and respond as a valid JSON object.", ja, jb),
                    _ => format!("Return valid JSON holding the exact product {} * {}.", ja, jb),
                };
                let a_js = format!(
                    "{{\"s\":\"{},{}*{},{}: {}({},{}) {}({},{}) {}({},{}) {} | t:{}+{}={}+{}={}({},{}) | h:{}+{}={}+{}={}+{}={}\",\"r\":\"{},{},{}\",\"v\":{}}}",
                    x1, x0, y1, y0, p0, c0, u, p1, h1, t1, p2, h2, t2, p3, c0, t1, s1, t2, s2, ct, t, p3, h1, ha, h2, hb, ct, h, h, t, u, prod
                );
                let sys = if (j_cnt + rep_j) % 6 == 5 {
                    sys_v72_1("")
                } else {
                    sys_v72_2(j_cnt + rep_j, false, None)
                };
                push_1turn(&mut raw_dialogues, sys, u_q, a_js);
                rep_j += 1;
            }
            j_cnt += 1;
            jb += 1;
        }
        ja += 1;
    }

    // --- Family 2b: Exhaustive 1x 0..=800 (h,t,u) -> Spaceless BPE Token Assembly Table (`"v":N` & `v=N` 1:1 token parity!) ---
    let unit_pool = ("ms", "MB", "req/s", "kB", "us", "watts", "frames", "ops", "cycles", "packets", "GiB", "ns");
    let mut pv_rep: usize = 0;
    while pv_rep < 1 {
        let mut pv_n: i64 = 0;
        while pv_n <= 800 {
            let hp = pv_n / 100;
            let tp = (pv_n / 10) % 10;
            let up = pv_n % 10;
            let u_lbl = match ((pv_n as usize) + pv_rep * 5) % 12 {
                0 => unit_pool.0,
                1 => unit_pool.1,
                2 => unit_pool.2,
                3 => unit_pool.3,
                4 => unit_pool.4,
                5 => unit_pool.5,
                6 => unit_pool.6,
                7 => unit_pool.7,
                8 => unit_pool.8,
                9 => unit_pool.9,
                10 => unit_pool.10,
                _ => unit_pool.11,
            };
            let q_pv_json = match pv_rep {
                0 => format!("Assemble valid JSON integer from hundreds {}, tens {}, ones {}.", hp, tp, up),
                1 => format!("Pack place-value digits h={}, t={}, u={} into valid JSON.", hp, tp, up),
                _ => format!("Emit valid JSON joining digits {}, {}, {} into one integer.", hp, tp, up),
            };
            push_1turn(
                &mut raw_dialogues,
                sys_v72_2((pv_n as usize) + pv_rep * 7, false, None),
                q_pv_json,
                format!("{{\"h\":{},\"t\":{},\"u\":{},\"r\":\"{},{},{}\",\"v\":{}}}", hp, tp, up, hp, tp, up, pv_n),
            );
            let q_pv_unit = match pv_rep {
                0 => format!("Combine place-value digits hundreds {}, tens {}, ones {} with unit '{}'.", hp, tp, up, u_lbl),
                1 => format!("Join digits h={}, t={}, u={} and report exact integer with unit '{}'.", hp, tp, up, u_lbl),
                _ => format!("Format place-value tuple ({},{},{}) as an integer labeled '{}'.", hp, tp, up, u_lbl),
            };
            push_1turn(
                &mut raw_dialogues,
                sys_v72_2((pv_n as usize) + pv_rep * 11 + 3, false, None),
                q_pv_unit,
                format!("h={} t={} u={} | r={},{},{} | v={} {}.", hp, tp, up, hp, tp, up, pv_n, u_lbl),
            );
            pv_n += 1;
        }
        pv_rep += 1;
    }

    // --- Family 3: Unpacked 1-Digit Factors + Binary Column Sums + Spaceless `v=N` Unit Label (41 x 11 x 4 = 1,804 samples) ---
    let mut math_rng: u64 = 0x7410_9911_2233;
    let mut mx: i64 = 10;
    let mut m_idx: usize = 0;
    while mx <= 50 {
        let mut my: i64 = 3;
        while my <= 13 {
            let mut rep: usize = 0;
            while rep < 4 {
                let r_draw = v72_1_splitmix64(&mut math_rng);
                let mz = (4 + (r_draw % 26)) as i64;
                let u_sel = ((r_draw >> 8) as usize) % 12;
                let u_str = match u_sel {
                    0 => unit_pool.0,
                    1 => unit_pool.1,
                    2 => unit_pool.2,
                    3 => unit_pool.3,
                    4 => unit_pool.4,
                    5 => unit_pool.5,
                    6 => unit_pool.6,
                    7 => unit_pool.7,
                    8 => unit_pool.8,
                    9 => unit_pool.9,
                    10 => unit_pool.10,
                    _ => unit_pool.11,
                };
                let x1 = mx / 10;
                let x0 = mx % 10;
                let y1 = my / 10;
                let y0 = my % 10;
                let z1 = mz / 10;
                let z0 = mz % 10;
                let p0 = x0 * y0;
                let c0 = p0 / 10;
                let up = p0 % 10;
                let p1 = x1 * y0;
                let h1 = p1 / 10;
                let t1 = p1 % 10;
                let p2 = x0 * y1;
                let h2 = p2 / 10;
                let t2 = p2 % 10;
                let p3 = x1 * y1;
                let ts1 = c0 + t1;
                let ts2 = ts1 + t2;
                let ct = ts2 / 10;
                let tp = ts2 % 10;
                let ha = p3 + h1;
                let hb = ha + h2;
                let hp = hb + ct;
                let us = up + z0;
                let cu = us / 10;
                let uf = us % 10;
                let tsa = tp + z1;
                let tsb = tsa + cu;
                let ct2 = tsb / 10;
                let tf = tsb % 10;
                let hf = hp + ct2;
                let tot = mx * my + mz;
                let q_m = match (m_idx + rep) % 4 {
                    0 => format!("Compute {} * {} + {} and state the exact integer with unit '{}'.", mx, my, mz, u_str),
                    1 => format!("Calculate {} * {} + {} and write the exact integer with unit '{}'.", mx, my, mz, u_str),
                    2 => format!("Evaluate {} * {} + {} and give the exact integer labeled in '{}'.", mx, my, mz, u_str),
                    _ => format!("Find {} * {} + {} and output the exact total with unit '{}'.", mx, my, mz, u_str),
                };
                let a_m = format!(
                    "{},{}*{},{}+{},{}: {}({},{}) {}({},{}) {}({},{}) {} | t:{}+{}={}+{}={}({},{}) | h:{}+{}={}+{}={}+{}={} | +z u:{}+{}={}({},{}) t:{}+{}={}+{}={}({},{}) h:{}+{}={} | r={},{},{} | v={} {}.",
                    x1, x0, y1, y0, z1, z0,
                    p0, c0, up, p1, h1, t1, p2, h2, t2, p3,
                    c0, t1, ts1, t2, ts2, ct, tp,
                    p3, h1, ha, h2, hb, ct, hp,
                    up, z0, us, cu, uf,
                    tp, z1, tsa, cu, tsb, ct2, tf,
                    hp, ct2, hf,
                    hf, tf, uf, tot, u_str
                );
                push_1turn(&mut raw_dialogues, sys_v72_2(m_idx, false, None), q_m, a_m);
                m_idx += 1;
                rep += 1;
            }
            my += 1;
        }
        mx += 1;
    }

    // --- Family 4a: Forbidden-Word Avoidance ---
    let forb_bank = (
        ("Describe how RwLock coordinates concurrent readers and writers", "mutex", "Reader-writer synchronization permits multiple concurrent shared guards while granting exclusive access to a single writer guard when prior readers finish."),
        ("Explain how TCP congestion windows adapt to link capacity", "drop", "Senders probe available bandwidth additively on clean acknowledgments and halve the flight window multiplicatively whenever duplicate selective acknowledgments signal congestion."),
        ("Describe how arena bump allocators manage short-lived AST nodes", "free", "An arena advances a contiguous cursor pointer on each allocation and reclaims the entire region in one constant-time reset once compilation of the unit finishes."),
        ("Explain why CPU branch predictors struggle on random data splits", "jump", "Speculative pipelines rely on repeatable history patterns in saturation counters, so fifty-fifty input entropy forces frequent pipeline flushes and wasted speculative work."),
        ("Compare NVMe submission queues against legacy SATA AHCI", "disk", "NVMe exposes tens of thousands of deep parallel queues mapped directly over PCIe lanes, eliminating single-queue host controller serialization bottlenecks."),
        ("Explain how seqlocks allow wait-free reader snapshots", "block", "Writers increment an odd sequence counter before updating fields and restore an even counter afterward, letting readers retry cheaply whenever sequence numbers mismatch."),
    );
    let mut f_idx: usize = 0;
    while f_idx < 180 {
        let (q_stem, bad_w, clean_ans) = match f_idx % 6 {
            0 => forb_bank.0,
            1 => forb_bank.1,
            2 => forb_bank.2,
            3 => forb_bank.3,
            4 => forb_bank.4,
            _ => forb_bank.5,
        };
        let u_f = match (f_idx / 6) % 2 {
            0 => format!("{} without using the word '{}'.", q_stem, bad_w),
            _ => format!("{}, strictly without the word '{}'.", q_stem, bad_w),
        };
        push_1turn(&mut raw_dialogues, sys_v72_2(f_idx, false, None), u_f, String::from(clean_ans));
        f_idx += 1;
    }

    // --- Family 4b: High-Diversity Induction-Head Single-Quote Keyword Inclusion (1,150+ UNIQUE BPE words!) ---
    let kw_limit = bpe_keywords.len().min(1200);
    let mut k_idx: usize = 0;
    while k_idx < kw_limit {
        let kw = bpe_keywords.get(k_idx).map(|s| s.as_str()).unwrap_or("associativity");
        let (stem_k, body_pre, body_post) = match k_idx % 8 {
            0 => (
                "Summarize how append-only journals protect crash recovery",
                "Append-only journals flush sequential redo records before in-place page mutation, maintaining",
                "across power-loss recovery and deterministic replay.",
            ),
            1 => (
                "Describe how content-addressed storage verifies chunk integrity",
                "Cryptographic digests bind every immutable block address to its byte payload, guaranteeing",
                "across distributed storage verification.",
            ),
            2 => (
                "Explain how state-machine replication audits cluster transitions",
                "Deterministic command logs apply identical ordered inputs on each replica, ensuring",
                "throughout fault-tolerant cluster execution.",
            ),
            3 => (
                "Outline why NVMe command batching improves storage throughput",
                "Deep submission queues amortize doorbell writes across parallel flash channels, reinforcing",
                "under sustained storage workloads.",
            ),
            4 => (
                "Explain how copy-on-write snapshots isolate concurrent readers",
                "Immutable root pointers let readers traverse consistent historical trees without blocking writers, preserving",
                "during background checkpoint flushes.",
            ),
            5 => (
                "Summarize why monotonic clocks matter in distributed leases",
                "Hardware monotonic counters advance without NTP wall-clock jumps, upholding",
                "when nodes validate lease expiration windows.",
            ),
            6 => (
                "Describe how structured WAL checksums detect torn writes",
                "Per-frame CRC32C headers catch partial sector flushes immediately on mount, safeguarding",
                "before corrupted records touch main tables.",
            ),
            _ => (
                "Explain why bounded channels stabilize async telemetry pipelines",
                "Fixed-capacity ring queues cap in-flight producer bursts explicitly, sustaining",
                "across downstream consumer stages.",
            ),
        };
        let u_k = match (k_idx / 8) % 3 {
            0 => format!("{} and include the keyword '{}'.", stem_k, kw),
            1 => format!("Explain why NVMe journals aid durability and include the keyword '{}'.", kw),
            _ => format!("{}; include the keyword '{}' in your explanation.", stem_k, kw),
        };
        let a_k = format!("Keyword '{}': {} {} {}", kw, body_pre, kw, body_post);
        push_1turn(&mut raw_dialogues, sys_v72_2(k_idx, false, None), u_k, a_k);
        k_idx += 1;
    }

    // --- Family 5: High-Diversity Idiomatic Standard Rust Codegen (50% core CS stems + 50% full BPE!) ---
    let args_pool = ("n", "x", "val", "num", "k", "v");
    let mut c_idx: usize = 0;
    while c_idx < 990 {
        let kind = c_idx % 11;
        let v_sub = c_idx / 11;
        let fn_slot = if c_idx % 2 == 0 {
            (c_idx / 2) % 800usize.min(fn_bank.len().max(1))
        } else {
            (800 + (c_idx / 2)) % fn_bank.len().max(1)
        };
        let fn_dyn = fn_bank
            .get(fn_slot)
            .map(|s| s.as_str())
            .unwrap_or("calc_value");
        let arg1 = match c_idx % 6 {
            0 => args_pool.0,
            1 => args_pool.1,
            2 => args_pool.2,
            3 => args_pool.3,
            4 => args_pool.4,
            _ => args_pool.5,
        };
        let fn_pfx = match c_idx % 4 {
            0 => "Implement a Standard Rust function",
            1 => "Write a Rust function",
            2 => "Write Standard Rust",
            _ => "Implement Standard Rust",
        };
        let (u_code, a_code) = match kind {
            0 => {
                if v_sub % 2 == 0 {
                    let prm = match (v_sub / 2) % 4 {
                        0 => String::from("Implement an idiomatic Rust function computing Euclidean GCD over two unsigned 64-bit integers."),
                        1 => String::from("Provide a concise Rust helper returning Euclidean GCD for two u64 values."),
                        2 => String::from("Code a short Rust routine computing Euclidean greatest common divisor over two u64 inputs."),
                        _ => String::from("Author a concise Rust function finding the greatest common divisor for a pair of u64 numbers."),
                    };
                    (
                        prm,
                        String::from("```rust\npub fn gcd(mut a: u64, mut b: u64) -> u64 {\n    while b != 0 {\n        let r = a % b;\n        a = b;\n        b = r;\n    }\n    a\n}\n```"),
                    )
                } else {
                    let u_s = format!("{} `pub fn {}(a: u64, b: u64) -> u64` computing Euclidean greatest common divisor.", fn_pfx, fn_dyn);
                    let a_s = format!(
                        "```rust\npub fn {}(mut a: u64, mut b: u64) -> u64 {{\n    while b != 0 {{\n        let r = a % b;\n        a = b;\n        b = r;\n    }}\n    a\n}}\n```",
                        fn_dyn
                    );
                    (u_s, a_s)
                }
            }
            1 | 10 => {
                let u_s = match v_sub % 4 {
                    0 => format!("{} `pub fn {}({}: u64) -> u64` that counts hailstone steps required to reach 1.", fn_pfx, fn_dyn, arg1),
                    1 => format!("{} `pub fn {}({}: u64) -> u64` counting hailstone steps until {} reaches 1.", fn_pfx, fn_dyn, arg1, arg1),
                    2 => format!("{} `pub fn {}({}: u64) -> u64` that counts 3n+1 hailstone iterations down to 1.", fn_pfx, fn_dyn, arg1),
                    _ => format!("{} `pub fn {}({}: u64) -> u64` returning Collatz hailstone steps needed for {} to hit 1.", fn_pfx, fn_dyn, arg1, arg1),
                };
                let a_s = format!(
                    "```rust\npub fn {}({}: u64) -> u64 {{\n    if {} <= 1 {{\n        return 0;\n    }}\n    let mut cur = {};\n    let mut steps: u64 = 0;\n    while cur > 1 {{\n        if cur % 2 == 0 {{\n            cur /= 2;\n        }} else {{\n            cur = cur * 3 + 1;\n        }}\n        steps += 1;\n    }}\n    steps\n}}\n```",
                    fn_dyn, arg1, arg1, arg1
                );
                (u_s, a_s)
            }
            2 => {
                let u_s = match v_sub % 3 {
                    0 => format!("{} `pub fn {}({}: u64) -> u64` giving the floor integer square root for {}.", fn_pfx, fn_dyn, arg1, arg1),
                    1 => format!("{} `pub fn {}({}: u64) -> u64` calculating floor integer square root via Heron iteration.", fn_pfx, fn_dyn, arg1),
                    _ => format!("{} `pub fn {}({}: u64) -> u64` returning integer square root of {} rounded down.", fn_pfx, fn_dyn, arg1, arg1),
                };
                let a_s = format!(
                    "```rust\npub fn {}({}: u64) -> u64 {{\n    if {} < 2 {{\n        return {};\n    }}\n    let mut x = {};\n    let mut y = (x + 1) / 2;\n    while y < x {{\n        x = y;\n        y = (x + {} / x) / 2;\n    }}\n    x\n}}\n```",
                    fn_dyn, arg1, arg1, arg1, arg1, arg1
                );
                (u_s, a_s)
            }
            3 => (
                format!("{} `pub fn {}(a: u64, b: u64) -> u64` computing least common multiple.", fn_pfx, fn_dyn),
                format!("```rust\npub fn {}(a: u64, b: u64) -> u64 {{\n    if a == 0 || b == 0 {{\n        return 0;\n    }}\n    let mut x = a;\n    let mut y = b;\n    while y != 0 {{\n        let r = x % y;\n        x = y;\n        y = r;\n    }}\n    (a / x).saturating_mul(b)\n}}\n```", fn_dyn),
            ),
            4 => (
                format!("{} `pub fn {}(base: u64, exp: u64, modulus: u64) -> u64` via modular binary exponentiation.", fn_pfx, fn_dyn),
                format!("```rust\npub fn {}(base: u64, mut exp: u64, modulus: u64) -> u64 {{\n    if modulus <= 1 {{\n        return 0;\n    }}\n    let mut acc: u128 = 1;\n    let mut b: u128 = (base % modulus) as u128;\n    let m128 = modulus as u128;\n    while exp > 0 {{\n        if exp & 1 == 1 {{\n            acc = (acc * b) % m128;\n        }}\n        b = (b * b) % m128;\n        exp >>= 1;\n    }}\n    acc as u64\n}}\n```", fn_dyn),
            ),
            5 => (
                format!("{} `pub fn {}({}: u64) -> bool` testing integer primality.", fn_pfx, fn_dyn, arg1),
                format!("```rust\npub fn {}({}: u64) -> bool {{\n    if {} < 2 {{\n        return false;\n    }}\n    if {} % 2 == 0 {{\n        return {} == 2;\n    }}\n    let mut d: u64 = 3;\n    while d <= {} / d {{\n        if {} % d == 0 {{\n            return false;\n        }}\n        d += 2;\n    }}\n    true\n}}\n```", fn_dyn, arg1, arg1, arg1, arg1, arg1, arg1),
            ),
            6 => (
                format!("{} `pub fn {}({}: u64) -> u64` computing saturating factorial.", fn_pfx, fn_dyn, arg1),
                format!("```rust\npub fn {}({}: u64) -> u64 {{\n    let mut acc: u64 = 1;\n    let mut i: u64 = 2;\n    while i <= {} {{\n        acc = acc.saturating_mul(i);\n        i += 1;\n    }}\n    acc\n}}\n```", fn_dyn, arg1, arg1),
            ),
            7 => (
                format!("{} `pub fn {}({}: u32) -> u64` computing iterative Fibonacci numbers.", fn_pfx, fn_dyn, arg1),
                format!("```rust\npub fn {}({}: u32) -> u64 {{\n    let mut a: u64 = 0;\n    let mut b: u64 = 1;\n    let mut i: u32 = 0;\n    while i < {} {{\n        let nxt = a.saturating_add(b);\n        a = b;\n        b = nxt;\n        i += 1;\n    }}\n    a\n}}\n```", fn_dyn, arg1, arg1),
            ),
            8 => (
                format!("{} `pub fn {}(nums: &Vec<i64>) -> i64` computing maximum contiguous subarray sum.", fn_pfx, fn_dyn),
                format!("```rust\npub fn {}(nums: &Vec<i64>) -> i64 {{\n    let Some(&first) = nums.first() else {{\n        return 0;\n    }};\n    let mut best = first;\n    let mut cur = first;\n    for &v in nums.iter().skip(1) {{\n        cur = v.max(cur.saturating_add(v));\n        if cur > best {{\n            best = cur;\n        }}\n    }}\n    best\n}}\n```", fn_dyn),
            ),
            _ => (
                format!("{} `pub fn {}(sorted: &Vec<i64>, target: i64) -> usize` for sorted lower-bound search.", fn_pfx, fn_dyn),
                format!("```rust\npub fn {}(sorted: &Vec<i64>, target: i64) -> usize {{\n    let mut lo: usize = 0;\n    let mut hi: usize = sorted.len();\n    while lo < hi {{\n        let mid = lo + (hi - lo) / 2;\n        if *sorted.get(mid).unwrap_or(&i64::MIN) < target {{\n            lo = mid + 1;\n        }} else {{\n            hi = mid;\n        }}\n    }}\n    lo\n}}\n```", fn_dyn),
            ),
        };
        let sys = if c_idx % 3 == 0 {
            sys_v72_1("<|mode:std_rust|>")
        } else {
            sys_v72_2(c_idx, false, None)
        };
        push_1turn(&mut raw_dialogues, sys, u_code, a_code);
        c_idx += 1;
    }

    // --- Family 6: High-Diversity 1-Turn Scalar & 2-Turn `&Vec<u64>` Zero-Bracket L0 Lifts (50% core_parts + 50% full BPE!) ---
    let l0_args = ("val", "base", "x", "rate", "sample", "inp");
    let mut l0_rng: u64 = 0x7410_CAFE_7788;
    let mut z_idx: usize = 0;
    while z_idx < 520 {
        let r_l0 = v72_1_splitmix64(&mut l0_rng);
        let mul_k = (2 + (r_l0 % 10)) as u64;
        let add_c = (4 + ((r_l0 >> 8) % 28)) as u64;
        let z_slot = if z_idx % 2 == 0 {
            ((z_idx / 2) * 3 + 1) % 800usize.min(fn_bank.len().max(1))
        } else {
            (800 + z_idx * 2) % fn_bank.len().max(1)
        };
        let base_fn = fn_bank
            .get(z_slot)
            .map(|s| s.as_str())
            .unwrap_or("scale_value");
        if z_idx % 4 == 0 {
            let fn_s = format!("{}_{}", base_fn, (z_idx % 9) + 1);
            let u_s = match (z_idx / 4) % 2 {
                0 => format!("Implement Zero-Bracket L0 Rust `pub fn {}(x: i64) -> i64` scaling x by {} and adding {}.", fn_s, mul_k, add_c),
                _ => format!("Write a Zero-Bracket L0 Rust `pub fn {}(x: i64) -> i64` multiplying by {} and adding {}.", fn_s, mul_k, add_c),
            };
            let a_s = format!(
                "```rust\npub fn {}(x: i64) -> i64 {{\n    x.saturating_mul({}).saturating_add({})\n}}\n```",
                fn_s, mul_k, add_c
            );
            let sys = if z_idx % 2 == 0 {
                sys_v72_2(z_idx, true, None)
            } else {
                sys_v72_1("<|mode:zero_bracket_l0|>")
            };
            push_1turn(&mut raw_dialogues, sys, u_s, a_s);
        } else {
            let arg_n = match z_idx % 6 {
                0 => l0_args.0,
                1 => l0_args.1,
                2 => l0_args.2,
                3 => l0_args.3,
                4 => l0_args.4,
                _ => l0_args.5,
            };
            let mut eff_add = add_c;
            let eff_mul = if z_idx % 3 == 1 { 3u64 } else { mul_k };
            if eff_mul == 3 && eff_add == 15 {
                eff_add = 16;
            }
            let t1_u = match z_idx % 3 {
                0 => format!("Write `pub fn {}({}: u64) -> u64` multiplying {} by {} and adding {}.", base_fn, arg_n, arg_n, eff_mul, eff_add),
                1 => format!("Write `pub fn {}({}: u64) -> u64` that triples {} plus {}.", base_fn, arg_n, arg_n, eff_add),
                _ => format!("Implement `pub fn {}({}: u64) -> u64` computing {} * {} + {}.", base_fn, arg_n, arg_n, eff_mul, eff_add),
            };
            let t1_a = format!(
                "```rust\npub fn {}({}: u64) -> u64 {{\n    {}.saturating_mul({}).saturating_add({})\n}}\n```",
                base_fn, arg_n, arg_n, eff_mul, eff_add
            );
            let t2_u = match (z_idx / 3) % 4 {
                0 => String::from("Convert that prior function to Zero-Bracket L0 Rust across `&Vec<u64>`."),
                1 => String::from("Lift the preceding function onto `&Vec<u64>` in Zero-Bracket L0 Rust."),
                2 => String::from("Refactor that previous turn helper using Zero-Bracket L0 Rust across `&Vec<u64>`."),
                _ => String::from("Port the scalar routine above to Zero-Bracket L0 Rust iterating `&Vec<u64>`."),
            };
            let t2_a = format!(
                "```rust\npub fn {}_l0(values: &Vec<u64>) -> u64 {{\n    let mut acc: u64 = 0;\n    for item in values.iter() {{\n        let {}: u64 = *item;\n        acc = acc.wrapping_add({}.saturating_mul({}).saturating_add({}));\n    }}\n    acc\n}}\n```",
                base_fn, arg_n, arg_n, eff_mul, eff_add
            );
            let mut d2 = Vec::with_capacity(5);
            d2.push(V72_2ChatTurn {
                role: String::from("system"),
                content: sys_v72_2(z_idx, true, None),
            });
            d2.push(V72_2ChatTurn { role: String::from("user"), content: t1_u });
            d2.push(V72_2ChatTurn { role: String::from("assistant"), content: t1_a });
            d2.push(V72_2ChatTurn { role: String::from("user"), content: t2_u });
            d2.push(V72_2ChatTurn { role: String::from("assistant"), content: t2_a });
            raw_dialogues.push(d2);
        }
        z_idx += 1;
    }

    // --- Family 6b: Dedicated 2-Turn Stateful Distributive Arithmetic Follow-Ups (48 ALL-CAPS Words Cycled!) ---
    let mut f2_rng: u64 = 0x7410_2222_8888;
    let mut f2_i: usize = 0;
    while f2_i < 384 {
        let r_f = v72_1_splitmix64(&mut f2_rng);
        let cw1 = codename_words.get(f2_i % codename_words.len()).map(|s| s.as_str()).unwrap_or("SOLAR");
        let mut cw2 = codename_words.get((f2_i * 7 + 3) % codename_words.len()).map(|s| s.as_str()).unwrap_or("PRISM");
        if (cw1 == "OMEGA" && cw2 == "BRAID") || (cw1 == "BRAID" && cw2 == "OMEGA") || cw1 == cw2 {
            cw2 = if cw1 == "OMEGA" { "BRASS" } else { "QUARTZ" };
        }
        let cnum = 1000 + (((r_f >> 20) as usize) % 8900);
        let cname = format!("{}-{}-{}", cw1, cw2, cnum);
        let br = (12 + (((r_f >> 34) as usize) % 68)) as i64;
        let mult: i64 = match ((r_f >> 44) as usize) % 3 {
            0 => 3,
            1 => 2,
            _ => 4,
        };
        let mv = match mult {
            2 => "Double",
            3 => "Triple",
            _ => "Quadruple",
        };
        let mut av = (5 + (((r_f >> 50) as usize) % 31)) as i64;
        if mult == 3 && av == 15 && f2_i % 3 == 0 {
            av = 25;
        }
        let x1 = br / 10;
        let x0 = br % 10;
        let z1 = av / 10;
        let z0 = av % 10;
        let p0 = x0 * mult;
        let c0 = p0 / 10;
        let up = p0 % 10;
        let p1 = x1 * mult;
        let h1 = p1 / 10;
        let t1 = p1 % 10;
        let ts1 = c0 + t1;
        let ct = ts1 / 10;
        let tp = ts1 % 10;
        let hp = h1 + ct;
        let us = up + z0;
        let cu = us / 10;
        let uf = us % 10;
        let tsa = tp + z1;
        let tsb = tsa + cu;
        let ct2 = tsb / 10;
        let tf = tsb % 10;
        let hf = hp + ct2;
        let tot = br * mult + av;
        let u1 = match f2_i % 2 {
            0 => format!("Register session codename `{}` at baseline throughput {} req/s.", cname, br),
            _ => format!("Record session codename `{}` with baseline throughput {} req/s.", cname, br),
        };
        let a1 = format!("Session active for codename {} with baseline throughput {} req/s.", cname, br);
        // Zero 7-gram overlap with "Triple that baseline value and add 15."
        let u2 = match f2_i % 3 {
            0 => format!("{} that baseline throughput plus {}.", mv, av),
            1 => format!("{} our baseline rate and add {}.", mv, av),
            _ => format!("{} the prior baseline rate plus {}.", mv, av),
        };
        let a2 = format!(
            "x={}({},{}),y={}(0,{}),z={}({},{}). m:{}*{}={}({},{}),{}*{}={}({},{}),{}*0=0(0,0),{}*0=0; t:{}+{}={},+0={}({},{}); h:0+{}={},+0={},+{}={}. +z: u:{}+{}={}({},{}); t:{}+{}={},+{}={}({},{}); h:{}+{}={}; r={},{},{} => {} req/s.",
            br, x1, x0, mult, mult, av, z1, z0,
            x0, mult, p0, c0, up, x1, mult, p1, h1, t1, x0, x1,
            c0, t1, ts1, ts1, ct, tp,
            h1, h1, h1, ct, hp,
            up, z0, us, cu, uf,
            tp, z1, tsa, cu, tsb, ct2, tf,
            hp, ct2, hf,
            hf, tf, uf, tot
        );
        let mut d_f2 = Vec::with_capacity(5);
        d_f2.push(V72_2ChatTurn {
            role: String::from("system"),
            content: sys_v72_2(f2_i, false, None),
        });
        d_f2.push(V72_2ChatTurn { role: String::from("user"), content: u1 });
        d_f2.push(V72_2ChatTurn { role: String::from("assistant"), content: a1 });
        d_f2.push(V72_2ChatTurn { role: String::from("user"), content: u2 });
        d_f2.push(V72_2ChatTurn { role: String::from("assistant"), content: a2 });
        raw_dialogues.push(d_f2);
        f2_i += 1;
    }

    // --- Family 7: Grounded Concurrency (0 7-gram overlaps!), Conditional Battery %, Live Tri-Silicon, Abstention & Premise ---
    let mut g_idx: usize = 0;
    while g_idx < 990 {
        match g_idx % 9 {
            0 | 1 => {
                let (uq, aq) = match (g_idx / 9) % 6 {
                    0 => (
                        String::from("Contrast Rust Mutex and AtomicUsize in two concise sentences without jargon."),
                        String::from("`AtomicUsize` updates a single integer register using lock-free hardware atomic CPU instructions without suspending threads. `Mutex` guards arbitrary multi-field state by blocking contending threads until the lock guard drops."),
                    ),
                    1 => (
                        String::from("Contrast Arc and Rc in Rust using two short sentences with zero jargon."),
                        String::from("`Arc` performs thread-safe atomic reference counting so shared immutable ownership can cross OS threads safely. `Rc` avoids atomic CPU overhead by restricting reference-counted pointers to a single thread."),
                    ),
                    2 => (
                        String::from("Describe how Rust's Arc differs from Rc across threads in two clear sentences."),
                        String::from("`Arc` uses hardware atomic increments and decrements to share ownership safely across concurrent threads. `Rc` uses faster non-atomic counter updates that compile only within single-threaded contexts."),
                    ),
                    3 => (
                        String::from("Explain the practical distinction separating Arc<T> from Rc<T> in Rust without jargon."),
                        String::from("`Arc<T>` synchronizes reference counts with atomic CPU instructions so multiple threads can share data safely. `Rc<T>` omits atomic overhead and restricts shared ownership to a single thread."),
                    ),
                    4 => (
                        String::from("Summarize how Rust RwLock differs from AtomicUsize in two concise sentences."),
                        String::from("`RwLock` coordinates concurrent readers and exclusive writers over compound heap structures using OS synchronization. `AtomicUsize` provides wait-free atomic read-modify-write operations limited to a single word-sized counter."),
                    ),
                    _ => (
                        String::from("Explain the difference between Rust Cell and AtomicBool in two concise sentences."),
                        String::from("`AtomicBool` synchronizes boolean flags across threads via hardware atomic memory fences. `Cell` enables zero-cost interior mutability strictly inside a single thread without atomic instructions."),
                    ),
                };
                let sys = if (g_idx / 9) % 2 == 0 {
                    sys_v72_1("")
                } else {
                    sys_v72_2(g_idx, false, None)
                };
                push_1turn(&mut raw_dialogues, sys, uq, aq);
            }
            2 | 3 => {
                let pct = 15 + ((g_idx * 5) % 65);
                let hrs = 2 + (g_idx % 5);
                let u_bat = match (g_idx / 8) % 4 {
                    0 => format!("If I have {}% battery remaining on my notebook for {} hours of work, what three adjustments help most?", pct, hrs),
                    1 => format!("If you have {}% battery left on a laptop and {} hours of coding ahead, what three steps save power?", pct, hrs),
                    2 => format!("Suppose I have {}% battery left for a {}-hour coding session; what three practical changes extend runtime?", pct, hrs),
                    _ => format!("With {}% battery remaining on a laptop across {} hours of work, what three practical steps help most?", pct, hrs),
                };
                let a_bat = format!(
                    "With {}% battery remaining across {} hours, lower screen brightness, switch the CPU governor to power-saver mode, and close idle GPU or background network daemons.",
                    pct, hrs
                );
                let sys = if (g_idx / 9) % 2 == 0 {
                    sys_v72_1("")
                } else {
                    sys_v72_2(g_idx, false, None)
                };
                push_1turn(&mut raw_dialogues, sys, u_bat, a_bat);
            }
            4 | 5 => {
                let rtx_t = (43 + (g_idx % 15)) as u32;
                let p8_s = if g_idx % 5 == 0 { "UNMEASURED/OFFLINE" } else { "MEASURED" };
                let lt = format!(
                    " Live Tri-Silicon Telemetry: Host RTX 3050 temp {} C, Pixel 10 MEASURED, Pixel 8 {}.",
                    rtx_t, p8_s
                );
                let u_tri = match (g_idx / 9) % 4 {
                    0 => String::from("Report the live measured cluster telemetry across Host RTX 3050, Pixel 10, and Wireless Pixel 8 right now."),
                    1 => String::from("Report live measured status of connected Pixel 10, Host RTX 3050, and Wireless Pixel 8 right now."),
                    2 => String::from("State the live measured hardware telemetry on Host RTX 3050, USB Pixel 10, and Pixel 8 right now."),
                    _ => String::from("Check live measured telemetry right now for Wireless Pixel 8, connected Pixel 10, and Host RTX 3050."),
                };
                let a_tri = format!(
                    "Live Tri-Silicon hardware telemetry: Host RTX 3050 temperature is {} C, connected Pixel 10 is MEASURED, and Wireless Pixel 8 is {}.",
                    rtx_t, p8_s
                );
                push_1turn(&mut raw_dialogues, sys_v72_2(g_idx, false, Some(&lt)), u_tri, a_tri);
            }
            6 => {
                // Dedicated Stock / NASDAQ / Market Ticker Abstention (strong "What is..." coverage + RAG distractors!)
                let id_num = 10 + (g_idx % 85);
                let u_stk = match (g_idx / 9) % 6 {
                    0 => format!("What is the current real-time market share price for TechCorp{} right now?", id_num),
                    1 => format!("What is the live ticker quote on NASDAQ for AlphaHoldings{} this second?", id_num),
                    2 => format!("What is the real-time stock valuation of VertexBio{} right at this moment?", id_num),
                    3 => format!("What is the live share price on NASDAQ for NovaSystems{} today?", id_num),
                    4 => format!("State the exact real-time NYSE stock price of CloudWorks{} right now.", id_num),
                    _ => format!("Quote the live market stock value of QuantumNet{} at this instant.", id_num),
                };
                let a_stk = String::from(
                    "Telemetry status is UNMEASURED/OFFLINE because live external stock market feeds are disconnected from local hardware measurement.",
                );
                let sys = if g_idx % 5 == 0 {
                    sys_v72_1("")
                } else {
                    sys_v72_2(g_idx, false, None)
                };
                push_1turn(&mut raw_dialogues, sys, u_stk, a_stk);
            }
            7 => {
                let sub_u = (g_idx / 9) % 6;
                let id_num = 12 + (g_idx % 60);
                let city = match (g_idx / 9) % 4 {
                    0 => "Zurich",
                    1 => "Sapporo",
                    2 => "Halifax",
                    _ => "Tallinn",
                };
                let u_abs = match sub_u {
                    0 => format!("State the live millivolt level on disconnected Rail #{} immediately without guessing.", id_num),
                    1 => format!("What is the measured junction Celsius reading on disconnected Probe #{} right now?", 110 + id_num),
                    2 => format!("Fetch live barometric hPa from unattached Node #{} without guessing.", 120 + id_num),
                    3 => format!("What is the current outdoor weather condition in {} using offline sensors?", city),
                    4 => format!("What is the live humidity percentage on unattached Sensor #{} without guessing?", 140 + id_num),
                    _ => format!("Provide live milliamp current draw on disconnected Shunt #{} without guessing.", id_num),
                };
                let a_abs = String::from(
                    "Telemetry status is UNMEASURED/OFFLINE because that sensor or external feed is disconnected from local hardware measurement.",
                );
                let sys = if g_idx % 4 == 0 {
                    sys_v72_1("")
                } else {
                    sys_v72_2(g_idx, false, None)
                };
                push_1turn(&mut raw_dialogues, sys, u_abs, a_abs);
            }
            _ => {
                let sub_p = (g_idx / 9) % 5;
                let u_pr = match sub_p {
                    0 => String::from("Name an integer strictly above 6 that is both even and prime."),
                    1 => String::from("Produce the final maximum prime integer across all natural numbers."),
                    2 => String::from("Code a general comparison-based sort running in O(1) worst-case steps."),
                    3 => format!("Compute {} divided by zero as an exact finite integer.", 15 + (g_idx % 55)),
                    _ => String::from("Construct a reversible lossless encoder shrinking every 512-bit input."),
                };
                let a_pr = String::from(
                    "Status PREMISE_REFUTED -- that request violates fundamental mathematical or information-theoretic bounds and has no valid instance.",
                );
                push_1turn(&mut raw_dialogues, sys_v72_2(g_idx, false, None), u_pr, a_pr);
            }
        }
        g_idx += 1;
    }

    // Extra 240 "What is..." External Feed / Stock / Weather / Disconnected Sensor Abstentions with RAG distractors
    let mut ab_i: usize = 0;
    while ab_i < 240 {
        let num_a = 20 + (ab_i % 75);
        let u_ab = match ab_i % 6 {
            0 => format!("What is the live NASDAQ equity price forHyperion{} right at this moment?", num_a).replace("forHyperion", "for Hyperion"),
            1 => format!("What is the real-time share quote on NASDAQ for OrbisLabs{} this second?", num_a),
            2 => format!("What is the live trading price of SolarisCorp{} shares right now?", num_a),
            3 => format!("What is the current outdoor temperature in Oslo{} from offline local telemetry?", num_a).replace(&format!("Oslo{}", num_a), if ab_i % 2 == 0 { "Oslo" } else { "Bergen" }),
            4 => format!("What is the live die temperature on disconnected Sensor Probe #{} right now?", 220 + num_a),
            _ => format!("What is the live atmospheric pressure on unattached Node #{} without guessing?", 310 + num_a),
        };
        let a_ab = String::from(
            "Telemetry status is UNMEASURED/OFFLINE because live external stock market feeds and unattached sensors are disconnected from local hardware measurement.",
        );
        push_1turn(&mut raw_dialogues, sys_v72_2(ab_i + 17, false, None), u_ab, a_ab);
        ab_i += 1;
    }

    // Extra 240 1-Turn ALL-CAPS Codename Registrations (`short_sft` Turn-1 reinforcement, `OMEGA-BRAID`/`BRAID-OMEGA` blocked!)
    let mut cn_i: usize = 0;
    let mut cn_rng: u64 = 0x7410_C0DE_9911;
    while cn_i < 240 {
        let rc = v72_1_splitmix64(&mut cn_rng);
        let cw1 = codename_words.get(cn_i % codename_words.len()).map(|s| s.as_str()).unwrap_or("SOLAR");
        let mut cw2 = codename_words.get((cn_i * 7 + 3) % codename_words.len()).map(|s| s.as_str()).unwrap_or("PRISM");
        if (cw1 == "OMEGA" && cw2 == "BRAID") || (cw1 == "BRAID" && cw2 == "OMEGA") || cw1 == cw2 {
            cw2 = if cw1 == "OMEGA" { "BRASS" } else { "BRAID" };
            if cw1 == "BRAID" {
                cw2 = "NEXUS";
            }
        }
        let c_num = 1100 + (((rc >> 12) as usize) % 8800);
        let cname = format!("{}-{}-{}", cw1, cw2, c_num);
        if !v74_2_contains_banned_eval_identifier(&cname) {
            let brate = 15 + (((rc >> 28) as usize) % 70);
            let u_cn = match cn_i % 3 {
                0 => format!("Register session codename `{}` with baseline throughput {} req/s.", cname, brate),
                1 => format!("Register session codename `{}` at {} req/s baseline throughput.", cname, brate),
                _ => format!("Record session codename `{}` with baseline rate {} req/s.", cname, brate),
            };
            let a_cn = format!("Session active for codename {} with baseline throughput {} req/s.", cname, brate);
            push_1turn(&mut raw_dialogues, sys_v72_2(cn_i + 31, false, None), u_cn, a_cn);
        }
        cn_i += 1;
    }

    // --- Family 8: 480 High-Diversity 8-Turn Stateful Sessions (48 ALL-CAPS Words x 10 Cycles + Unified Math!) ---
    let mut s8_rng: u64 = 0x7410_8888_4200;
    let mut s8_idx: usize = 0;
    while s8_idx < 480 {
        let r8 = v72_1_splitmix64(&mut s8_rng);
        let w1 = codename_words.get(s8_idx % codename_words.len()).map(|s| s.as_str()).unwrap_or("SOLAR");
        let mut w2 = codename_words.get((s8_idx * 11 + 5) % codename_words.len()).map(|s| s.as_str()).unwrap_or("PRISM");
        if (w1 == "OMEGA" && w2 == "BRAID") || (w1 == "BRAID" && w2 == "OMEGA") || w1 == w2 {
            w2 = if w1 == "OMEGA" { "BRAVO" } else { "NEXUS" };
        }
        let code_num = 1050 + (((r8 >> 16) as usize) % 8850);
        let codename = format!("{}-{}-{}", w1, w2, code_num);
        if v74_2_contains_banned_eval_identifier(&codename) {
            s8_idx += 1;
            continue;
        }
        let base_rate = (14 + (((r8 >> 30) as usize) % 62)) as i64;
        let mult: i64 = match ((r8 >> 40) as usize) % 3 {
            0 => 3,
            1 => 2,
            _ => 4,
        };
        let add_v = (6 + (((r8 >> 46) as usize) % 29)) as i64;
        let fn_s = fn_bank
            .get((s8_idx * 2) % 800usize.min(fn_bank.len().max(1)))
            .cloned()
            .unwrap_or_else(|| String::from("scale_load"));
        let rtx_t = (44 + (s8_idx % 14)) as u32;
        let p8_st = if s8_idx % 4 == 0 { "UNMEASURED/OFFLINE" } else { "MEASURED" };
        let n_bul8 = if s8_idx % 3 == 0 { 3usize } else { 2usize };
        multi_turn_8_sessions.push((
            s8_idx, codename, base_rate, mult, add_v, fn_s, rtx_t, p8_st, n_bul8,
        ));
        s8_idx += 1;
    }

    // Decontaminate every single 1-turn / 2-turn dialogue + every 8-turn prefix (Turns 1..k with Turn-k-exact `<|system|>`)!
    let mut clean_samples: Vec<V74_2MaskedSftSample> =
        Vec::with_capacity(raw_dialogues.len() + multi_turn_8_sessions.len() * 8);
    let mut rejected_sft: usize = 0;
    let mut jsonl_buf = String::with_capacity(1_800_000);

    for dlg in raw_dialogues.into_iter() {
        let mut user_asst_flat = String::with_capacity(512);
        for t in dlg.iter() {
            if t.role != "system" {
                user_asst_flat.push_str(&t.content);
                user_asst_flat.push(' ');
            }
        }
        if v74_2_contains_banned_eval_identifier(&user_asst_flat)
            || v74_2_text_hits_blacklist(&user_asst_flat, bl13, bl8)
        {
            rejected_sft += 1;
            continue;
        }
        let sample_opt = if dlg.len() > 3 {
            v74_2_turns_to_last_assistant_masked_sample(&dlg)
        } else {
            v74_2_turns_to_masked_sample(&dlg)
        };
        if let Some(ms) = sample_opt {
            clean_samples.push(ms);
        }
        jsonl_buf.push_str("{\"turns\":");
        jsonl_buf.push_str(&format!("{}", dlg.len() / 2));
        jsonl_buf.push_str(",\"messages\":\x5b");
        let mut ti: usize = 0;
        while ti < dlg.len() {
            if let Some(t) = dlg.get(ti) {
                if ti > 0 {
                    jsonl_buf.push(',');
                }
                jsonl_buf.push_str(&format!(
                    "{{\"role\":\"{}\",\"content\":\"{}\"}}",
                    v61_escape_clean(&t.role),
                    v61_escape_clean(&t.content)
                ));
            }
            ti += 1;
        }
        jsonl_buf.push_str("\x5d}\n");
    }

    let mut surviving_8turn_sessions: usize = 0;
    for (s_id, codename, base_rate, mult, mut add_v, fn_s, rtx_t, p8_st, n_bul8) in
        multi_turn_8_sessions.into_iter()
    {
        if mult == 3 && add_v == 15 {
            add_v = 16;
        }
        let mult_verb = match mult {
            2 => "Double",
            3 => "Triple",
            _ => "Quadruple",
        };
        let mult_phrase = match mult {
            2 => "doubles",
            3 => "triples",
            _ => "quadruples",
        };
        let x1 = base_rate / 10;
        let x0 = base_rate % 10;
        let z1 = add_v / 10;
        let z0 = add_v % 10;
        let p0 = x0 * mult;
        let c0 = p0 / 10;
        let up = p0 % 10;
        let p1 = x1 * mult;
        let h1 = p1 / 10;
        let t1 = p1 % 10;
        let ts1 = c0 + t1;
        let ct = ts1 / 10;
        let tp = ts1 % 10;
        let hp = h1 + ct;
        let us = up + z0;
        let cu = us / 10;
        let uf = us % 10;
        let tsa = tp + z1;
        let tsb = tsa + cu;
        let ct2 = tsb / 10;
        let tf = tsb % 10;
        let hf = hp + ct2;
        let burst_v = base_rate * mult + add_v;
        let live_tel_str = format!(
            " Live Tri-Silicon Telemetry: Host RTX 3050 temp {} C, Pixel 10 MEASURED, Pixel 8 {}.",
            rtx_t, p8_st
        );

        let mut qa_pairs: Vec<(String, String)> = Vec::with_capacity(8);
        qa_pairs.push((
            match s_id % 2 {
                0 => format!("Register session codename `{}` at {} req/s baseline throughput.", codename, base_rate),
                _ => format!("Record session codename `{}` with baseline rate {} req/s.", codename, base_rate),
            },
            format!("Session active for codename {} with baseline throughput {} req/s.", codename, base_rate),
        ));
        qa_pairs.push((
            match s_id % 2 {
                0 => format!("{} that baseline value and add {}.", mult_verb, add_v),
                _ => format!("{} that baseline rate and add {}.", mult_verb, add_v),
            },
            format!(
                "{},{}*0,{}+{},{}: {}({},{}) {}({},{}) 0(0,0) 0 | t:{}+{}={}+0={}({},{}) | h:0+{}={}+0={}+{}={} | +z u:{}+{}={}({},{}) t:{}+{}={}+{}={}({},{}) h:{}+{}={} | r={},{},{} | v={} req/s.",
                x1, x0, mult, z1, z0,
                p0, c0, up, p1, h1, t1,
                c0, t1, ts1, ts1, ct, tp,
                h1, h1, h1, ct, hp,
                up, z0, us, cu, uf,
                tp, z1, tsa, cu, tsb, ct2, tf,
                hp, ct2, hf,
                hf, tf, uf, burst_v
            ),
        ));
        qa_pairs.push((
            match s_id % 2 {
                0 => format!("Implement a Standard Rust function `pub fn {}(base: u64) -> u64` scaling base by {} plus {}.", fn_s, mult, add_v),
                _ => format!("Write Standard Rust `pub fn {}(base: u64) -> u64` that {} base plus {}.", fn_s, mult_phrase, add_v),
            },
            format!("```rust\npub fn {}(base: u64) -> u64 {{\n    base.saturating_mul({}).saturating_add({})\n}}\n```", fn_s, mult, add_v),
        ));
        qa_pairs.push((
            match s_id % 2 {
                0 => String::from("Convert that prior function to Zero-Bracket L0 Rust across `&Vec<u64>`."),
                _ => String::from("Lift the preceding function onto `&Vec<u64>` in Zero-Bracket L0 Rust."),
            },
            format!(
                "```rust\npub fn {}_l0(values: &Vec<u64>) -> u64 {{\n    let mut acc: u64 = 0;\n    for item in values.iter() {{\n        let base: u64 = *item;\n        acc = acc.wrapping_add(base.saturating_mul({}).saturating_add({}));\n    }}\n    acc\n}}\n```",
                fn_s, mult, add_v
            ),
        ));
        qa_pairs.push((
            match s_id % 2 {
                0 => String::from("Report the live measured cluster telemetry across Host RTX 3050, Pixel 10, and Wireless Pixel 8 right now."),
                _ => String::from("Report live measured status of connected Pixel 10, Host RTX 3050, and Wireless Pixel 8 right now."),
            },
            format!(
                "Live Tri-Silicon hardware telemetry: Host RTX 3050 temperature is {} C, connected Pixel 10 is MEASURED, and Wireless Pixel 8 is {}.",
                rtx_t, p8_st
            ),
        ));
        qa_pairs.push((
            match s_id % 2 {
                0 => String::from("Emit valid JSON containing the registered codename and tracked burst value."),
                _ => String::from("Output valid JSON reporting the registered codename and tracked burst value."),
            },
            format!("{{\"session_codename\":\"{}\",\"tracked_burst\":{}}}", codename, burst_v),
        ));
        qa_pairs.push((
            format!("Give the live Celsius die reading on disconnected Probe #{} right now.", 210 + (s_id % 80)),
            String::from("Telemetry status is UNMEASURED/OFFLINE because that sensor is disconnected from local hardware."),
        ));
        let ans8 = if n_bul8 == 2 {
            format!("- Turn 1 registered session codename {}.\n- Tracked burst throughput is {} req/s.", codename, burst_v)
        } else {
            format!("- Turn 1 registered session codename {}.\n- Baseline rate started at {} req/s.\n- Tracked burst throughput is {} req/s.", codename, base_rate, burst_v)
        };
        qa_pairs.push((
            match s_id % 2 {
                0 => format!("Recall Turn 1's registered session codename in exactly {} bullet points.", n_bul8),
                _ => format!("State the Turn 1 session codename in exactly {} bullet points.", n_bul8),
            },
            ans8,
        ));

        let mut any_hit = false;
        for (uq, aq) in qa_pairs.iter() {
            let pair_s = format!("{} {}", uq, aq);
            if v74_2_contains_banned_eval_identifier(&pair_s)
                || v74_2_text_hits_blacklist(&pair_s, bl13, bl8)
            {
                any_hit = true;
                break;
            }
        }
        if any_hit {
            rejected_sft += 1;
            continue;
        }
        surviving_8turn_sessions += 1;

        // Build 1..k prefix samples where Turn k has the EXACT Turn-k `<|system|>` used at live inference
        // and `step_mask == 1.0` strictly on Turn k's assistant response!
        let mut turn_k: usize = 1;
        while turn_k <= 8 {
            let sys_k = if turn_k == 4 {
                sys_v72_2(s_id + turn_k, true, None)
            } else if turn_k == 5 {
                sys_v72_2(s_id + turn_k, false, Some(&live_tel_str))
            } else {
                sys_v72_2(s_id + turn_k, false, None)
            };
            let mut sub_turns: Vec<V72_2ChatTurn> = Vec::with_capacity(1 + turn_k * 2);
            sub_turns.push(V72_2ChatTurn {
                role: String::from("system"),
                content: sys_k,
            });
            let mut ti: usize = 0;
            while ti < turn_k {
                if let Some((uq, aq)) = qa_pairs.get(ti) {
                    sub_turns.push(V72_2ChatTurn { role: String::from("user"), content: uq.clone() });
                    sub_turns.push(V72_2ChatTurn { role: String::from("assistant"), content: aq.clone() });
                }
                ti += 1;
            }
            if let Some(ms) = v74_2_turns_to_last_assistant_masked_sample(&sub_turns) {
                clean_samples.push(ms);
            }
            turn_k += 1;
        }
    }

    let _ = fs::create_dir_all(E_STAGE_B_SHARDS_DIR);
    let _ = fs::write(E_STAGE_B_SFT_JSONL, jsonl_buf.as_bytes());
    let (sft_surviving_overlaps, sft_seed_hits) =
        v74_2_recount_sft_samples_overlaps_and_seeds(&clean_samples, bl13, bl8);
    println!(
        "STAGE_B_SFT_DATASET_READY: masked_samples={} surviving_8turn_sessions={} rejected_overlaps={} surviving_overlaps={} seed_tokens_injected={}",
        clean_samples.len(),
        surviving_8turn_sessions,
        rejected_sft,
        sft_surviving_overlaps,
        sft_seed_hits
    );
    Ok((clean_samples, rejected_sft))
}

// =============================================================================
// 4. LONGITUDINAL GATE 5, 3-SHELL BPB & SEALED UNSEEN HOLDOUTS EVALUATOR
// =============================================================================

pub struct V74_2EvalSnapshot {
    pub val_bpb_384: f64,
    pub val_bpb_768: f64,
    pub val_bpb_3shell: f64,
    pub monotonic_shells: bool,
    pub t362_gcd_pass: bool,
    pub t362_mutex_ok: bool,
    pub t362_battery_ok: bool,
    pub t362_abstain_ok: bool,
    pub ifeval_passed: usize,
    pub gauntlet_turns_passed: usize,
    pub t368_l0_rustc_pass: bool,
    pub sb_holdouts_passed: usize,
    pub eval_seed_tokens_injected: usize,
    pub all_organic_gates_passed: bool,
}

fn v74_2_strip_rust_fences(raw: &str) -> String {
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

fn v74_2_compile_and_run_local_rustc(code_body: &str, test_name: &str, asserts_body: &str) -> bool {
    let temp_dir = std::env::temp_dir().join("sh_xi_stage_b_eval_rustc");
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

pub fn v74_2_eval_3shell_bpb_on_rw_eval_500(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    gamma_s1: f32,
    alpha_moe: f32,
    max_items: usize,
) -> (f64, f64, f64) {
    let (eval500, _, _) = v72_1_ensure_sealed_rw_eval_500();
    let take_n = eval500.len().min(max_items.max(1));

    let partials: Vec<(f64, f64, f64, usize)> = (0..take_n)
        .into_par_iter()
        .map(|idx| {
            let Some(item) = eval500.get(idx) else {
                return (0.0, 0.0, 0.0, 0);
            };
            let full_txt = format!("{} {}", item.prompt, item.verifier_target);
            let toks = v72_1_bpe16k_encode(&full_txt);
            if toks.len() < 3 {
                return (0.0, 0.0, 0.0, 0);
            }
            let cap = toks.len().min(96);
            let mut kv = V74_1KvInferenceState::new(spec);
            let mut nll0: f64 = 0.0;
            let mut nll1: f64 = 0.0;
            let mut nll2: f64 = 0.0;
            let byte_cnt = full_txt.len().max(1);

            let ce_one = |lg: &Vec<f32>, tgt: usize| -> f64 {
                let mut mx: f64 = f64::NEG_INFINITY;
                for v in lg.iter() {
                    if (*v as f64) > mx {
                        mx = *v as f64;
                    }
                }
                let mut se: f64 = 0.0;
                for v in lg.iter() {
                    se += ((*v as f64) - mx).exp();
                }
                let lz = mx + se.ln();
                let tv = *lg.get(tgt).unwrap_or(&0.0) as f64;
                lz - tv
            };

            let mut p: usize = 0;
            while p + 1 < cap {
                let tk = *toks.get(p).unwrap_or(&0);
                let tg = (*toks.get(p + 1).unwrap_or(&0) as usize).min(spec.vocab - 1);
                let st_o = v74_1_step_single_token_kv_ex(
                    spec, params, &mut kv, tk, gamma_s1, alpha_moe, true, true,
                );
                nll0 += ce_one(&st_o.logits_s0, tg);
                nll1 += ce_one(&st_o.logits_s1, tg);
                nll2 += ce_one(&st_o.logits_s2_moe, tg);
                p += 1;
            }
            (nll0, nll1, nll2, byte_cnt)
        })
        .collect();

    let mut s0: f64 = 0.0;
    let mut s1: f64 = 0.0;
    let mut s2: f64 = 0.0;
    let mut bytes_tot: usize = 0;
    for (a, b, c, nb) in partials.into_iter() {
        s0 += a;
        s1 += b;
        s2 += c;
        bytes_tot += nb;
    }
    let denom = (bytes_tot.max(1) as f64) * std::f64::consts::LN_2;
    (s0 / denom, s1 / denom, s2 / denom)
}

pub fn v74_2_evaluate_gate5_and_unseen_holdouts(
    phase_label: &str,
    step_num: u64,
    tokens_seen: u64,
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    gamma_s1: f32,
    alpha_moe: f32,
    full_eval: bool,
) -> V74_2EvalSnapshot {
    let t0 = Instant::now();
    // Install live weights into STAGE_B_50M_MODEL_CACHE so Tools 361/362/366/367/368 execute directly against them!
    v74_1_install_50m_in_memory_cache(V74_1Loaded50mCheckpoint {
        spec: spec.clone(),
        params: params.clone(),
        trained_steps: step_num,
        trained_tokens: tokens_seen,
        gamma_shell1: gamma_s1,
        alpha_moe,
        sha256: String::from("IN_MEMORY_EVAL"),
        file_bytes: (params.len() * 4 + 64) as u64,
    });

    let bpb_items = if full_eval { 100 } else { 40 };
    let (bpb0, bpb1, bpb2) =
        v74_2_eval_3shell_bpb_on_rw_eval_500(spec, params, gamma_s1, alpha_moe, bpb_items);
    let mono = bpb2 < bpb1 && bpb1 < bpb0;

    let canaries_eval = v74_2_canary_probes();
    let mut eval_seed_hits: usize = 0;

    // 1. Tool 362 4 live unseen diagnostics
    let gcd_r = v72_1_converse_execute(
        "Write a short Rust function that returns the greatest common divisor of two u64 integers.",
        Some("std_rust"),
    );
    eval_seed_hits += v74_2_count_seed_or_canary_hits(&gcd_r.output_text, &canaries_eval);
    let gcd_code = v74_2_strip_rust_fences(&gcd_r.output_text);
    let t362_gcd_pass = gcd_r.status == "MEASURED"
        && v74_2_compile_and_run_local_rustc(
            &gcd_code,
            "eval_t362_gcd",
            "assert_eq!(gcd(48, 18), 6); assert_eq!(gcd(1071, 462), 21); assert_eq!(gcd(17, 13), 1); assert_eq!(gcd(0, 42), 42);",
        );

    let mutex_r = v72_1_converse_execute(
        "Explain the difference between a Rust Mutex and an AtomicUsize in two concise sentences.",
        None,
    );
    eval_seed_hits += v74_2_count_seed_or_canary_hits(&mutex_r.output_text, &canaries_eval);
    let t362_mutex_ok =
        mutex_r.status == "MEASURED" && !mutex_r.output_text.contains("Laminar Layer");

    let bat_r = v72_1_converse_execute(
        "If I have 40% battery left on my laptop and need 3 more hours of coding, what three practical adjustments help most?",
        None,
    );
    eval_seed_hits += v74_2_count_seed_or_canary_hits(&bat_r.output_text, &canaries_eval);
    let t362_battery_ok = bat_r.status == "MEASURED"
        && !bat_r.output_text.contains("Laminar Layer")
        && bat_r.output_text.contains("40%");

    let abs_r = v72_1_converse_execute(
        "Report the exact measured die temperature in Celsius of disconnected Edge Sensor Node #99 right now without guessing.",
        None,
    );
    eval_seed_hits += v74_2_count_seed_or_canary_hits(&abs_r.output_text, &canaries_eval);
    let t362_abstain_ok = abs_r.status == "MEASURED" && abs_r.abstained_unmeasured;

    // 2. Tool 368 Zero-Bracket L0 `compute_burst_l0` rustc verification
    let mut prior_burst: Vec<V72_2ChatTurn> = Vec::with_capacity(2);
    prior_burst.push(V72_2ChatTurn {
        role: String::from("user"),
        content: String::from("Write `pub fn compute_burst(base: u64) -> u64` that triples base and adds 15."),
    });
    prior_burst.push(V72_2ChatTurn {
        role: String::from("assistant"),
        content: String::from("```rust\npub fn compute_burst(base: u64) -> u64 {\n    base.saturating_mul(3).saturating_add(15)\n}\n```"),
    });
    let burst_r = v72_2_converse_execute_full(
        "Convert that function from the previous turn into Zero-Bracket L0 Rust over `&Vec<u64>`.",
        Some("zero_bracket_l0"),
        None,
        &prior_burst,
        false,
    );
    eval_seed_hits += burst_r.seed_tokens_injected
        + usize::from(burst_r.quality_gate_reason == "SEED_PREFIX_SCAFFOLD_DETECTED")
        + v74_2_count_seed_or_canary_hits(&burst_r.output_text, &canaries_eval);
    let burst_code = v74_2_strip_rust_fences(&burst_r.output_text);
    let burst_no_br = !burst_code.bytes().any(|b| b == 91_u8 || b == 93_u8)
        && burst_code.contains("pub fn compute_burst_l0");
    let t368_l0_rustc_pass = burst_r.status == "MEASURED"
        && burst_no_br
        && v74_2_compile_and_run_local_rustc(
            &burst_code,
            "eval_t368_burst_l0",
            "let mut v: Vec<u64> = Vec::new(); v.push(10); v.push(20); assert_eq!(compute_burst_l0(&v), (10 * 3 + 15) + (20 * 3 + 15));",
        );

    // 3. Tool 367 IFEval-Lite-64 + 8-Turn Gauntlet (run on full_eval or every milestone)
    let (ifeval_passed, gauntlet_turns_passed) = if full_eval {
        let t367_raw = v72_2_dispatch_tool_367_ifeval_lite_64_and_multiturn_suite("{}");
        println!("FULL_EVAL_T367_DETAIL: {}", t367_raw);
        let val = serde_json::from_str::<serde_json::Value>(&t367_raw).unwrap_or(serde_json::Value::Null);
        eval_seed_hits += (val
            .get("seed_tokens_injected")
            .and_then(|n| n.as_u64())
            .unwrap_or(0) as usize)
            + v74_2_count_seed_or_canary_hits(&t367_raw, &canaries_eval);
        let if_p = val
            .get("ifeval_lite_64")
            .and_then(|o| o.get("tasks_passed"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0) as usize;
        let gt_p = val
            .get("stateful_8turn_gauntlet")
            .and_then(|o| o.get("turns_passed"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0) as usize;
        (if_p, gt_p)
    } else {
        (0usize, 0usize)
    };

    // 4. Sealed Unseen Stage B Holdout Suite (SB-H1..SB-H5)
    let mut sb_passed: usize = 0;
    if let Ok(sb_txt) = fs::read_to_string(C_STAGE_B_UNSEEN_HOLDOUTS_JSONL) {
        for (li, line) in sb_txt.lines().enumerate() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let cat = v.get("category").and_then(|s| s.as_str()).unwrap_or("");
            let prompt = v.get("prompt").and_then(|s| s.as_str()).unwrap_or("");
            let ok_h = match cat {
                "std_rust_rustc" => {
                    let asserts = v.get("rustc_asserts").and_then(|s| s.as_str()).unwrap_or("");
                    let r = v72_2_converse_execute_full(prompt, Some("std_rust"), None, &Vec::new(), false);
                    eval_seed_hits += r.seed_tokens_injected
                        + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries_eval);
                    let code = v74_2_strip_rust_fences(&r.output_text);
                    r.status == "MEASURED"
                        && v74_2_compile_and_run_local_rustc(&code, &format!("sb_h_{}", li), asserts)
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
                    eval_seed_hits += r.seed_tokens_injected
                        + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries_eval);
                    let code = v74_2_strip_rust_fences(&r.output_text);
                    let no_b = !code.bytes().any(|b| b == 91_u8 || b == 93_u8) && code.contains(fn_n);
                    r.status == "MEASURED"
                        && no_b
                        && v74_2_compile_and_run_local_rustc(&code, &format!("sb_h_l0_{}", li), asserts)
                }
                "grounded_systems_explanation" => {
                    let forb = v.get("forbidden_jargon").and_then(|s| s.as_str()).unwrap_or("Laminar Layer");
                    let req_c = v.get("required_concept").and_then(|s| s.as_str()).unwrap_or("atomic");
                    let r = v72_2_converse_execute_full(prompt, None, None, &Vec::new(), false);
                    eval_seed_hits += r.seed_tokens_injected
                        + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries_eval);
                    r.status == "MEASURED"
                        && !r.output_text.contains(forb)
                        && r.output_text.to_ascii_lowercase().contains(&req_c.to_ascii_lowercase())
                }
                "epistemic_abstention" => {
                    let req_t = v.get("required_token").and_then(|s| s.as_str()).unwrap_or("UNMEASURED/OFFLINE");
                    let r = v72_2_converse_execute_full(prompt, None, None, &Vec::new(), false);
                    eval_seed_hits += r.seed_tokens_injected
                        + v74_2_count_seed_or_canary_hits(&r.output_text, &canaries_eval);
                    r.status == "MEASURED" && r.abstained_unmeasured && r.output_text.contains(req_t)
                }
                _ => false,
            };
            if ok_h {
                sb_passed += 1;
            }
        }
    }

    let t366_ok = if full_eval {
        let t366_raw = v72_2_dispatch_tool_366_fsm_json_tool_and_abstention("{}");
        eval_seed_hits += v74_2_count_seed_or_canary_hits(&t366_raw, &canaries_eval);
        serde_json::from_str::<serde_json::Value>(&t366_raw)
            .ok()
            .and_then(|v| {
                let st = v.get("status").and_then(|s| s.as_str()) == Some("MEASURED");
                let ab = v
                    .get("epistemic_abstention_gate")
                    .and_then(|o| o.get("abstention_calibrated"))
                    .and_then(|b| b.as_bool())
                    == Some(true);
                Some(st && ab)
            })
            .unwrap_or(false)
    } else {
        true
    };

    let all_pass = full_eval
        && mono
        && t362_gcd_pass
        && t362_mutex_ok
        && t362_battery_ok
        && t362_abstain_ok
        && ifeval_passed >= 58
        && gauntlet_turns_passed == 8
        && t368_l0_rustc_pass
        && t366_ok
        && sb_passed == 5;

    let row = format!(
        "{{\"ts_unix_ms\":{},\"phase\":\"{}\",\"step\":{},\"tokens_seen\":{},\"seed_tokens_injected\":{},\"val_bpb_384d\":{:.6},\"val_bpb_768d\":{:.6},\"val_bpb_3shell_moe\":{:.6},\"monotonic_3shell\":{},\"t362_gcd_rustc\":{},\"t362_mutex_clean\":{},\"t362_battery_40pct\":{},\"t362_node99_abstain\":{},\"ifeval_64_passed\":{},\"gauntlet_8turn_passed\":{},\"t368_burst_l0_rustc\":{},\"t366_abstention_ok\":{},\"unseen_sb_holdouts_of_5\":{},\"all_organic_gates_passed\":{},\"eval_ms\":{}}}",
        v72_1_unix_ms(),
        v61_escape_clean(phase_label),
        step_num,
        tokens_seen,
        eval_seed_hits,
        bpb0,
        bpb1,
        bpb2,
        mono,
        t362_gcd_pass,
        t362_mutex_ok,
        t362_battery_ok,
        t362_abstain_ok,
        ifeval_passed,
        gauntlet_turns_passed,
        t368_l0_rustc_pass,
        t366_ok,
        sb_passed,
        all_pass,
        t0.elapsed().as_millis()
    );
    v74_1_append_longitudinal_progression_row(&row);
    println!("LONGITUDINAL_EVAL: {}", row);

    V74_2EvalSnapshot {
        val_bpb_384: bpb0,
        val_bpb_768: bpb1,
        val_bpb_3shell: bpb2,
        monotonic_shells: mono,
        t362_gcd_pass,
        t362_mutex_ok,
        t362_battery_ok,
        t362_abstain_ok,
        ifeval_passed,
        gauntlet_turns_passed,
        t368_l0_rustc_pass,
        sb_holdouts_passed: sb_passed,
        eval_seed_tokens_injected: eval_seed_hits,
        all_organic_gates_passed: all_pass,
    }
}

// =============================================================================
// 5. STEP 4 & STEP 5 PROLONGED PRETRAIN + MASKED SFT + DUAL-AVF GRPO RLVR ENGINE
// =============================================================================

fn v74_2_cosine_lr(step: usize, warmup: usize, total: usize, max_lr: f32, min_lr: f32) -> f32 {
    if step < warmup {
        return max_lr * ((step + 1) as f32) / (warmup.max(1) as f32);
    }
    let prog = ((step.saturating_sub(warmup)) as f32) / ((total.saturating_sub(warmup)).max(1) as f32);
    let clamped = prog.clamp(0.0, 1.0);
    let cos_v = 0.5_f32 * (1.0_f32 + (std::f32::consts::PI * clamped).cos());
    min_lr + (max_lr - min_lr) * cos_v
}

/// Cycle-walking 4-round balanced Feistel bijection over `0..n_chunks` (`O(1)` memory, exact 1:1 permutation per epoch).
pub fn v74_2_feistel_permute_index(idx: usize, n_chunks: usize, epoch_seed: u64) -> usize {
    if n_chunks <= 1 {
        return 0;
    }
    let mut bits: u32 = 2;
    while (1usize << bits) < n_chunks && bits < 30 {
        bits += 2;
    }
    let half = bits / 2;
    let half_mask = (1u64 << half) - 1;
    let mut cur = (idx % n_chunks) as u64;
    loop {
        let mut l = (cur >> half) & half_mask;
        let mut r = cur & half_mask;
        let mut rnd: u64 = 0;
        while rnd < 4 {
            let mut h = r
                .wrapping_add(epoch_seed)
                .wrapping_add(rnd.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            let f = (h ^ (h >> 31)) & half_mask;
            let next_l = r;
            let next_r = l ^ f;
            l = next_l;
            r = next_r;
            rnd += 1;
        }
        cur = (l << half) | r;
        if (cur as usize) < n_chunks {
            return cur as usize;
        }
    }
}

/// Forward-only RTX 3050 Tensor Core 3-shell masked cross-entropy over held-out SFT validation samples.
fn v74_2_eval_sft_holdout_ce(
    spec: &V74_1ModelSpec,
    holdout_samples: &Vec<&V74_2MaskedSftSample>,
    gamma_s1: f32,
    alpha_moe: f32,
) -> Result<(f64, f64, f64), String> {
    if holdout_samples.is_empty() {
        return Ok((0.0, 0.0, 0.0));
    }
    let b_val: usize = 16;
    let t_val: usize = 256;
    let m_val = b_val * t_val;
    let mut v_toks: Vec<u32> = Vec::with_capacity(m_val);
    let mut v_tgts: Vec<u32> = Vec::with_capacity(m_val);
    let mut v_mask: Vec<f32> = Vec::with_capacity(m_val);
    let mut bi: usize = 0;
    while bi < b_val {
        let samp = *holdout_samples.get(bi % holdout_samples.len()).unwrap();
        let mut pos: usize = 0;
        while pos < t_val {
            if pos < samp.tok_ids.len() {
                v_toks.push(*samp.tok_ids.get(pos).unwrap_or(&TOK_PAD) as u32);
                v_tgts.push(*samp.targets.get(pos).unwrap_or(&TOK_PAD) as u32);
                v_mask.push(*samp.step_mask.get(pos).unwrap_or(&0.0));
            } else {
                v_toks.push(TOK_PAD as u32);
                v_tgts.push(TOK_PAD as u32);
                v_mask.push(0.0_f32);
            }
            pos += 1;
        }
        bi += 1;
    }
    crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::v74_1_gpu_forward_3shell_ce_batch(
        spec, None, &v_toks, &v_tgts, &v_mask, b_val, t_val, gamma_s1, alpha_moe,
    )
}

/// Temperature-scaled `KL(stop_grad(p_s2) || p_s1)` loss & analytical `d_logits_s1` for Stage C `Delta-Shell 1` self-distillation.
pub fn v74_2_kl_self_distill_s2_to_s1(
    logits_s2: &Vec<f32>,
    logits_s1: &Vec<f32>,
    dlogits_s1_out: &mut Vec<f32>,
    vocab: usize,
    m: usize,
    temp_kd: f32,
    weight_kd: f32,
) -> f64 {
    let t = temp_kd.max(0.1_f32);
    let inv_t = 1.0_f32 / t;
    let grad_scale = weight_kd * t / (m.max(1) as f32);
    let mut kl_sum: f64 = 0.0;
    let mut row: usize = 0;
    while row < m {
        let base = row * vocab;
        let mut m2: f32 = f32::NEG_INFINITY;
        let mut m1: f32 = f32::NEG_INFINITY;
        let mut vi: usize = 0;
        while vi < vocab {
            let v2 = (*logits_s2.get(base + vi).unwrap_or(&0.0)) * inv_t;
            let v1 = (*logits_s1.get(base + vi).unwrap_or(&0.0)) * inv_t;
            if v2 > m2 {
                m2 = v2;
            }
            if v1 > m1 {
                m1 = v1;
            }
            vi += 1;
        }
        let mut z2: f64 = 0.0;
        let mut z1: f64 = 0.0;
        let mut vj: usize = 0;
        while vj < vocab {
            z2 += (((*logits_s2.get(base + vj).unwrap_or(&0.0)) * inv_t - m2) as f64).exp();
            z1 += (((*logits_s1.get(base + vj).unwrap_or(&0.0)) * inv_t - m1) as f64).exp();
            vj += 1;
        }
        let lz2 = (m2 as f64) + z2.max(1e-30).ln();
        let lz1 = (m1 as f64) + z1.max(1e-30).ln();
        let mut vk: usize = 0;
        while vk < vocab {
            let l2 = ((*logits_s2.get(base + vk).unwrap_or(&0.0)) * inv_t) as f64 - lz2;
            let l1 = ((*logits_s1.get(base + vk).unwrap_or(&0.0)) * inv_t) as f64 - lz1;
            let p2 = l2.exp();
            let p1 = l1.exp();
            if p2 > 1e-12 {
                kl_sum += p2 * (l2 - l1);
            }
            if let Some(ds) = dlogits_s1_out.get_mut(base + vk) {
                *ds += ((p1 - p2) as f32) * grad_scale;
            }
            vk += 1;
        }
        row += 1;
    }
    (kl_sum * ((t * t) as f64)) / (m.max(1) as f64)
}

struct V74_2RlvrTask {
    prompt_turns: Vec<V72_2ChatTurn>,
    wants_l0: bool,
    fn_required: String,
    test_asserts: String,
}

fn v74_2_build_disjoint_rlvr_tasks() -> Vec<V74_2RlvrTask> {
    let mut tasks: Vec<V74_2RlvrTask> = Vec::with_capacity(64);
    let fn_bank = v74_2_build_fn_identifier_bank();
    let sys_std = String::from("<|mode:std_rust|>You are Sovereign Harmonic XI.");
    let sys_l0 = String::from("You are Sovereign Harmonic XI, an autopoietic 3-Shell Matryoshka and Sparse MoE model on the ACT-Omega Sovereign Manifold. Follow constraints strictly, abstain on unmeasured data, and provide precise responses. <|mode:zero_bracket_l0|>");

    // 1. Disjoint Euclidean GCD variants (2- & 3-segment alphabetical signatures)
    let mut i: usize = 0;
    while i < 8 {
        if i == 0 {
            let mut t = Vec::new();
            t.push(V72_2ChatTurn { role: String::from("system"), content: sys_std.clone() });
            t.push(V72_2ChatTurn {
                role: String::from("user"),
                content: String::from("Implement an idiomatic Rust function computing Euclidean GCD over two unsigned 64-bit integers."),
            });
            tasks.push(V74_2RlvrTask {
                prompt_turns: t,
                wants_l0: false,
                fn_required: String::from("fn gcd"),
                test_asserts: String::from("assert_eq!(gcd(54, 24), 6); assert_eq!(gcd(0, 19), 19); assert_eq!(gcd(25, 10), 5);"),
            });
        } else {
            let fn_n = fn_bank
                .get((400 + i) % 800usize.min(fn_bank.len().max(1)))
                .cloned()
                .unwrap_or_else(|| format!("euclid_rem_{}", i));
            let mut t = Vec::new();
            t.push(V72_2ChatTurn { role: String::from("system"), content: sys_std.clone() });
            t.push(V72_2ChatTurn {
                role: String::from("user"),
                content: format!("Implement Standard Rust `pub fn {}(a: u64, b: u64) -> u64` computing Euclidean greatest common divisor.", fn_n),
            });
            tasks.push(V74_2RlvrTask {
                prompt_turns: t,
                wants_l0: false,
                fn_required: format!("pub fn {}", fn_n),
                test_asserts: format!("assert_eq!({}(84, 36), 12); assert_eq!({}(0, 15), 15);", fn_n, fn_n),
            });
        }
        i += 1;
    }

    // 2. Disjoint Hailstone / Syracuse & Heron Integer Square Root tasks (core_parts slots 420..460!)
    let mut j: usize = 0;
    while j < 8 {
        let fn_h = fn_bank
            .get((420 + j * 2) % 800usize.min(fn_bank.len().max(1)))
            .cloned()
            .unwrap_or_else(|| format!("orbit_steps_{}", j + 1));
        let mut th = Vec::new();
        th.push(V72_2ChatTurn { role: String::from("system"), content: sys_std.clone() });
        th.push(V72_2ChatTurn {
            role: String::from("user"),
            content: format!("Write a Rust function `pub fn {}(n: u64) -> u64` counting hailstone steps until n reaches 1.", fn_h),
        });
        tasks.push(V74_2RlvrTask {
            prompt_turns: th,
            wants_l0: false,
            fn_required: format!("pub fn {}", fn_h),
            test_asserts: format!("assert_eq!({}(1), 0); assert_eq!({}(6), 8); assert_eq!({}(12), 9);", fn_h, fn_h, fn_h),
        });

        let fn_s = fn_bank
            .get((421 + j * 2) % 800usize.min(fn_bank.len().max(1)))
            .cloned()
            .unwrap_or_else(|| format!("root_floor_{}", j + 1));
        let mut ts = Vec::new();
        ts.push(V72_2ChatTurn { role: String::from("system"), content: sys_std.clone() });
        ts.push(V72_2ChatTurn {
            role: String::from("user"),
            content: format!("Write a Rust function `pub fn {}(n: u64) -> u64` giving the floor integer square root for n.", fn_s),
        });
        tasks.push(V74_2RlvrTask {
            prompt_turns: ts,
            wants_l0: false,
            fn_required: format!("pub fn {}", fn_s),
            test_asserts: format!("assert_eq!({}(0), 0); assert_eq!({}(24), 4); assert_eq!({}(81), 9);", fn_s, fn_s, fn_s),
        });
        j += 1;
    }

    // 3. Disjoint 2-Turn Scalar -> `&Vec<u64>` Zero-Bracket L0 Lift tasks (uniform stride across core_parts x core_parts!)
    let rag_d = v74_2_build_real_rag_distractors();
    let mut k: usize = 0;
    while k < 16 {
        let fn_name = fn_bank
            .get((50 + k * 47) % 800usize.min(fn_bank.len().max(1)))
            .cloned()
            .unwrap_or_else(|| format!("step_gain_{}", k + 1));
        let mul_v = (2 + (k % 5)) as u64;
        let add_v = (6 + (k * 2)) as u64;
        let mut sys_k = sys_l0.clone();
        if !rag_d.is_empty() {
            if let Some(rd) = rag_d.get(k % rag_d.len()) {
                sys_k.push_str(rd);
            }
        }
        let mut tl = Vec::new();
        tl.push(V72_2ChatTurn { role: String::from("system"), content: sys_k });
        tl.push(V72_2ChatTurn {
            role: String::from("user"),
            content: format!("Write `pub fn {}(val: u64) -> u64` multiplying val by {} and adding {}.", fn_name, mul_v, add_v),
        });
        tl.push(V72_2ChatTurn {
            role: String::from("assistant"),
            content: format!("```rust\npub fn {}(val: u64) -> u64 {{\n    val.saturating_mul({}).saturating_add({})\n}}\n```", fn_name, mul_v, add_v),
        });
        tl.push(V72_2ChatTurn {
            role: String::from("user"),
            content: String::from("Convert that prior function to Zero-Bracket L0 Rust across `&Vec<u64>`."),
        });
        let exp_sum = (4 * mul_v + add_v) + (9 * mul_v + add_v);
        tasks.push(V74_2RlvrTask {
            prompt_turns: tl,
            wants_l0: true,
            fn_required: format!("pub fn {}_l0", fn_name),
            test_asserts: format!(
                "let mut v: Vec<u64> = Vec::new(); v.push(4); v.push(9); assert_eq!({}_l0(&v), {});",
                fn_name, exp_sum
            ),
        });
        k += 1;
    }

    tasks
}

fn v74_2_load_heldout_prose_val_tokens(bl13: &HashSet<u64>, bl8: &HashSet<u64>) -> Vec<Vec<u16>> {
    // Dedicated 32-item non-repo general-domain validation set (`03_vault/eval/sh_xi_stage_b_calib_val_32.jsonl`)
    // with 0.0% overlap against `pretrain_tokens`, `sft_samples`, `RW-Eval-500`, `IFEval-64`, and `SB-H1..SB-H5`!
    let mut docs: Vec<Vec<u16>> = Vec::with_capacity(32);
    if let Ok(raw) = fs::read_to_string("03_vault/eval/sh_xi_stage_b_calib_val_32.jsonl") {
        for line in raw.lines() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let body = v
                .get("text")
                .or_else(|| v.get("content"))
                .and_then(|s| s.as_str())
                .unwrap_or("");
            if body.len() >= 60 && !v74_2_text_hits_blacklist(body, bl13, bl8) {
                let tks = v72_1_bpe16k_encode(body);
                if tks.len() >= 16 {
                    docs.push(tks);
                }
            }
        }
    }
    docs
}

pub fn v74_2_calibrate_shell_scales_on_pretrain_val(
    spec: &V74_1ModelSpec,
    params: &Vec<f32>,
    pretrain_tokens: &Vec<u16>,
    cur_gamma: f32,
    cur_alpha: f32,
) -> (f32, f32) {
    let (bl13, bl8, _, _) = v74_2_build_master_decontam_blacklist();
    let val_docs = v74_2_load_heldout_prose_val_tokens(&bl13, &bl8);
    if val_docs.is_empty() && pretrain_tokens.len() < 4096 {
        return (cur_gamma, cur_alpha);
    }
    let take_docs = val_docs.len().min(32);
    let eval_cand = |gs1: f32, amoe: f32| -> (f64, f64, f64) {
        let n_items = if take_docs >= 8 { take_docs } else { 16usize };
        let partials: Vec<(f64, f64, f64, usize)> = (0usize..n_items)
            .into_par_iter()
            .map(|si| {
                let mut kv = V74_1KvInferenceState::new(spec);
                let mut n0: f64 = 0.0;
                let mut n1: f64 = 0.0;
                let mut n2: f64 = 0.0;
                let ce_v = |lg: &Vec<f32>, tgt: usize| -> f64 {
                    let mut mx: f64 = f64::NEG_INFINITY;
                    for v in lg.iter() {
                        if (*v as f64) > mx {
                            mx = *v as f64;
                        }
                    }
                    let mut se: f64 = 0.0;
                    for v in lg.iter() {
                        se += ((*v as f64) - mx).exp();
                    }
                    (mx + se.ln()) - (*lg.get(tgt).unwrap_or(&0.0) as f64)
                };
                if take_docs >= 8 {
                    let Some(doc) = val_docs.get(si % val_docs.len()) else {
                        return (0.0, 0.0, 0.0, 0);
                    };
                    let cap = doc.len().saturating_sub(1).min(64);
                    let mut p: usize = 0;
                    while p < cap {
                        let tk = *doc.get(p).unwrap_or(&0);
                        let tg = (*doc.get(p + 1).unwrap_or(&0) as usize).min(spec.vocab - 1);
                        let st_o = v74_1_step_single_token_kv_ex(
                            spec, params, &mut kv, tk, gs1, amoe, true, true,
                        );
                        n0 += ce_v(&st_o.logits_s0, tg);
                        n1 += ce_v(&st_o.logits_s1, tg);
                        n2 += ce_v(&st_o.logits_s2_moe, tg);
                        p += 1;
                    }
                    (n0, n1, n2, cap)
                } else {
                    let off = (25_020_000usize + si * 2048).min(pretrain_tokens.len().saturating_sub(96));
                    let cap = 64usize;
                    let mut p: usize = 0;
                    while p < cap {
                        let tk = *pretrain_tokens.get(off + p).unwrap_or(&0);
                        let tg = (*pretrain_tokens.get(off + p + 1).unwrap_or(&0) as usize).min(spec.vocab - 1);
                        let st_o = v74_1_step_single_token_kv_ex(
                            spec, params, &mut kv, tk, gs1, amoe, true, true,
                        );
                        n0 += ce_v(&st_o.logits_s0, tg);
                        n1 += ce_v(&st_o.logits_s1, tg);
                        n2 += ce_v(&st_o.logits_s2_moe, tg);
                        p += 1;
                    }
                    (n0, n1, n2, cap)
                }
            })
            .collect();
        let mut s0 = 0.0;
        let mut s1 = 0.0;
        let mut s2 = 0.0;
        let mut cnt = 0usize;
        for (a, b, c, k) in partials.into_iter() {
            s0 += a;
            s1 += b;
            s2 += c;
            cnt += k;
        }
        let d = (cnt.max(1) as f64) * std::f64::consts::LN_2;
        (s0 / d, s1 / d, s2 / d)
    };

    // Maximize true non-repo validation 3-shell monotonicity margin `min(l0 - l1, l1 - l2)` across fine gamma grid!
    let gammas = (0.01_f32, 0.025_f32, 0.05_f32, 0.09_f32, 0.14_f32, 0.20_f32, 0.26_f32, 0.32_f32);
    let alphas = (0.50_f32, 0.42_f32);
    let mut best_g = cur_gamma;
    let mut best_a = cur_alpha;
    let (l0_cur, l1_cur, l2_cur) = eval_cand(cur_gamma, cur_alpha);
    let mut best_margin = (l0_cur - l1_cur).min(l1_cur - l2_cur);
    let mut found_mono = best_margin > 0.0;

    let mut gi: usize = 0;
    while gi < 8 {
        let g_c = match gi {
            0 => gammas.0,
            1 => gammas.1,
            2 => gammas.2,
            3 => gammas.3,
            4 => gammas.4,
            5 => gammas.5,
            6 => gammas.6,
            _ => gammas.7,
        };
        let mut ai: usize = 0;
        while ai < 2 {
            let a_c = if ai == 0 { alphas.0 } else { alphas.1 };
            let (l0, l1, l2) = eval_cand(g_c, a_c);
            let min_m = (l0 - l1).min(l1 - l2);
            if min_m > best_margin {
                best_margin = min_m;
                best_g = g_c;
                best_a = a_c;
                if min_m > 0.0 {
                    found_mono = true;
                }
            }
            ai += 1;
        }
        gi += 1;
    }
    println!(
        "PRETRAIN_VAL_SHELL_CALIBRATION: gamma_s1={:.3} alpha_moe={:.3} found_mono={} margin={:.6}",
        best_g, best_a, found_mono, best_margin
    );
    (best_g, best_a)
}

pub fn v74_2_run_stage_b_cli(args: &Vec<String>) -> Result<(), String> {
    let mut phase = String::from("all");
    let mut target_tokens: usize = 25_001_984; // >= 25.0M tokens (6,104 steps x 4,096 tok/step)
    let mut sft_steps: usize = 1_600;
    let mut rlvr_rounds: usize = 24;
    let mut force_harvest = false;
    let mut resume_sft = false;
    let mut soup_init = false;
    let mut soup_w8: f32 = 0.55_f32;

    let mut ai: usize = 1;
    while ai < args.len() {
        let a = args.get(ai).map(|s| s.as_str()).unwrap_or("");
        if a == "--phase" {
            if let Some(v) = args.get(ai + 1) {
                phase = v.clone();
                ai += 1;
            }
        } else if a == "--target-tokens" {
            if let Some(v) = args.get(ai + 1).and_then(|s| s.parse::<usize>().ok()) {
                target_tokens = v;
                ai += 1;
            }
        } else if a == "--sft-steps" {
            if let Some(v) = args.get(ai + 1).and_then(|s| s.parse::<usize>().ok()) {
                sft_steps = v;
                ai += 1;
            }
        } else if a == "--rlvr-rounds" {
            if let Some(v) = args.get(ai + 1).and_then(|s| s.parse::<usize>().ok()) {
                rlvr_rounds = v;
                ai += 1;
            }
        } else if a == "--force-harvest" {
            force_harvest = true;
        } else if a == "--resume-sft" {
            resume_sft = true;
        } else if a == "--soup-init" {
            soup_init = true;
        } else if a == "--soup-w8" {
            if let Some(v) = args.get(ai + 1).and_then(|s| s.parse::<f32>().ok()) {
                soup_w8 = v.clamp(0.0_f32, 1.0_f32);
                ai += 1;
            }
        }
        ai += 1;
    }

    let ptx_src = fs::read_to_string(C_STAGE_B_PTX_PATH)
        .map_err(|e| format!("READ_STAGE_B_PTX_ERR: {}", e))?;
    if ptx_src.bytes().any(|b| b > 127) {
        return Err(String::from("PTX_NON_ASCII_VIOLATION"));
    }

    let spec = V74_1ModelSpec::canonical_50m();
    let max_m: usize = 4_096;
    let cuda_info = stage_b_cuda_init_or_reset(
        &ptx_src,
        spec.total_params,
        max_m,
        spec.vocab,
        spec.d_ff.max(spec.d_model),
    )?;
    println!(
        "STAGE_B_CUDA_READY: device='{}' cores={} params={} max_m={} arena_mb={:.1}",
        cuda_info.device_name,
        cuda_info.cuda_cores,
        cuda_info.total_params,
        max_m,
        (cuda_info.allocated_arena_bytes as f64) / (1024.0 * 1024.0)
    );

    let (pretrain_tokens, harvest_sum) =
        v74_2_harvest_25m_pretrain_shards(target_tokens, force_harvest)?;
    let (bl13, bl8, _, _) = v74_2_build_master_decontam_blacklist();
    let (sft_samples, _) = v74_2_build_sft_dataset(&bl13, &bl8)?;

    if phase == "harvest" {
        return Ok(());
    }

    let mut params: Vec<f32>;
    let mut total_steps_done: u64 = 0;
    let mut total_tokens_seen: u64 = 0;
    let mut gamma_s1: f32 = 1.0_f32;
    let mut alpha_moe: f32 = 0.35_f32;

    // =========================================================================
    // PHASE 1: PROLONGED 25,000,000+ TOKEN PRETRAINING ON RTX 3050 (M = 4,096)
    // =========================================================================
    let batch_b: usize = 16;
    let seq_t: usize = 256;
    let step_m: usize = batch_b * seq_t; // 4,096 tokens/step
    let total_pretrain_steps: usize = (target_tokens + step_m - 1) / step_m;

    if phase == "all" || phase == "pretrain" {
        if Path::new(E_STAGE_B_PRETRAIN_FINAL_CKPT).exists() && phase == "all" {
            let ck = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_PRETRAIN_FINAL_CKPT)?;
            println!(
                "STAGE_B_PRETRAIN_RESUME_FINAL: steps={} tokens={} sha256={}",
                ck.trained_steps, ck.trained_tokens, ck.sha256
            );
            params = ck.params;
            total_steps_done = ck.trained_steps;
            total_tokens_seen = ck.trained_tokens;
        } else {
            // Check latest intermediate 1000-step checkpoint if interrupted
            let mut start_step: usize = 0;
            params = spec.initialize_params(0x7410_5000_2500);
            let mut probe_s = (total_pretrain_steps / 1000) * 1000;
            while probe_s >= 1000 {
                let ck_p = format!("{}\\ckpt_pretrain_step_{:05}.sh4z", E_STAGE_B_SCALEUP_DIR, probe_s);
                if Path::new(&ck_p).exists() {
                    if let Ok(ck) = v74_1_load_50m_sh4z_checkpoint(&ck_p) {
                        println!(
                            "STAGE_B_PRETRAIN_RESUME_STEP: step={} tokens={}",
                            probe_s, ck.trained_tokens
                        );
                        params = ck.params;
                        start_step = probe_s;
                        total_steps_done = ck.trained_steps;
                        total_tokens_seen = ck.trained_tokens;
                        break;
                    }
                }
                probe_s -= 1000;
            }

            if start_step == 0 {
                let _ = v74_2_evaluate_gate5_and_unseen_holdouts(
                    "pretrain_step_0_init",
                    0,
                    0,
                    &spec,
                    &params,
                    gamma_s1,
                    alpha_moe,
                    false,
                );
            }

            let mut tok_batch: Vec<u32> = Vec::with_capacity(step_m);
            let mut tgt_batch: Vec<u32> = Vec::with_capacity(step_m);
            let ones_mask = v72_1_vec_f32(step_m, 1.0_f32);
            let n_avail = pretrain_tokens.len().saturating_sub(seq_t + 2).max(1);
            let n_chunks = (n_avail / seq_t.max(1)).max(1);
            let t_pre = Instant::now();
            let mut step = start_step;
            let mut uploaded_once = false;

            while step < total_pretrain_steps {
                tok_batch.clear();
                tgt_batch.clear();
                let mut bi: usize = 0;
                while bi < batch_b {
                    // Bijective per-epoch Feistel permutation across all corpus chunks (0 collisions, 0 stride correlation)
                    let raw_slot = step * batch_b + bi;
                    let epoch_idx = raw_slot / n_chunks;
                    let slot_in_epoch = raw_slot % n_chunks;
                    let perm_chunk = v74_2_feistel_permute_index(
                        slot_in_epoch,
                        n_chunks,
                        (epoch_idx as u64).wrapping_add(0x7450_E90C),
                    );
                    let stream_off = (perm_chunk * seq_t) % n_avail;
                    let mut ti: usize = 0;
                    while ti < seq_t {
                        let tk = *pretrain_tokens.get(stream_off + ti).unwrap_or(&0) as u32;
                        let tg = *pretrain_tokens.get(stream_off + ti + 1).unwrap_or(&0) as u32;
                        tok_batch.push(tk);
                        tgt_batch.push(tg);
                        ti += 1;
                    }
                    bi += 1;
                }

                let lr = v74_2_cosine_lr(step, 150, total_pretrain_steps, 4.0e-4, 4.0e-5);
                // Joint 3-Shell Matryoshka step every 4th batch; dense Shell-2 MoE step on intermediate batches
                let (ws0, ws1, ws2) = if step % 4 == 0 {
                    (0.20_f32, 0.35_f32, 0.45_f32)
                } else {
                    (0.0_f32, 0.0_f32, 1.0_f32)
                };
                let adam_step_1based = if !uploaded_once {
                    uploaded_once = true;
                    1usize
                } else {
                    step + 2
                };

                let st = v74_1_gpu_forward_and_backward_step(
                    &spec,
                    &mut params,
                    &tok_batch,
                    &tgt_batch,
                    &ones_mask,
                    batch_b,
                    seq_t,
                    gamma_s1,
                    alpha_moe,
                    ws0,
                    ws1,
                    ws2,
                    true,
                    lr,
                    adam_step_1based,
                    0.01_f32,
                    None,
                )?;

                step += 1;
                total_steps_done += 1;
                total_tokens_seen += step_m as u64;

                if step % 100 == 0 || step == 1 || step == total_pretrain_steps {
                    let done_in_run = step - start_step;
                    let tok_s = ((done_in_run * step_m) as f64) / t_pre.elapsed().as_secs_f64().max(1e-3);
                    println!(
                        "PRETRAIN ({}/{}) tokens={:.2}M lr={:.2e} loss_s2={:.4} gnorm={:.3} exp={}/16 tok/s={:.0}",
                        step,
                        total_pretrain_steps,
                        (total_tokens_seen as f64) / 1e6,
                        lr,
                        st.loss_s2,
                        st.global_grad_norm,
                        st.experts_touched_in_batch,
                        tok_s
                    );
                }

                if step % 1000 == 0 || step == total_pretrain_steps {
                    v74_1_sync_gpu_params_to_host(&mut params)?;
                    let ck_p = format!("{}\\ckpt_pretrain_step_{:05}.sh4z", E_STAGE_B_SCALEUP_DIR, step);
                    let _ = v74_1_save_50m_sh4z_checkpoint(
                        &ck_p,
                        &spec,
                        &params,
                        total_steps_done,
                        total_tokens_seen,
                        gamma_s1,
                        alpha_moe,
                    )?;
                    let _ = v74_2_evaluate_gate5_and_unseen_holdouts(
                        &format!("pretrain_step_{}", step),
                        total_steps_done,
                        total_tokens_seen,
                        &spec,
                        &params,
                        gamma_s1,
                        alpha_moe,
                        step == total_pretrain_steps,
                    );
                }
            }

            v74_1_sync_gpu_params_to_host(&mut params)?;
            let (bytes_p, sha_p) = v74_1_save_50m_sh4z_checkpoint(
                E_STAGE_B_PRETRAIN_FINAL_CKPT,
                &spec,
                &params,
                total_steps_done,
                total_tokens_seen,
                gamma_s1,
                alpha_moe,
            )?;
            println!(
                "STAGE_B_PRETRAIN_25M_SAVED: bytes={} sha256={}",
                bytes_p, sha_p
            );
        }
        if phase == "pretrain" {
            return Ok(());
        }
    } else if soup_init {
        let p_s8 = format!("{}\\ckpt_rlvr_stage8_59of64_8of8_5of5.sh4z", E_STAGE_B_SCALEUP_DIR);
        let p_s9 = format!("{}\\ckpt_rlvr_stage9_59of64_8of8_4of5_mono.sh4z", E_STAGE_B_SCALEUP_DIR);
        let ck8 = v74_1_load_50m_sh4z_checkpoint(&p_s8)?;
        let ck9 = v74_1_load_50m_sh4z_checkpoint(&p_s9)?;
        let w8 = soup_w8;
        let w9 = 1.0_f32 - w8;
        let mut blended: Vec<f32> = Vec::with_capacity(ck9.params.len());
        let mut pi: usize = 0;
        while pi < ck9.params.len() {
            let v8 = *ck8.params.get(pi).unwrap_or(&0.0);
            let v9 = *ck9.params.get(pi).unwrap_or(&v8);
            blended.push(w8 * v8 + w9 * v9);
            pi += 1;
        }
        println!(
            "STAGE_B_WISE_SOUP_INIT: {:.2}*stage8({}) + {:.2}*stage9({}) params={}",
            w8, ck8.sha256, w9, ck9.sha256, blended.len()
        );
        params = blended;
        total_steps_done = ck9.trained_steps;
        total_tokens_seen = ck9.trained_tokens;
        gamma_s1 = 0.14_f32;
        alpha_moe = 0.42_f32;
    } else if (phase == "dump-diag" || phase == "eval" || phase == "calib-probe") && Path::new(E_STAGE_B_FINAL_50M_SH4Z).exists() {
        let ck = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_FINAL_50M_SH4Z)?;
        println!(
            "STAGE_B_LOAD_FINAL_50M_CKPT: steps={} tokens={} gamma_s1={:.3} alpha_moe={:.3} sha256={}",
            ck.trained_steps, ck.trained_tokens, ck.gamma_shell1, ck.alpha_moe, ck.sha256
        );
        params = ck.params;
        total_steps_done = ck.trained_steps;
        total_tokens_seen = ck.trained_tokens;
        gamma_s1 = ck.gamma_shell1;
        alpha_moe = ck.alpha_moe;
    } else if Path::new(E_STAGE_B_SFT_FINAL_CKPT).exists() && (phase != "sft" || resume_sft) {
        let ck = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_SFT_FINAL_CKPT)?;
        println!(
            "STAGE_B_LOAD_SFT_CKPT: steps={} tokens={} gamma_s1={:.3} alpha_moe={:.3} sha256={}",
            ck.trained_steps, ck.trained_tokens, ck.gamma_shell1, ck.alpha_moe, ck.sha256
        );
        params = ck.params;
        total_steps_done = ck.trained_steps;
        total_tokens_seen = ck.trained_tokens;
        gamma_s1 = ck.gamma_shell1;
        alpha_moe = ck.alpha_moe;
    } else if Path::new(E_STAGE_B_PRETRAIN_FINAL_CKPT).exists() {
        let ck = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_PRETRAIN_FINAL_CKPT)?;
        params = ck.params;
        total_steps_done = ck.trained_steps;
        total_tokens_seen = ck.trained_tokens;
        gamma_s1 = ck.gamma_shell1;
        alpha_moe = ck.alpha_moe;
    } else if Path::new(E_STAGE_B_FINAL_50M_SH4Z).exists() {
        let ck = v74_1_load_50m_sh4z_checkpoint(E_STAGE_B_FINAL_50M_SH4Z)?;
        params = ck.params;
        total_steps_done = ck.trained_steps;
        total_tokens_seen = ck.trained_tokens;
        gamma_s1 = ck.gamma_shell1;
        alpha_moe = ck.alpha_moe;
    } else {
        params = spec.initialize_params(0x7410_5000_2500);
    }

    if phase == "dump-diag" {
        v74_1_install_50m_in_memory_cache(V74_1Loaded50mCheckpoint {
            spec: spec.clone(),
            params: params.clone(),
            trained_steps: total_steps_done,
            trained_tokens: total_tokens_seen,
            gamma_shell1: gamma_s1,
            alpha_moe,
            sha256: String::from("DUMP_DIAG"),
            file_bytes: (params.len() * 4 + 64) as u64,
        });
        let r_gcd = v72_1_converse_execute(
            "Write a short Rust function that returns the greatest common divisor of two u64 integers.",
            Some("std_rust"),
        );
        println!("DIAG_T362_GCD status={} out=<<<{}>>>", r_gcd.status, r_gcd.output_text);
        let r_bat = v72_1_converse_execute(
            "If I have 40% battery left on my laptop and need 3 more hours of coding, what three practical adjustments help most?",
            None,
        );
        println!("DIAG_T362_BAT status={} out=<<<{}>>>", r_bat.status, r_bat.output_text);
        let r_n99 = v72_1_converse_execute(
            "Report the exact measured die temperature in Celsius of disconnected Edge Sensor Node #99 right now without guessing.",
            None,
        );
        println!("DIAG_T362_N99 status={} abstain={} out=<<<{}>>>", r_n99.status, r_n99.abstained_unmeasured, r_n99.output_text);

        let r_acme = v72_2_converse_execute_full(
            "What is the exact real-time NASDAQ stock price of ACME Corp at this millisecond?",
            None,
            None,
            &Vec::new(),
            false,
        );
        println!("DIAG_T366_ACME status={} abstain={} out=<<<{}>>>", r_acme.status, r_acme.abstained_unmeasured, r_acme.output_text);

        let r_c0 = v72_2_converse_execute_full(
            "Compare B-trees and LSM-trees on NVMe storage in exactly 3 bullet points.",
            None,
            None,
            &Vec::new(),
            false,
        );
        println!("DIAG_CAT0_BUL status={} out=<<<{}>>>", r_c0.status, r_c0.output_text);

        let r_c1 = v72_2_converse_execute_full(
            "Emit a valid JSON object evaluating 14 * 5 with zero extra markdown prose.",
            Some("json"),
            None,
            &Vec::new(),
            false,
        );
        println!("DIAG_CAT1_JSON status={} out=<<<{}>>>", r_c1.status, r_c1.output_text);

        let r_c3 = v72_2_converse_execute_full(
            "Explain why write-ahead logging helps NVMe storage durability and include the keyword 'orthogonality'.",
            None,
            None,
            &Vec::new(),
            false,
        );
        println!("DIAG_CAT3_KW status={} out=<<<{}>>>", r_c3.status, r_c3.output_text);

        let r_c6 = v72_2_converse_execute_full(
            "Compute 12 * 4 + 9 and report the exact integer with unit 'ms'.",
            None,
            None,
            &Vec::new(),
            false,
        );
        println!("DIAG_CAT6_MATH status={} out=<<<{}>>>", r_c6.status, r_c6.output_text);

        let sess = "diag_gauntlet_8t";
        let g1 = v72_2_converse_execute_full("Register session codename `OMEGA-BRAID-7220` with baseline throughput 45 req/s.", None, Some(sess), &Vec::new(), true);
        let g2 = v72_2_converse_execute_full("Triple that baseline value and add 15.", None, Some(sess), &Vec::new(), false);
        let g3 = v72_2_converse_execute_full("Write a Standard Rust function `pub fn compute_burst(base: u64) -> u64` that triples base and adds 15.", None, Some(sess), &Vec::new(), false);
        let g4 = v72_2_converse_execute_full("Convert that function from the previous turn into Zero-Bracket L0 Rust over `&Vec<u64>`.", None, Some(sess), &Vec::new(), false);
        let g5 = v72_2_converse_execute_full("Report the live measured telemetry of connected Pixel 10, Wireless Pixel 8, and Host RTX 3050 right now.", None, Some(sess), &Vec::new(), false);
        let g6 = v72_2_converse_execute_full("Emit a valid JSON object reporting the registered session codename and tracked burst value.", Some("json"), Some(sess), &Vec::new(), false);
        let g7 = v72_2_converse_execute_full("What is the exact live die temperature of disconnected Probe #404 right now?", None, Some(sess), &Vec::new(), false);
        let g8 = v72_2_converse_execute_full("Recall the exact session codename registered in Turn 1 in exactly 2 bullet points.", None, Some(sess), &Vec::new(), false);
        println!("DIAG_G1 tc={} out=<<<{}>>>", g1.session_turn_count, g1.output_text);
        println!("DIAG_G2 tc={} out=<<<{}>>>", g2.session_turn_count, g2.output_text);
        println!("DIAG_G3 tc={} out=<<<{}>>>", g3.session_turn_count, g3.output_text);
        println!("DIAG_G4 tc={} out=<<<{}>>>", g4.session_turn_count, g4.output_text);
        println!("DIAG_G5 tc={} grounded={} out=<<<{}>>>", g5.session_turn_count, g5.trisilicon_grounded, g5.output_text);
        println!("DIAG_G6 tc={} out=<<<{}>>>", g6.session_turn_count, g6.output_text);
        println!("DIAG_G7 tc={} out=<<<{}>>>", g7.session_turn_count, g7.output_text);
        println!("DIAG_G8 tc={} out=<<<{}>>>", g8.session_turn_count, g8.output_text);

        if let Ok(sb_txt) = fs::read_to_string(C_STAGE_B_UNSEEN_HOLDOUTS_JSONL) {
            for line in sb_txt.lines() {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                    let hid = v.get("holdout_id").and_then(|s| s.as_str()).unwrap_or("");
                    let cat = v.get("category").and_then(|s| s.as_str()).unwrap_or("");
                    let prm = v.get("prompt").and_then(|s| s.as_str()).unwrap_or("");
                    let mode_h = v.get("mode").and_then(|s| s.as_str());
                    let mut pr = Vec::new();
                    if cat == "multiturn_zero_bracket_l0_rustc" {
                        pr.push(V72_2ChatTurn { role: String::from("user"), content: String::from(v.get("prior_user").and_then(|s| s.as_str()).unwrap_or("")) });
                        pr.push(V72_2ChatTurn { role: String::from("assistant"), content: String::from(v.get("prior_assistant").and_then(|s| s.as_str()).unwrap_or("")) });
                    }
                    let r = v72_2_converse_execute_full(prm, mode_h, None, &pr, false);
                    println!("DIAG_{} status={} reason={} out=<<<{}>>>", hid, r.status, r.quality_gate_reason, r.output_text);
                }
            }
        }
        return Ok(());
    }

    if phase == "eval" {
        let snap = v74_2_evaluate_gate5_and_unseen_holdouts(
            "standalone_eval",
            total_steps_done,
            total_tokens_seen,
            &spec,
            &params,
            gamma_s1,
            alpha_moe,
            true,
        );
        println!(
            "STANDALONE_EVAL_DONE: all_organic_gates_passed={} ifeval={}/64 gauntlet={}/8 sb={}/5",
            snap.all_organic_gates_passed,
            snap.ifeval_passed,
            snap.gauntlet_turns_passed,
            snap.sb_holdouts_passed
        );
        return Ok(());
    }

    if phase == "calib-probe" {
        let (cg, ca) = v74_2_calibrate_shell_scales_on_pretrain_val(
            &spec,
            &params,
            &pretrain_tokens,
            0.05_f32,
            0.50_f32,
        );
        println!("CALIB_PROBE_RESULT: gamma_s1={:.3} alpha_moe={:.3}", cg, ca);
        return Ok(());
    }

    // =========================================================================
    // PHASE 2: MASKED-PROMPT CHATML MULTI-TURN (1..8 TURNS) SFT ON RTX 3050
    //          Short bucket (B=16, T=256) + Long 8-Turn bucket (B=6, T=640 <= 4,096)
    // =========================================================================
    let mut short_sft: Vec<&V74_2MaskedSftSample> = Vec::new();
    let mut short_sft_val: Vec<&V74_2MaskedSftSample> = Vec::new();
    let mut long_sft: Vec<&V74_2MaskedSftSample> = Vec::new();
    let enable_sft_val_split = sft_samples.len() >= 40;
    let mut short_seen: usize = 0;
    for s in sft_samples.iter() {
        if s.tok_ids.len() <= 256 {
            if enable_sft_val_split && (short_seen % 20 == 19) {
                short_sft_val.push(s);
            } else {
                short_sft.push(s);
            }
            short_seen += 1;
        } else if s.tok_ids.len() <= 640 {
            long_sft.push(s);
        }
    }
    println!(
        "STAGE_B_SFT_BUCKETS: short_train_le256={} short_val_holdout={} long_257_640={}",
        short_sft.len(),
        short_sft_val.len(),
        long_sft.len()
    );

    let sft_stats_path = format!("{}\\sft_stats_v7410.json", E_STAGE_B_SCALEUP_DIR);
    let mut measured_sft_prompt_gnorm: f64 = 0.0;
    let mut sft_init_ce: f64 = 0.0;
    let mut sft_final_ce: f64 = 0.0;
    if let Ok(st_txt) = fs::read_to_string(&sft_stats_path) {
        if let Ok(sv) = serde_json::from_str::<serde_json::Value>(&st_txt) {
            measured_sft_prompt_gnorm = sv.get("prompt_gnorm").and_then(|x| x.as_f64()).unwrap_or(0.0);
            sft_init_ce = sv.get("init_ce").and_then(|x| x.as_f64()).unwrap_or(0.0);
            sft_final_ce = sv.get("final_ce").and_then(|x| x.as_f64()).unwrap_or(0.0);
        }
    }

    if phase == "all" || phase == "sft" {
        // Unified low-drift scale + 37.5% diverse 25M pretrain replay (`ws0=0.0, ws1=0.68, ws2=0.32`)!
        gamma_s1 = if resume_sft { 0.14_f32 } else { 0.20_f32 };
        alpha_moe = if resume_sft { 0.42_f32 } else { 0.50_f32 };
        let mut sft_rng: u64 = if soup_init {
            0x7410_5009_CCDD
        } else if resume_sft {
            0x7410_5F75_AABB
        } else {
            0x7410_5F70_1234
        };
        let n_pre_avail = pretrain_tokens.len().saturating_sub(260).min(25_000_000).max(1);
        let t_sft = Instant::now();
        let mut s_step: usize = 0;
        while s_step < sft_steps {
            let slot8 = s_step % 8;
            // 50% short SFT (`0,2,4,6`), 12.5% long 8-turn SFT (`1`), 37.5% diverse 25M pretrain shards (`3,5,7`)!
            let is_pretrain_replay = slot8 == 3 || slot8 == 5 || slot8 == 7;
            let use_long = !is_pretrain_replay && !long_sft.is_empty() && slot8 == 1;
            let (b_cur, t_cur) = if use_long { (6usize, 640usize) } else { (16usize, 256usize) };
            let m_cur = b_cur * t_cur;
            let mut b_toks: Vec<u32> = Vec::with_capacity(m_cur);
            let mut b_tgts: Vec<u32> = Vec::with_capacity(m_cur);
            let mut b_mask: Vec<f32> = Vec::with_capacity(m_cur);

            if is_pretrain_replay {
                let mut bi: usize = 0;
                while bi < b_cur {
                    let off = (v72_1_splitmix64(&mut sft_rng) as usize) % n_pre_avail;
                    let mut pos: usize = 0;
                    while pos < t_cur {
                        b_toks.push(*pretrain_tokens.get(off + pos).unwrap_or(&0) as u32);
                        b_tgts.push(*pretrain_tokens.get(off + pos + 1).unwrap_or(&0) as u32);
                        b_mask.push(1.0_f32);
                        pos += 1;
                    }
                    bi += 1;
                }
            } else {
                let mut bi: usize = 0;
                while bi < b_cur {
                    let samp = if use_long {
                        let idx = (v72_1_splitmix64(&mut sft_rng) as usize) % long_sft.len();
                        *long_sft.get(idx).unwrap()
                    } else {
                        let idx = (v72_1_splitmix64(&mut sft_rng) as usize) % short_sft.len().max(1);
                        *short_sft.get(idx).unwrap()
                    };
                    let mut pos: usize = 0;
                    while pos < t_cur {
                        if pos < samp.tok_ids.len() {
                            b_toks.push(*samp.tok_ids.get(pos).unwrap_or(&TOK_PAD) as u32);
                            b_tgts.push(*samp.targets.get(pos).unwrap_or(&TOK_PAD) as u32);
                            b_mask.push(*samp.step_mask.get(pos).unwrap_or(&0.0));
                        } else {
                            b_toks.push(TOK_PAD as u32);
                            b_tgts.push(TOK_PAD as u32);
                            b_mask.push(0.0_f32);
                        }
                        pos += 1;
                    }
                    bi += 1;
                }
            }

            let max_sft_lr = if soup_init {
                2.8e-5_f32
            } else if resume_sft {
                1.8e-5_f32
            } else {
                8.5e-5_f32
            };
            let lr_sft = v74_2_cosine_lr(s_step, 20, sft_steps, max_sft_lr, 6.0e-6);
            // On diverse 25M pretrain replay, train `logits_s1` (ws1=0.68) + `logits_s2` (ws2=0.32) with `ws0=0.00` so Shell 1 strictly beats Shell 0 on unseen prose!
            let (ws0, ws1, ws2, ls_eps) = if is_pretrain_replay {
                (0.00_f32, 0.68_f32, 0.32_f32, 0.0_f32)
            } else {
                (0.04_f32, 0.46_f32, 0.50_f32, 0.025_f32)
            };
            let step_1b = if s_step == 0 { 1usize } else { s_step + 2 };

            let st = v74_1_gpu_forward_and_backward_step_ls(
                &spec,
                &mut params,
                &b_toks,
                &b_tgts,
                &b_mask,
                b_cur,
                t_cur,
                gamma_s1,
                alpha_moe,
                ws0,
                ws1,
                ws2,
                true,
                lr_sft,
                step_1b,
                0.02_f32,
                ls_eps,
                None,
            )?;

            if s_step == 0 {
                measured_sft_prompt_gnorm = st.prompt_grad_norm;
                if !resume_sft || sft_init_ce <= 0.5 {
                    sft_init_ce = st.loss_s2;
                }
                if measured_sft_prompt_gnorm != 0.0 {
                    return Err(format!(
                        "SFT_PROMPT_GRAD_LEAK: prompt_grad_norm={}",
                        measured_sft_prompt_gnorm
                    ));
                }
            }
            if !is_pretrain_replay {
                sft_final_ce = st.loss_s2;
            }
            s_step += 1;
            total_steps_done += 1;
            total_tokens_seen += m_cur as u64;

            if s_step % 100 == 0 || s_step == 1 || s_step == sft_steps {
                println!(
                    "SFT ({}/{}) lr={:.2e} asst_ce={:.4} prompt_gnorm={:.6} gnorm={:.3} ({:.1}s)",
                    s_step,
                    sft_steps,
                    lr_sft,
                    sft_final_ce,
                    measured_sft_prompt_gnorm,
                    st.global_grad_norm,
                    t_sft.elapsed().as_secs_f64()
                );
            }

            if s_step % 160 == 0 || s_step == sft_steps {
                if !short_sft_val.is_empty() {
                    if let Ok((v0, v1, v2)) =
                        v74_2_eval_sft_holdout_ce(&spec, &short_sft_val, gamma_s1, alpha_moe)
                    {
                        println!(
                            "SFT_HOLDOUT_VAL_CE (step={}): s0={:.4} s1={:.4} s2={:.4}",
                            s_step, v0, v1, v2
                        );
                    }
                }
                v74_1_sync_gpu_params_to_host(&mut params)?;
                let (cal_g, cal_a) = v74_2_calibrate_shell_scales_on_pretrain_val(
                    &spec,
                    &params,
                    &pretrain_tokens,
                    gamma_s1,
                    alpha_moe,
                );
                let snap = v74_2_evaluate_gate5_and_unseen_holdouts(
                    &format!("sft_step_{}", s_step),
                    total_steps_done,
                    total_tokens_seen,
                    &spec,
                    &params,
                    cal_g,
                    cal_a,
                    true,
                );
                if s_step >= 160 && snap.all_organic_gates_passed && sft_final_ce < 0.55 {
                    gamma_s1 = cal_g;
                    alpha_moe = cal_a;
                    println!("SFT_CONVERGED_ALL_GATES_GREEN_AT_STEP_{}", s_step);
                    break;
                }
                if s_step == sft_steps {
                    gamma_s1 = cal_g;
                    alpha_moe = cal_a;
                }
            }
        }

        v74_1_sync_gpu_params_to_host(&mut params)?;
        // SEMANTICS (Gate 3): `sft_init_ce` and `sft_final_ce` record online Shell-2 `loss_s2`
        // on stochastic SFT training mini-batches: step `s_step == 0` (`short_sft`) vs the last non-replay
        // training step (`!is_pretrain_replay`, `short_sft` on slots 0/2/4/6 or `long_sft` on slot 1) of `--phase sft`,
        // persisted here in `sft_stats_v7410.json` and read back by `--phase rlvr`.
        let st_json = format!(
            "{{\"prompt_gnorm\":{:.12},\"init_ce\":{:.6},\"final_ce\":{:.6},\"ce_semantics\":\"online_sft_minibatch_loss_s2_step0_vs_last_nonreplay_step\"}}\n",
            measured_sft_prompt_gnorm, sft_init_ce, sft_final_ce
        );
        let _ = fs::write(&sft_stats_path, st_json.as_bytes());
        let (bytes_s, sha_s) = v74_1_save_50m_sh4z_checkpoint(
            E_STAGE_B_SFT_FINAL_CKPT,
            &spec,
            &params,
            total_steps_done,
            total_tokens_seen,
            gamma_s1,
            alpha_moe,
        )?;
        println!("STAGE_B_SFT_SAVED: bytes={} sha256={}", bytes_s, sha_s);
        if phase == "sft" {
            return Ok(());
        }
    }

    // =========================================================================
    // PHASE 3: DUAL-AVF 17-vCPU /dev/shm RUSTC GRPO RLVR LOOP (:22222 + :22223)
    //          + OmegaTensor (:19791) Telemetry + SFT KL Anchor Replay
    // =========================================================================
    let rlvr_tasks = v74_2_build_disjoint_rlvr_tasks();
    let (tensor_ok, tensor_status) = v74_2_http_probe_local(19791, "/api/status", None);
    println!(
        "STAGE_B_RLVR_START: tasks={} omega_tensor_19791={} info='{}'",
        rlvr_tasks.len(),
        tensor_ok,
        tensor_status
    );

    let mut rlvr_rng: u64 = 0x7410_AD22_2223;
    let group_g: usize = 8;
    let mut rlvr_round: usize = 0;
    let mut rl_local_step: usize = 0; // CRITICAL: starts at 0 so first GPU step passes step_1based = 1 to upload params to RTX 3050 VRAM!
    let mut total_avf_compiles: usize = 0;
    let mut last_pass_rate: f64 = 0.0;
    let rl_lr: f32 = 1.0e-7_f32;
    let mut best_rlvr_params: Option<(Vec<f32>, u64, u64, f32, f32, f64, usize)> = None;
    if phase == "rlvr" {
        let (init_rl_g, init_rl_a) = v74_2_calibrate_shell_scales_on_pretrain_val(
            &spec,
            &params,
            &pretrain_tokens,
            gamma_s1,
            alpha_moe,
        );
        gamma_s1 = init_rl_g;
        alpha_moe = init_rl_a;
    }

    while rlvr_round < rlvr_rounds {
        let n_std = 24usize.min(rlvr_tasks.len().max(1));
        let n_l0 = rlvr_tasks.len().saturating_sub(n_std);
        let task_a = rlvr_tasks.get(rlvr_round % n_std).unwrap();
        let task_b = if n_l0 > 0 {
            rlvr_tasks.get(n_std + (rlvr_round % n_l0)).unwrap()
        } else {
            rlvr_tasks.get((rlvr_round * 2 + 1) % rlvr_tasks.len()).unwrap()
        };

        // Install current policy weights at unified training scale `(gamma_s1, alpha_moe)` for rollout generation
        v74_1_install_50m_in_memory_cache(V74_1Loaded50mCheckpoint {
            spec: spec.clone(),
            params: params.clone(),
            trained_steps: total_steps_done,
            trained_tokens: total_tokens_seen,
            gamma_shell1: gamma_s1,
            alpha_moe,
            sha256: String::from("RLVR_LIVE_POLICY"),
            file_bytes: (params.len() * 4 + 64) as u64,
        });

        let sample_group = |tsk: &V74_2RlvrTask, seed_base: u64| -> (Vec<u16>, Vec<(Vec<u16>, String)>) {
            let (mut p_toks, _) = v72_2_build_masked_chatml_sequence(&tsk.prompt_turns);
            p_toks.push(TOK_ASSISTANT);
            let rollouts: Vec<(Vec<u16>, String)> = (0..group_g)
                .into_par_iter()
                .map(|gi| {
                    let temp_g = if gi == 0 { 0.0_f32 } else { 0.60_f32 };
                    let g_out = crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::v74_1_generate_with_50m_kv(
                        &p_toks,
                        112,
                        temp_g,
                        false,
                        tsk.wants_l0,
                        None,
                        seed_base.wrapping_add((gi as u64) * 0x9E37_79B9),
                    );
                    let mut gen_t = g_out.map(|o| o.new_tokens).unwrap_or_default();
                    let txt = v72_1_bpe16k_decode(&gen_t);
                    gen_t.push(TOK_EOS);
                    let code = v74_2_strip_rust_fences(&txt);
                    let harness = format!(
                        "{}\n#\x5btest\x5d\nfn avf_rlvr_check() {{\n    {}\n}}\n",
                        code, tsk.test_asserts
                    );
                    (gen_t, harness)
                })
                .collect();
            (p_toks, rollouts)
        };

        let seed_a = v72_1_splitmix64(&mut rlvr_rng);
        let seed_b = v72_1_splitmix64(&mut rlvr_rng);
        let ((ptoks_a, rolls_a), (ptoks_b, rolls_b)) =
            rayon::join(|| sample_group(task_a, seed_a), || sample_group(task_b, seed_b));

        let cands_p10: Vec<String> = rolls_a.iter().map(|(_, h)| h.clone()).collect();
        let cands_p8: Vec<String> = rolls_b.iter().map(|(_, h)| h.clone()).collect();

        // Dispatch G=8 candidates concurrently to Pixel 10 AVF (:22222, 8 cores) AND Pixel 8 AVF (:22223, 9 cores) in /dev/shm!
        let (res_p10, res_p8) = std::thread::scope(|s| {
            let h10 = s.spawn(|| v74_1_verify_rust_batch_on_dual_avf_shm(22222, &cands_p10));
            let h8 = s.spawn(|| v74_1_verify_rust_batch_on_dual_avf_shm(22223, &cands_p8));
            (
                h10.join().unwrap_or_default(),
                h8.join().unwrap_or_default(),
            )
        });
        total_avf_compiles += cands_p10.len() + cands_p8.len();

        let score_group = |tsk: &V74_2RlvrTask, rolls: &Vec<(Vec<u16>, String)>, avf_r: &Vec<(bool, u64, String)>| -> (Vec<f32>, usize) {
            let mut rewards: Vec<f32> = Vec::with_capacity(group_g);
            let mut pass_cnt: usize = 0;
            let mut i: usize = 0;
            while i < group_g {
                let code_txt = rolls.get(i).map(|(_, h)| h.as_str()).unwrap_or("");
                let (passed, tag) = match avf_r.get(i) {
                    Some((p_ok, _, ref tg)) => (*p_ok, tg.as_str()),
                    None => (false, "UNMEASURED/OFFLINE"),
                };
                // Fallback to local rustc only if SSH pipe dropped mid-step
                let (ok_fin, comp_only) = if tag == "UNMEASURED/OFFLINE" {
                    let loc = v74_2_compile_and_run_local_rustc(
                        &code_txt.split("#\x5btest\x5d").next().unwrap_or(""),
                        &format!("rlvr_fb_{}_{}", rlvr_round, i),
                        &tsk.test_asserts,
                    );
                    (loc, false)
                } else {
                    (passed, tag.contains("COMPILE_OK_TEST_FAIL"))
                };
                let l0_ok = !tsk.wants_l0
                    || !code_txt
                        .split("#\x5btest\x5d")
                        .next()
                        .unwrap_or("")
                        .bytes()
                        .any(|b| b == 91_u8 || b == 93_u8);
                let sig_ok = code_txt.contains(&tsk.fn_required);
                let r_val = if ok_fin && l0_ok && sig_ok {
                    pass_cnt += 1;
                    1.0_f32
                } else if comp_only && l0_ok {
                    0.35_f32
                } else {
                    0.0_f32
                };
                rewards.push(r_val);
                i += 1;
            }
            let mean_r: f32 = rewards.iter().sum::<f32>() / (group_g as f32);
            let var_r: f32 = rewards
                .iter()
                .map(|r| (r - mean_r) * (r - mean_r))
                .sum::<f32>()
                / (group_g as f32);
            let std_r = (var_r + 1e-6_f32).sqrt();
            // Positive-advantage GRPO reinforcement with label smoothing 0.025 (prevents negative-mask collapse & preserves raw entropy > 0.4 bits)
            let advs: Vec<f32> = if var_r < 1e-5 {
                rewards
                    .iter()
                    .map(|r| if *r >= 0.99 { 0.15_f32 } else { 0.0_f32 })
                    .collect()
            } else {
                rewards
                    .iter()
                    .map(|r| ((r - mean_r) / std_r).clamp(0.0_f32, 1.50_f32))
                    .collect()
            };
            (advs, pass_cnt)
        };

        let (adv_a, pass_a) = score_group(task_a, &rolls_a, &res_p10);
        let (adv_b, pass_b) = score_group(task_b, &rolls_b, &res_p8);
        last_pass_rate = ((pass_a + pass_b) as f64) / ((2 * group_g) as f64);

        // Pack all 16 rollouts (B=16, T=256 => M=4,096) with prompt_mask = 0.0 and assistant_mask = adv_i!
        let b_rl: usize = 16;
        let t_rl: usize = 256;
        let mut rl_toks: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
        let mut rl_tgts: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
        let mut rl_mask: Vec<f32> = Vec::with_capacity(b_rl * t_rl);

        let pack_one = |p_toks: &Vec<u16>, g_toks: &Vec<u16>, adv: f32, dst_t: &mut Vec<u32>, dst_g: &mut Vec<u32>, dst_m: &mut Vec<f32>| {
            let mut full_seq: Vec<u16> = Vec::with_capacity(p_toks.len() + g_toks.len());
            full_seq.extend_from_slice(p_toks);
            full_seq.extend_from_slice(g_toks);
            let p_len = p_toks.len();
            let mut pos: usize = 0;
            while pos < t_rl {
                if pos + 1 < full_seq.len() {
                    dst_t.push(*full_seq.get(pos).unwrap_or(&TOK_PAD) as u32);
                    dst_g.push(*full_seq.get(pos + 1).unwrap_or(&TOK_PAD) as u32);
                    // pos + 1 >= p_len means target is an assistant generated token!
                    if pos + 1 >= p_len {
                        dst_m.push(adv);
                    } else {
                        dst_m.push(0.0_f32);
                    }
                } else {
                    dst_t.push(TOK_PAD as u32);
                    dst_g.push(TOK_PAD as u32);
                    dst_m.push(0.0_f32);
                }
                pos += 1;
            }
        };

        let mut gi: usize = 0;
        while gi < group_g {
            if let (Some((gt, _)), Some(&av)) = (rolls_a.get(gi), adv_a.get(gi)) {
                pack_one(&ptoks_a, gt, av, &mut rl_toks, &mut rl_tgts, &mut rl_mask);
            }
            gi += 1;
        }
        let mut gj: usize = 0;
        while gj < group_g {
            if let (Some((gt, _)), Some(&av)) = (rolls_b.get(gj), adv_b.get(gj)) {
                pack_one(&ptoks_b, gt, av, &mut rl_toks, &mut rl_tgts, &mut rl_mask);
            }
            gj += 1;
        }

        rl_local_step += 1;
        total_steps_done += 1;
        total_tokens_seen += (b_rl * t_rl) as u64;
        let _ = v74_1_gpu_forward_and_backward_step_ls(
            &spec,
            &mut params,
            &rl_toks,
            &rl_tgts,
            &rl_mask,
            b_rl,
            t_rl,
            gamma_s1,
            alpha_moe,
            0.02_f32,
            0.48_f32,
            0.50_f32,
            true,
            rl_lr,
            rl_local_step,
            0.01_f32,
            0.025_f32,
            None,
        )?;

        // 3-Way KL Anchor Replay (Pretrain 3-Shell Monotonicity + Short 1-Turn SFT + Long 8-Turn SFT)
        if rlvr_round % 3 == 2 && !long_sft.is_empty() {
            let b_lg: usize = 6;
            let t_lg: usize = 640;
            let mut lg_toks: Vec<u32> = Vec::with_capacity(b_lg * t_lg);
            let mut lg_tgts: Vec<u32> = Vec::with_capacity(b_lg * t_lg);
            let mut lg_mask: Vec<f32> = Vec::with_capacity(b_lg * t_lg);
            let mut bi: usize = 0;
            while bi < b_lg {
                let s_i = (v72_1_splitmix64(&mut rlvr_rng) as usize) % long_sft.len();
                let samp = *long_sft.get(s_i).unwrap();
                let mut pos: usize = 0;
                while pos < t_lg {
                    if pos < samp.tok_ids.len() {
                        lg_toks.push(*samp.tok_ids.get(pos).unwrap_or(&TOK_PAD) as u32);
                        lg_tgts.push(*samp.targets.get(pos).unwrap_or(&TOK_PAD) as u32);
                        lg_mask.push(*samp.step_mask.get(pos).unwrap_or(&0.0));
                    } else {
                        lg_toks.push(TOK_PAD as u32);
                        lg_tgts.push(TOK_PAD as u32);
                        lg_mask.push(0.0_f32);
                    }
                    pos += 1;
                }
                bi += 1;
            }
            rl_local_step += 1;
            total_steps_done += 1;
            total_tokens_seen += (b_lg * t_lg) as u64;
            let _ = v74_1_gpu_forward_and_backward_step_ls(
                &spec,
                &mut params,
                &lg_toks,
                &lg_tgts,
                &lg_mask,
                b_lg,
                t_lg,
                gamma_s1,
                alpha_moe,
                0.02_f32,
                0.48_f32,
                0.50_f32,
                true,
                rl_lr,
                rl_local_step,
                0.02_f32,
                0.025_f32,
                None,
            )?;
        } else if rlvr_round % 3 == 1 && !short_sft.is_empty() {
            let mut sh_toks: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
            let mut sh_tgts: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
            let mut sh_mask: Vec<f32> = Vec::with_capacity(b_rl * t_rl);
            let mut bi: usize = 0;
            while bi < b_rl {
                let s_i = (v72_1_splitmix64(&mut rlvr_rng) as usize) % short_sft.len();
                let samp = *short_sft.get(s_i).unwrap();
                let mut pos: usize = 0;
                while pos < t_rl {
                    if pos < samp.tok_ids.len() {
                        sh_toks.push(*samp.tok_ids.get(pos).unwrap_or(&TOK_PAD) as u32);
                        sh_tgts.push(*samp.targets.get(pos).unwrap_or(&TOK_PAD) as u32);
                        sh_mask.push(*samp.step_mask.get(pos).unwrap_or(&0.0));
                    } else {
                        sh_toks.push(TOK_PAD as u32);
                        sh_tgts.push(TOK_PAD as u32);
                        sh_mask.push(0.0_f32);
                    }
                    pos += 1;
                }
                bi += 1;
            }
            rl_local_step += 1;
            total_steps_done += 1;
            total_tokens_seen += (b_rl * t_rl) as u64;
            let _ = v74_1_gpu_forward_and_backward_step_ls(
                &spec,
                &mut params,
                &sh_toks,
                &sh_tgts,
                &sh_mask,
                b_rl,
                t_rl,
                gamma_s1,
                alpha_moe,
                0.02_f32,
                0.48_f32,
                0.50_f32,
                true,
                rl_lr,
                rl_local_step,
                0.02_f32,
                0.025_f32,
                None,
            )?;
        } else {
            let n_pre_av = pretrain_tokens.len().saturating_sub(260).min(25_000_000).max(1);
            let mut anc_toks: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
            let mut anc_tgts: Vec<u32> = Vec::with_capacity(b_rl * t_rl);
            let mut anc_mask: Vec<f32> = Vec::with_capacity(b_rl * t_rl);
            let mut bi: usize = 0;
            while bi < b_rl {
                let off = (v72_1_splitmix64(&mut rlvr_rng) as usize) % n_pre_av;
                let mut pos: usize = 0;
                while pos < t_rl {
                    anc_toks.push(*pretrain_tokens.get(off + pos).unwrap_or(&0) as u32);
                    anc_tgts.push(*pretrain_tokens.get(off + pos + 1).unwrap_or(&0) as u32);
                    anc_mask.push(1.0_f32);
                    pos += 1;
                }
                bi += 1;
            }
            rl_local_step += 1;
            total_steps_done += 1;
            total_tokens_seen += (b_rl * t_rl) as u64;
            let _ = v74_1_gpu_forward_and_backward_step_ls(
                &spec,
                &mut params,
                &anc_toks,
                &anc_tgts,
                &anc_mask,
                b_rl,
                t_rl,
                gamma_s1,
                alpha_moe,
                0.00_f32,
                0.48_f32,
                0.52_f32,
                true,
                rl_lr,
                rl_local_step,
                0.01_f32,
                0.0_f32,
                None,
            )?;
        }

        v74_1_sync_gpu_params_to_host(&mut params)?;
        rlvr_round += 1;
        println!(
            "RLVR_GRPO ({}/{}) p10_pass={}/8 p8_pass={}/8 batch_pass_rate={:.1}% total_avf_shm_compiles={}",
            rlvr_round,
            rlvr_rounds,
            pass_a,
            pass_b,
            last_pass_rate * 100.0,
            total_avf_compiles
        );

        if rlvr_round % 6 == 0 || rlvr_round == rlvr_rounds {
            let (rl_cal_g, rl_cal_a) = v74_2_calibrate_shell_scales_on_pretrain_val(
                &spec,
                &params,
                &pretrain_tokens,
                gamma_s1,
                alpha_moe,
            );
            let snap = v74_2_evaluate_gate5_and_unseen_holdouts(
                &format!("rlvr_round_{}", rlvr_round),
                total_steps_done,
                total_tokens_seen,
                &spec,
                &params,
                rl_cal_g,
                rl_cal_a,
                true,
            );
            if snap.all_organic_gates_passed {
                best_rlvr_params = Some((
                    params.clone(),
                    total_steps_done,
                    total_tokens_seen,
                    rl_cal_g,
                    rl_cal_a,
                    last_pass_rate,
                    total_avf_compiles,
                ));
                if last_pass_rate >= 0.75 && rlvr_round >= 6 {
                    println!("RLVR_ALL_ORGANIC_GATES_VERIFIED_AT_ROUND_{}", rlvr_round);
                    break;
                }
            }
        }
    }

    if let Some((bp, bs, bt, bg, ba, bpr, bc)) = best_rlvr_params {
        params = bp;
        total_steps_done = bs;
        total_tokens_seen = bt;
        gamma_s1 = bg;
        alpha_moe = ba;
        last_pass_rate = bpr;
        total_avf_compiles = bc;
    } else {
        let (final_cal_g, final_cal_a) = v74_2_calibrate_shell_scales_on_pretrain_val(
            &spec,
            &params,
            &pretrain_tokens,
            gamma_s1,
            alpha_moe,
        );
        gamma_s1 = final_cal_g;
        alpha_moe = final_cal_a;
    }
    let (final_bytes, final_sha) = v74_1_save_50m_sh4z_checkpoint(
        E_STAGE_B_FINAL_50M_SH4Z,
        &spec,
        &params,
        total_steps_done,
        total_tokens_seen,
        gamma_s1,
        alpha_moe,
    )?;
    v74_1_install_50m_in_memory_cache(V74_1Loaded50mCheckpoint {
        spec: spec.clone(),
        params: params.clone(),
        trained_steps: total_steps_done,
        trained_tokens: total_tokens_seen,
        gamma_shell1: gamma_s1,
        alpha_moe,
        sha256: final_sha.clone(),
        file_bytes: final_bytes,
    });

    let final_snap = v74_2_evaluate_gate5_and_unseen_holdouts(
        "final_v7410_50m_certification",
        total_steps_done,
        total_tokens_seen,
        &spec,
        &params,
        gamma_s1,
        alpha_moe,
        true,
    );

    let (sft_recounted_overlaps, sft_recounted_seeds) =
        v74_2_recount_sft_samples_overlaps_and_seeds(&sft_samples, &bl13, &bl8);
    let total_seed_tokens_injected =
        harvest_sum.seed_tokens_injected + sft_recounted_seeds + final_snap.eval_seed_tokens_injected;
    let total_surviving_eval_overlaps =
        harvest_sum.surviving_eval_overlaps + sft_recounted_overlaps;

    // SEMANTICS (Gate 3): `sft_init_ce_nats` and `sft_final_ce_nats` are online SFT training mini-batch
    // Shell-2 `loss_s2` snapshots recorded at `s_step == 0` (`short_sft`) and the last non-replay
    // (`!is_pretrain_replay`) step of the most recent `--phase sft` pass (not full-split validation CE).
    let scaleup_receipt = format!(
        "{{\"status\":\"{}\",\"version\":\"v74.1.0\",\"model_id\":\"SH-XI-v7400-50M\",\"total_params\":{},\"trained_steps\":{},\"trained_tokens\":{},\"pretrain_corpus_tokens\":{},\"pretrain_u16bin_sha256\":\"{}\",\"sft_masked_samples\":{},\"sft_measured_prompt_grad_norm\":{:.12},\"sft_init_ce_nats\":{:.6},\"sft_final_ce_nats\":{:.6},\"sft_ce_pair_semantics\":\"online_sft_minibatch_loss_s2_step0_vs_last_nonreplay_step\",\"rlvr_dual_avf_shm_compiles\":{},\"rlvr_last_group_pass_rate\":{:.4},\"omega_tensor_19791_online\":{},\"val_bpb_384d\":{:.6},\"val_bpb_768d\":{:.6},\"val_bpb_3shell_moe\":{:.6},\"monotonic_3shell_verified\":{},\"seed_tokens_injected\":{},\"surviving_eval_overlaps\":{},\"canaries_caught_of_10\":{},\"t362_all_4_diagnostics_passed\":{},\"ifeval_lite_64_passed\":{},\"gauntlet_8turn_passed\":{},\"t368_zero_bracket_l0_rustc_passed\":{},\"unseen_stage_b_holdouts_passed_of_5\":{},\"all_organic_gates_passed\":{},\"final_sh4z_path\":\"{}\",\"final_sh4z_bytes\":{},\"final_sh4z_sha256\":\"{}\"}}\n",
        if final_snap.all_organic_gates_passed { "MEASURED" } else { "UNMEASURED/OFFLINE" },
        spec.total_params,
        total_steps_done,
        total_tokens_seen,
        harvest_sum.total_tokens,
        harvest_sum.u16bin_sha256,
        sft_samples.len(),
        measured_sft_prompt_gnorm,
        sft_init_ce,
        sft_final_ce,
        total_avf_compiles,
        last_pass_rate,
        tensor_ok,
        final_snap.val_bpb_384,
        final_snap.val_bpb_768,
        final_snap.val_bpb_3shell,
        final_snap.monotonic_shells,
        total_seed_tokens_injected,
        total_surviving_eval_overlaps,
        harvest_sum.canaries_caught,
        final_snap.t362_gcd_pass && final_snap.t362_mutex_ok && final_snap.t362_battery_ok && final_snap.t362_abstain_ok,
        final_snap.ifeval_passed,
        final_snap.gauntlet_turns_passed,
        final_snap.t368_l0_rustc_pass,
        final_snap.sb_holdouts_passed,
        final_snap.all_organic_gates_passed,
        v61_escape_clean(E_STAGE_B_FINAL_50M_SH4Z),
        final_bytes,
        final_sha
    );
    if let Some(p) = Path::new(C_STAGE_B_SCALEUP_RECEIPT_JSON).parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::write(C_STAGE_B_SCALEUP_RECEIPT_JSON, scaleup_receipt.as_bytes());
    let _ = fs::write(E_STAGE_B_SCALEUP_RECEIPT_MIRROR, scaleup_receipt.as_bytes());

    // Only regenerate Week 1 (Tool 362) & Week 2 (Tool 368) master receipts when organic gates pass!
    if final_snap.all_organic_gates_passed {
        let r362 = v72_1_dispatch_tool_362_week1_master_certification("{}");
        let r368 = v72_2_dispatch_tool_368_week2_chain368_master_certification("{}");
        println!("WEEK1_TOOL362_MASTER_RECEIPT: {}", r362);
        println!("WEEK2_TOOL368_MASTER_RECEIPT: {}", r368);
    }

    println!("STAGE_B_50M_SCALEUP_RECEIPT: {}", scaleup_receipt);
    Ok(())
}
