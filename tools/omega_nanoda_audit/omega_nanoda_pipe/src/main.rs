// omega_nanoda_pipe.rs
// ACT-Omega v74.4.0 (CHAIN 421) Zero-Crate Streaming Second-Kernel Audit Pipe:
//   lake env lean4export <Modules...> [-- <Decls...>]  -->  nanoda_bin <3-axiom JSON>
// Pure Rust 2021 std-only, #![deny(warnings)], FIPS 180-4 SHA-256 + 64-bit FNV-1a stream digest.

#![deny(warnings)]

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::Instant;

struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_bits: u64,
}

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_bits: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u64) * 8);
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            if data.len() < need {
                self.buf[self.buf_len..self.buf_len + data.len()].copy_from_slice(data);
                self.buf_len += data.len();
                return;
            }
            self.buf[self.buf_len..64].copy_from_slice(&data[..need]);
            Self::compress(&mut self.state, &self.buf);
            self.buf_len = 0;
            data = &data[need..];
        }
        while data.len() >= 64 {
            let mut blk = [0u8; 64];
            blk.copy_from_slice(&data[..64]);
            Self::compress(&mut self.state, &blk);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize_hex(mut self) -> String {
        let mut pad = [0u8; 72];
        pad[0] = 0x80;
        let pad_len = if self.buf_len < 56 {
            56 - self.buf_len
        } else {
            120 - self.buf_len
        };
        let bits = self.total_bits;
        self.update(&pad[..pad_len]);
        let len_be = bits.to_be_bytes();
        self.buf[56..64].copy_from_slice(&len_be);
        Self::compress(&mut self.state, &self.buf);
        let mut hex = String::with_capacity(64);
        for w in &self.state {
            hex.push_str(&format!("{w:08x}"));
        }
        hex
    }
}

struct Config {
    workspace: PathBuf,
    lake_bin: PathBuf,
    lean4export_bin: PathBuf,
    nanoda_bin: PathBuf,
    config_out: PathBuf,
    summary_out: Option<PathBuf>,
    pp_out: Option<PathBuf>,
    pp_declars: Vec<String>,
    threads: usize,
    stack_mb: usize,
    nat_ext: bool,
    string_ext: bool,
    strict_decl_axioms: bool,
    expect_reject: bool,
    modules: Vec<String>,
    declarations: Vec<String>,
}

fn default_threads() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn parse_args() -> Result<Config, String> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 || args.iter().any(|a| a == "-h" || a == "--help") {
        return Err(String::from("help requested"));
    }

    let mut workspace: Option<PathBuf> = None;
    let mut lake_bin = PathBuf::from("lake");
    let mut lean4export_bin: Option<PathBuf> = None;
    let mut nanoda_bin: Option<PathBuf> = None;
    let mut config_out: Option<PathBuf> = None;
    let mut summary_out: Option<PathBuf> = None;
    let mut pp_out: Option<PathBuf> = None;
    let mut pp_declars: Vec<String> = Vec::new();
    let mut threads = default_threads();
    let mut stack_mb: usize = 128;
    let mut nat_ext = true;
    let mut string_ext = true;
    let mut strict_decl_axioms = false;
    let mut expect_reject = false;
    let mut modules: Vec<String> = Vec::new();
    let mut declarations: Vec<String> = Vec::new();

    let mut i = 1usize;
    let mut after_double_dash = false;
    while i < args.len() {
        let arg = &args[i];
        if after_double_dash {
            declarations.push(arg.clone());
            i += 1;
            continue;
        }
        match arg.as_str() {
            "--" => {
                after_double_dash = true;
                i += 1;
            }
            "--workspace" => {
                i += 1;
                workspace = Some(PathBuf::from(args.get(i).ok_or("--workspace needs value")?));
                i += 1;
            }
            "--lake" => {
                i += 1;
                lake_bin = PathBuf::from(args.get(i).ok_or("--lake needs value")?);
                i += 1;
            }
            "--lean4export" => {
                i += 1;
                lean4export_bin = Some(PathBuf::from(args.get(i).ok_or("--lean4export needs value")?));
                i += 1;
            }
            "--nanoda" => {
                i += 1;
                nanoda_bin = Some(PathBuf::from(args.get(i).ok_or("--nanoda needs value")?));
                i += 1;
            }
            "--config-out" => {
                i += 1;
                config_out = Some(PathBuf::from(args.get(i).ok_or("--config-out needs value")?));
                i += 1;
            }
            "--summary-out" => {
                i += 1;
                summary_out = Some(PathBuf::from(args.get(i).ok_or("--summary-out needs value")?));
                i += 1;
            }
            "--pp-out" => {
                i += 1;
                pp_out = Some(PathBuf::from(args.get(i).ok_or("--pp-out needs value")?));
                i += 1;
            }
            "--pp-declars" => {
                i += 1;
                let v = args.get(i).ok_or("--pp-declars needs comma-separated names")?;
                for d in v.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    pp_declars.push(d.to_string());
                }
                i += 1;
            }
            "--threads" => {
                i += 1;
                let v = args.get(i).ok_or("--threads needs integer")?;
                threads = v.parse::<usize>().map_err(|_| format!("bad --threads: {v}"))?;
                if threads == 0 {
                    threads = default_threads();
                }
                i += 1;
            }
            "--stack-mb" => {
                i += 1;
                let v = args.get(i).ok_or("--stack-mb needs integer")?;
                stack_mb = v.parse::<usize>().map_err(|_| format!("bad --stack-mb: {v}"))?;
                i += 1;
            }
            "--nat-ext" => {
                nat_ext = true;
                i += 1;
            }
            "--no-nat-ext" => {
                nat_ext = false;
                i += 1;
            }
            "--string-ext" => {
                string_ext = true;
                i += 1;
            }
            "--no-string-ext" => {
                string_ext = false;
                i += 1;
            }
            "--strict-decl-axioms" => {
                strict_decl_axioms = true;
                i += 1;
            }
            "--expect-reject" => {
                expect_reject = true;
                i += 1;
            }
            "--modules" => {
                i += 1;
                let v = args.get(i).ok_or("--modules needs comma-separated names")?;
                for m in v.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    modules.push(m.to_string());
                }
                i += 1;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option: {flag}"));
            }
            pos => {
                modules.push(pos.to_string());
                i += 1;
            }
        }
    }

    fn make_abs(p: PathBuf) -> PathBuf {
        if p.is_absolute() {
            p
        } else if let Ok(cwd) = env::current_dir() {
            cwd.join(p)
        } else {
            p
        }
    }

    let workspace = make_abs(workspace.ok_or("missing --workspace")?);
    let lean4export_bin = make_abs(lean4export_bin.ok_or("missing --lean4export")?);
    let nanoda_bin = make_abs(nanoda_bin.ok_or("missing --nanoda")?);
    if lake_bin.components().count() > 1 || lake_bin.is_file() {
        lake_bin = make_abs(lake_bin);
    }
    if modules.is_empty() {
        return Err(String::from("at least one module is required"));
    }
    let config_out = make_abs(config_out.unwrap_or_else(|| workspace.join("nanoda_strict_3axiom.json")));
    let summary_out = summary_out.map(make_abs);
    let pp_out = pp_out.map(make_abs);

    Ok(Config {
        workspace,
        lake_bin,
        lean4export_bin,
        nanoda_bin,
        config_out,
        summary_out,
        pp_out,
        pp_declars,
        threads,
        stack_mb,
        nat_ext,
        string_ext,
        strict_decl_axioms,
        expect_reject,
        modules,
        declarations,
    })
}

fn build_nanoda_json(cfg: &Config) -> String {
    let stack_bytes: u64 = (cfg.stack_mb as u64).saturating_mul(1024 * 1024);
    let mut extra = String::new();
    if !cfg.pp_declars.is_empty() {
        let items: Vec<String> = cfg
            .pp_declars
            .iter()
            .map(|d| format!("\"{}\"", json_escape(d)))
            .collect();
        extra.push_str(&format!(
            "  \"pp_declars\": [{}],\n  \"unknown_pp_declar_hard_error\": true,\n",
            items.join(", ")
        ));
    }
    if let Some(ref ppo) = cfg.pp_out {
        extra.push_str(&format!(
            "  \"pp_output_path\": \"{}\",\n  \"pp_to_stdout\": false,\n",
            json_escape(&ppo.display().to_string())
        ));
    }
    format!(
        "{{\n  \"use_stdin\": true,\n  \"num_threads\": {threads},\n  \"stack_size_bytes\": {stack_bytes},\n  \"permitted_axioms\": [\n    \"propext\",\n    \"Classical.choice\",\n    \"Quot.sound\"\n  ],\n  \"unpermitted_axiom_hard_error\": {strict_decl},\n  \"nat_extension\": {nat_ext},\n  \"string_extension\": {str_ext},\n{extra}  \"print_axioms\": true,\n  \"print_success_message\": true\n}}\n",
        threads = cfg.threads,
        stack_bytes = stack_bytes,
        strict_decl = cfg.strict_decl_axioms,
        nat_ext = cfg.nat_ext,
        str_ext = cfg.string_ext,
        extra = extra,
    )
}

fn drain_to_string<R: Read + Send + 'static>(mut r: R) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut s = String::new();
        let _ = r.read_to_string(&mut s);
        s
    })
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    if let Some(p) = path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        }
    }
    fs::write(path, content.as_bytes()).map_err(|e| format!("write {}: {e}", path.display()))
}

fn run_pipeline(cfg: &Config) -> ExitCode {
    if !cfg.workspace.is_dir() || !cfg.lean4export_bin.is_file() || !cfg.nanoda_bin.is_file() {
        eprintln!("[FAIL] Missing workspace, lean4export, or nanoda_bin path.");
        return ExitCode::from(2);
    }

    let cfg_json = build_nanoda_json(cfg);
    if let Err(e) = write_atomic(&cfg.config_out, &cfg_json) {
        eprintln!("[FAIL] {e}");
        return ExitCode::from(2);
    }
    if let Some(ref ppo) = cfg.pp_out {
        if let Err(e) = write_atomic(ppo, "") {
            eprintln!("[FAIL] pre-create pp_out: {e}");
            return ExitCode::from(2);
        }
    }
    if let Some(ref ppo) = cfg.pp_out {
        if let Err(e) = write_atomic(ppo, "") {
            eprintln!("[FAIL] pre-create pp_out: {e}");
            return ExitCode::from(2);
        }
    }
    if let Some(ref ppo) = cfg.pp_out {
        if let Err(e) = write_atomic(ppo, "") {
            eprintln!("[FAIL] pre-create pp_out: {e}");
            return ExitCode::from(2);
        }
    }

    let start = Instant::now();
    let mut export_cmd = Command::new(&cfg.lake_bin);
    export_cmd
        .current_dir(&cfg.workspace)
        .arg("env")
        .arg(&cfg.lean4export_bin);
    for m in &cfg.modules {
        export_cmd.arg(m);
    }
    if !cfg.declarations.is_empty() {
        export_cmd.arg("--");
        for d in &cfg.declarations {
            export_cmd.arg(d);
        }
    }
    export_cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut exporter = match export_cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[FAIL] spawn lean4export: {e}");
            return ExitCode::from(2);
        }
    };

    let mut nanoda_cmd = Command::new(&cfg.nanoda_bin);
    nanoda_cmd
        .current_dir(&cfg.workspace)
        .arg(&cfg.config_out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut nanoda = match nanoda_cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = exporter.kill();
            let _ = exporter.wait();
            eprintln!("[FAIL] spawn nanoda_bin: {e}");
            return ExitCode::from(2);
        }
    };

    let export_stdout = exporter.stdout.take().expect("export stdout");
    let export_stderr = exporter.stderr.take().expect("export stderr");
    let nanoda_stdin = nanoda.stdin.take().expect("nanoda stdin");
    let nanoda_stdout = nanoda.stdout.take().expect("nanoda stdout");
    let nanoda_stderr = nanoda.stderr.take().expect("nanoda stderr");

    let exp_err_h = drain_to_string(export_stderr);
    let nan_out_h = drain_to_string(nanoda_stdout);
    let nan_err_h = drain_to_string(nanoda_stderr);

    let mut reader = BufReader::with_capacity(256 * 1024, export_stdout);
    let mut writer = BufWriter::with_capacity(256 * 1024, nanoda_stdin);

    let mut line_buf: Vec<u8> = Vec::with_capacity(4096);
    let mut total_lines: u64 = 0;
    let mut thm_rows: u64 = 0;
    let mut axiom_rows: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut fnv64: u64 = 0xcbf29ce484222325;
    let mut sha = Sha256::new();
    let mut pipe_err: Option<String> = None;

    loop {
        line_buf.clear();
        match reader.read_until(b'\n', &mut line_buf) {
            Ok(0) => break,
            Ok(n) => {
                total_bytes += n as u64;
                if line_buf.iter().any(|&b| !b.is_ascii_whitespace()) {
                    total_lines += 1;
                    if line_buf.starts_with(b"{\"thm\":") {
                        thm_rows += 1;
                    } else if line_buf.starts_with(b"{\"axiom\":") {
                        axiom_rows += 1;
                    }
                }
                for &b in &line_buf {
                    fnv64 ^= b as u64;
                    fnv64 = fnv64.wrapping_mul(0x100000001b3);
                }
                sha.update(&line_buf);
                if pipe_err.is_none() {
                    if let Err(e) = writer.write_all(&line_buf) {
                        pipe_err = Some(format!("nanoda stdin closed: {e}"));
                    }
                }
            }
            Err(e) => {
                pipe_err = Some(format!("read lean4export stdout: {e}"));
                break;
            }
        }
    }
    let _ = writer.flush();
    drop(writer);

    let exp_status = exporter.wait();
    let nan_status = nanoda.wait();

    let exp_err = exp_err_h.join().unwrap_or_default();
    let nan_out = nan_out_h.join().unwrap_or_default();
    let nan_err = nan_err_h.join().unwrap_or_default();
    let elapsed_ms = start.elapsed().as_millis();
    let stream_sha256 = sha.finalize_hex();

    let exp_ok = matches!(exp_status, Ok(st) if st.success()) && total_lines > 0;
    let nan_ok = matches!(nan_status, Ok(st) if st.success()) && pipe_err.is_none();

    if cfg.expect_reject {
        if exp_ok && !nan_ok {
            println!(
                "[TRAP CAUGHT] nanoda_bin hard-rejected unpermitted axiom/sorry stream as required | records={total_lines} | elapsed_ms={elapsed_ms}"
            );
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "[FAIL] Expected nanoda_bin to reject adversarial stream, but exp_ok={exp_ok}, nan_ok={nan_ok}"
        );
        return ExitCode::from(5);
    }

    if !exp_ok {
        eprintln!(
            "[FAIL] exporter failed (status={exp_status:?}, records={total_lines}): {}",
            exp_err.trim()
        );
        return ExitCode::from(3);
    }
    if !nan_ok {
        eprintln!(
            "[FAIL] nanoda_bin rejected proof stream (status={nan_status:?}): {} {} {}",
            pipe_err.unwrap_or_default(),
            nan_err.trim(),
            nan_out.trim()
        );
        return ExitCode::from(4);
    }

    if !nan_out.trim().is_empty() {
        for line in nan_out.lines() {
            println!("[NANODA] {}", line.trim());
        }
    }

    let summary_json = format!(
        "{{\n  \"status\": \"PASS\",\n  \"modules\": [{}],\n  \"strict_decl_axioms\": {},\n  \"permitted_axioms\": [\"propext\", \"Classical.choice\", \"Quot.sound\"],\n  \"ndjson_records\": {},\n  \"exported_thm_rows\": {},\n  \"exported_axiom_rows\": {},\n  \"stream_bytes\": {},\n  \"stream_fnv1a64\": \"0x{:016x}\",\n  \"stream_sha256\": \"{}\",\n  \"nanoda_message\": \"{}\",\n  \"elapsed_ms\": {}\n}}\n",
        cfg.modules
            .iter()
            .map(|m| format!("\"{}\"", json_escape(m)))
            .collect::<Vec<_>>()
            .join(", "),
        cfg.strict_decl_axioms,
        total_lines,
        thm_rows,
        axiom_rows,
        total_bytes,
        fnv64,
        stream_sha256,
        json_escape(nan_out.trim()),
        elapsed_ms
    );

    if let Some(ref sum_path) = cfg.summary_out {
        let _ = write_atomic(sum_path, &summary_json);
    }

    println!(
        "[PASS] ACT-Omega 3-Axiom Nanoda Audit Verified | records={total_lines} | thms={thm_rows} | bytes={total_bytes} | fnv1a64=0x{fnv64:016x} | sha256={}.. | elapsed_ms={elapsed_ms}",
        &stream_sha256[..16]
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    match parse_args() {
        Ok(cfg) => run_pipeline(&cfg),
        Err(msg) if msg == "help requested" => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("[ERROR] {msg}");
            ExitCode::from(1)
        }
    }
}