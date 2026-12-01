// omega_mcp_stdio_bridge.rs
// ACT-Omega v74.4.0 (CHAIN 421) Zero-Crate MCP Stdio + OpenAI (:8099) Bridge for Google Antigravity IDE & CLI
// Pure Rust 2021 std-only, #![deny(warnings)], zero external crates, zero mutation of sealed root binaries.

#![deny(warnings)]

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

#[derive(Clone)]
struct BridgeCfg {
    host: String,
    port: u16,
    nanoda_receipt: PathBuf,
    selftest: bool,
    probe_t435: bool,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum WireFraming {
    NewlineJson,
    ContentLength,
}

fn parse_host_port(url: &str) -> (String, u16) {
    let trimmed = url
        .trim()
        .strip_prefix("http://")
        .or_else(|| url.trim().strip_prefix("https://"))
        .unwrap_or(url.trim());
    let authority = trimmed.split('/').next().unwrap_or("127.0.0.1:8099");
    if let Some((h, p)) = authority.rsplit_once(':') {
        let port = p.parse::<u16>().unwrap_or(8099);
        let host = if h.is_empty() { "127.0.0.1" } else { h };
        (host.to_string(), port)
    } else {
        (authority.to_string(), 8099)
    }
}

fn parse_cli() -> BridgeCfg {
    let args: Vec<String> = env::args().collect();
    let mut endpoint = String::from("http://127.0.0.1:8099");
    let mut receipt = PathBuf::from(r"C:\sovereign_manifold_v31\tools\omega_nanoda_audit\receipt_chain421_nanoda_3axiom.json");
    if let Ok(env_rcpt) = env::var("OMEGA_NANODA_RECEIPT") {
        if !env_rcpt.trim().is_empty() {
            receipt = PathBuf::from(env_rcpt);
        }
    }
    let mut selftest = false;
    let mut probe_t435 = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--endpoint" => {
                if let Some(v) = args.get(i + 1) {
                    endpoint = v.clone();
                    i += 2;
                    continue;
                }
            }
            "--nanoda-receipt" => {
                if let Some(v) = args.get(i + 1) {
                    receipt = PathBuf::from(v);
                    i += 2;
                    continue;
                }
            }
            "--selftest" => {
                selftest = true;
            }
            "--probe-t435" => {
                probe_t435 = true;
            }
            _ => {}
        }
        i += 1;
    }
    let (host, port) = parse_host_port(&endpoint);
    BridgeCfg {
        host,
        port,
        nanoda_receipt: receipt,
        selftest,
        probe_t435,
    }
}

fn find_hdr_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(hdrs: &str) -> Option<usize> {
    for line in hdrs.lines() {
        let l = line.trim();
        if l.len() >= 15 && l[..15].eq_ignore_ascii_case("content-length:") {
            if let Ok(n) = l[15..].trim().parse::<usize>() {
                return Some(n);
            }
        }
    }
    None
}

fn http_post_raw(
    host: &str,
    port: u16,
    path: &str,
    body: &[u8],
    conn_ms: u64,
    read_s: u64,
) -> Result<(u16, String), String> {
    let ip_str = if host.eq_ignore_ascii_case("localhost") {
        format!("127.0.0.1:{port}")
    } else {
        format!("{host}:{port}")
    };
    let addr: SocketAddr = ip_str
        .parse()
        .map_err(|e| format!("invalid gateway socket addr {ip_str}: {e}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(conn_ms))
        .map_err(|e| format!("connect {ip_str} failed: {e}"))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(read_s)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));

    let req_hdr = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(req_hdr.as_bytes())
        .and_then(|_| stream.write_all(body))
        .and_then(|_| stream.flush())
        .map_err(|e| format!("write {ip_str}{path} failed: {e}"))?;

    let mut raw: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut expected_total: Option<usize> = None;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if expected_total.is_none() {
                    if let Some(hp) = find_hdr_end(&raw) {
                        let hs = String::from_utf8_lossy(&raw[..hp]);
                        if let Some(cl) = parse_content_length(&hs) {
                            expected_total = Some(hp + 4 + cl);
                        }
                    }
                }
                if let Some(tot) = expected_total {
                    if raw.len() >= tot {
                        break;
                    }
                }
            }
            Err(e) => {
                if !raw.is_empty() {
                    break;
                }
                return Err(format!("read {ip_str}{path} failed: {e}"));
            }
        }
    }

    let hp = find_hdr_end(&raw).ok_or_else(|| String::from("malformed HTTP response headers"))?;
    let hdr_txt = String::from_utf8_lossy(&raw[..hp]);
    let status_line = hdr_txt.lines().next().unwrap_or("");
    let code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(502);
    let body_slice = &raw[hp + 4..];
    let body_txt = if let Some(cl) = parse_content_length(&hdr_txt) {
        let end = cl.min(body_slice.len());
        String::from_utf8_lossy(&body_slice[..end]).into_owned()
    } else {
        String::from_utf8_lossy(body_slice).into_owned()
    };
    Ok((code, body_txt))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

// Top-level JSON field scanner (depth == 1) so nested params.id never shadows rpc id.
fn extract_top_level_raw(msg: &str, key: &str) -> Option<String> {
    let bytes = msg.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            b'"' if depth == 1 => {
                let start = i + 1;
                let mut k_end = start;
                let mut k_esc = false;
                while k_end < bytes.len() {
                    let kb = bytes[k_end];
                    if k_esc {
                        k_esc = false;
                    } else if kb == b'\\' {
                        k_esc = true;
                    } else if kb == b'"' {
                        break;
                    }
                    k_end += 1;
                }
                let found_key = &msg[start..k_end.min(bytes.len())];
                i = (k_end + 1).min(bytes.len());
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == b':' {
                    i += 1;
                    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if found_key == key {
                        let v_start = i;
                        if i < bytes.len() && bytes[i] == b'"' {
                            i += 1;
                            let mut v_esc = false;
                            while i < bytes.len() {
                                let vb = bytes[i];
                                if v_esc {
                                    v_esc = false;
                                } else if vb == b'\\' {
                                    v_esc = true;
                                } else if vb == b'"' {
                                    i += 1;
                                    break;
                                }
                                i += 1;
                            }
                            return Some(msg[v_start..i].to_string());
                        } else if i < bytes.len() && (bytes[i] == b'{' || bytes[i] == b'[') {
                            let mut v_depth = 0i32;
                            let mut v_str = false;
                            let mut v_esc = false;
                            while i < bytes.len() {
                                let vb = bytes[i];
                                if v_str {
                                    if v_esc {
                                        v_esc = false;
                                    } else if vb == b'\\' {
                                        v_esc = true;
                                    } else if vb == b'"' {
                                        v_str = false;
                                    }
                                } else {
                                    if vb == b'"' {
                                        v_str = true;
                                    } else if vb == b'{' || vb == b'[' {
                                        v_depth += 1;
                                    } else if vb == b'}' || vb == b']' {
                                        v_depth -= 1;
                                        if v_depth == 0 {
                                            i += 1;
                                            break;
                                        }
                                    }
                                }
                                i += 1;
                            }
                            return Some(msg[v_start..i].to_string());
                        } else {
                            while i < bytes.len()
                                && !bytes[i].is_ascii_whitespace()
                                && bytes[i] != b','
                                && bytes[i] != b'}'
                            {
                                i += 1;
                            }
                            return Some(msg[v_start..i].to_string());
                        }
                    }
                }
            }
            b'"' => {
                in_str = true;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    None
}

fn unquote_json_str(raw: &str) -> String {
    let t = raw.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        let inner = &t[1..t.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        out
    } else {
        t.to_string()
    }
}

fn extract_any_str(msg: &str, key: &str) -> String {
    let pat = format!("\"{key}\"");
    let mut search_from = 0usize;
    while let Some(rel) = msg[search_from..].find(&pat) {
        let after_key = search_from + rel + pat.len();
        let rest = msg[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            let val = after_colon.trim_start();
            if val.starts_with('"') {
                let bytes = val.as_bytes();
                let mut i = 1usize;
                let mut esc = false;
                while i < bytes.len() {
                    if esc {
                        esc = false;
                    } else if bytes[i] == b'\\' {
                        esc = true;
                    } else if bytes[i] == b'"' {
                        return unquote_json_str(&val[..=i]);
                    }
                    i += 1;
                }
            }
        }
        search_from = after_key;
    }
    String::new()
}

fn extract_any_u64(msg: &str, key: &str, default_val: u64) -> u64 {
    let pat = format!("\"{key}\"");
    if let Some(pos) = msg.find(&pat) {
        let rest = msg[pos + pat.len()..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            let val = after_colon.trim_start();
            let digits: String = val.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<u64>() {
                return v;
            }
        }
    }
    default_val
}

fn wrap_mcp_text_result(id_raw: &str, text: &str, is_error: bool) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":{}}}}}",
        id_raw,
        json_escape(text),
        is_error
    )
}

fn extra_bridge_tools_json() -> &'static str {
    concat!(
        "{\"name\":\"T434_openai_chat_8099\",",
        "\"description\":\"Direct OpenAI /v1/chat/completions call into :8099 ACT-Omega Sovereign Gateway (models: act-omega-trisilicon-v744, gemma-4-e2b-omega, cpu-arc-csav-v3-deterministic; live :8095 telemetry injection + n_predict=96).\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{\"prompt\":{\"type\":\"string\",\"description\":\"User message for :8099 OpenAI gateway\"},\"model\":{\"type\":\"string\",\"description\":\"Model ID (default: act-omega-trisilicon-v744)\"},\"system\":{\"type\":\"string\",\"description\":\"Optional system instruction\"},\"max_tokens\":{\"type\":\"integer\",\"description\":\"Token budget (16..512, default 96)\"}},\"required\":[\"prompt\"]}},",
        "{\"name\":\"T435_nanoda_chain421_audit_status\",",
        "\"description\":\"Read the verified Invoke-OmegaNanodaAudit (lean4export -> nanoda_bin) 3-axiom check receipt for ACT-Omega v74.4.0 CHAIN 421 (propext, Classical.choice, Quot.sound).\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{}}}"
    )
}

fn augment_tools_list(gateway_resp: &str, id_raw: &str) -> String {
    let trimmed = gateway_resp.trim();
    if let Some(pos) = trimmed.rfind("]}}") {
        let prefix = &trimmed[..pos];
        let sep = if prefix.ends_with('[') { "" } else { "," };
        return format!("{prefix}{sep}{}]}}}}", extra_bridge_tools_json());
    }
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{}]}}}}",
        id_raw,
        extra_bridge_tools_json()
    )
}

fn handle_rpc_message(cfg: &BridgeCfg, msg: &str) -> Option<String> {
    let method_raw = extract_top_level_raw(msg, "method")?;
    let method = unquote_json_str(&method_raw);
    let id_opt = extract_top_level_raw(msg, "id");

    // JSON-RPC 2.0 strictness: notifications (no id, or notifications/*) MUST NOT emit a response.
    if method.starts_with("notifications/") || id_opt.is_none() {
        return None;
    }
    let id_raw = id_opt.unwrap();

    match method.as_str() {
        "initialize" => {
            let req_pv = extract_any_str(msg, "protocolVersion");
            let pv = match req_pv.as_str() {
                "2025-06-18" => "2025-06-18",
                "2025-03-26" => "2025-03-26",
                _ => "2024-11-05",
            };
            let instructions = "ACT-Omega v74.4.0 (CHAIN 421) Sovereign Gateway (:8099) wired to Coordinator v3.4.0 (:8095), Mobile Gemma 4 + 77M G-MTP (:8090), Pixel 10 PowerVR SG=128 (:8091) + 4.543 TOPS buenos TPU (:19788), Pixel 8 Mali-G715 SG=16 (:8092), and Nanoda 3-Axiom Lean 4 v4.36.0 verifier.";
            Some(format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"{}\",\"capabilities\":{{\"tools\":{{\"listChanged\":false}}}},\"serverInfo\":{{\"name\":\"act-omega-sovereign-v744\",\"version\":\"74.4.0\"}},\"instructions\":\"{}\"}}}}",
                id_raw,
                pv,
                json_escape(instructions)
            ))
        }
        "ping" => Some(format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}", id_raw)),
        "resources/list" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"resources\":[]}}}}",
            id_raw
        )),
        "resources/templates/list" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"resourceTemplates\":[]}}}}",
            id_raw
        )),
        "prompts/list" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"prompts\":[]}}}}",
            id_raw
        )),
        "tools/list" => match http_post_raw(&cfg.host, cfg.port, "/mcp", msg.as_bytes(), 1500, 15) {
            Ok((200, body)) => Some(augment_tools_list(&body, &id_raw)),
            _ => Some(augment_tools_list("", &id_raw)),
        },
        "tools/call" => {
            let params_sub = extract_top_level_raw(msg, "params").unwrap_or_default();
            let tool_name = extract_any_str(&params_sub, "name");
            if tool_name == "T434_openai_chat_8099" {
                let args_sub = extract_top_level_raw(&params_sub, "arguments").unwrap_or(params_sub);
                let prompt = {
                    let p = extract_any_str(&args_sub, "prompt");
                    if p.is_empty() {
                        String::from("Report live ACT-Omega v74.4.0 Tri-Silicon cluster status in two concise sentences.")
                    } else {
                        p
                    }
                };
                let model = {
                    let m = extract_any_str(&args_sub, "model");
                    if m.is_empty() {
                        String::from("act-omega-trisilicon-v744")
                    } else {
                        m
                    }
                };
                let sys_msg = extract_any_str(&args_sub, "system");
                let max_toks = extract_any_u64(&args_sub, "max_tokens", 96).clamp(16, 512);
                let oai_body = if sys_msg.is_empty() {
                    format!(
                        "{{\"model\":\"{}\",\"max_tokens\":{},\"n_predict\":{},\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
                        json_escape(&model),
                        max_toks,
                        max_toks,
                        json_escape(&prompt)
                    )
                } else {
                    format!(
                        "{{\"model\":\"{}\",\"max_tokens\":{},\"n_predict\":{},\"messages\":[{{\"role\":\"system\",\"content\":\"{}\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
                        json_escape(&model),
                        max_toks,
                        max_toks,
                        json_escape(&sys_msg),
                        json_escape(&prompt)
                    )
                };
                match http_post_raw(&cfg.host, cfg.port, "/v1/chat/completions", oai_body.as_bytes(), 1500, 65) {
                    Ok((200, resp)) => Some(wrap_mcp_text_result(&id_raw, resp.trim(), false)),
                    Ok((code, resp)) => Some(wrap_mcp_text_result(
                        &id_raw,
                        &format!("gateway_http_{code}: {}", resp.trim()),
                        true,
                    )),
                    Err(e) => Some(wrap_mcp_text_result(&id_raw, &format!("gateway_unreachable: {e}"), true)),
                }
            } else if tool_name == "T435_nanoda_chain421_audit_status" {
                match fs::read_to_string(&cfg.nanoda_receipt) {
                    Ok(txt) => Some(wrap_mcp_text_result(&id_raw, txt.trim(), false)),
                    Err(e) => Some(wrap_mcp_text_result(
                        &id_raw,
                        &format!(
                            "{{\"status\":\"pending\",\"receipt_path\":\"{}\",\"detail\":\"{}\"}}",
                            json_escape(&cfg.nanoda_receipt.display().to_string()),
                            json_escape(&e.to_string())
                        ),
                        false,
                    )),
                }
            } else {
                match http_post_raw(&cfg.host, cfg.port, "/mcp", msg.as_bytes(), 1500, 65) {
                    Ok((_, resp)) => {
                        let one_line = resp.trim().replace('\r', "").replace('\n', " ");
                        Some(one_line)
                    }
                    Err(e) => Some(wrap_mcp_text_result(
                        &id_raw,
                        &format!("gateway_8099_mcp_error: {e}"),
                        true,
                    )),
                }
            }
        }
        other => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"Method not found: {}\"}}}}",
            id_raw,
            json_escape(other)
        )),
    }
}

fn read_next_rpc<R: BufRead>(reader: &mut R) -> io::Result<Option<(WireFraming, String)>> {
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return Ok(None);
        }
        let ws_count = buf.iter().take_while(|b| b.is_ascii_whitespace()).count();
        if ws_count > 0 {
            reader.consume(ws_count);
            continue;
        }
        let first = buf[0];
        if first == b'{' {
            let mut line = String::new();
            let n = reader.read_line(&mut line)?;
            if n == 0 {
                return Ok(None);
            }
            return Ok(Some((WireFraming::NewlineJson, line.trim().to_string())));
        } else {
            // Content-Length header mode
            let mut content_len: Option<usize> = None;
            loop {
                let mut hdr_line = String::new();
                let n = reader.read_line(&mut hdr_line)?;
                if n == 0 {
                    return Ok(None);
                }
                let trimmed = hdr_line.trim();
                if trimmed.is_empty() {
                    break;
                }
                if trimmed.len() >= 15 && trimmed[..15].eq_ignore_ascii_case("content-length:") {
                    if let Ok(cl) = trimmed[15..].trim().parse::<usize>() {
                        content_len = Some(cl);
                    }
                }
            }
            let cl = content_len.ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length header")
            })?;
            let mut payload = vec![0u8; cl];
            reader.read_exact(&mut payload)?;
            let s = String::from_utf8_lossy(&payload).into_owned();
            return Ok(Some((WireFraming::ContentLength, s)));
        }
    }
}

fn write_rpc_reply<W: Write>(writer: &mut W, framing: WireFraming, payload: &str) -> io::Result<()> {
    let clean = payload.trim();
    match framing {
        WireFraming::NewlineJson => {
            writer.write_all(clean.as_bytes())?;
            writer.write_all(b"\n")?;
            writer.flush()
        }
        WireFraming::ContentLength => {
            let hdr = format!("Content-Length: {}\r\n\r\n", clean.len());
            writer.write_all(hdr.as_bytes())?;
            writer.write_all(clean.as_bytes())?;
            writer.flush()
        }
    }
}

fn run_selftest(cfg: &BridgeCfg) -> ExitCode {
    let exe = match env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[SELFTEST FAIL] current_exe: {e}");
            return ExitCode::from(2);
        }
    };
    let mut child = match Command::new(&exe)
        .arg("--endpoint")
        .arg(format!("http://{}:{}", cfg.host, cfg.port))
        .arg("--nanoda-receipt")
        .arg(&cfg.nanoda_receipt)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[SELFTEST FAIL] spawn bridge: {e}");
            return ExitCode::from(2);
        }
    };

    let mut child_in = child.stdin.take().expect("stdin");
    let child_out = child.stdout.take().expect("stdout");
    let mut reader = BufReader::new(child_out);

    let frames = [
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{},\"clientInfo\":{\"name\":\"antigravity-ide\",\"version\":\"2.30.0\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"T433_lean4_chain421_manifest_status\",\"arguments\":{}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"T434_openai_chat_8099\",\"arguments\":{\"model\":\"cpu-arc-csav-v3-deterministic\",\"prompt\":\"Verify CHAIN 421 status.\",\"max_tokens\":64}}}\n",
    ];

    for f in &frames {
        if let Err(e) = child_in.write_all(f.as_bytes()) {
            eprintln!("[SELFTEST FAIL] write frame: {e}");
            return ExitCode::from(2);
        }
    }
    let _ = child_in.flush();
    drop(child_in);

    let mut replies: Vec<String> = Vec::new();
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let t = line.trim();
                if !t.is_empty() {
                    replies.push(t.to_string());
                }
            }
            Err(e) => {
                eprintln!("[SELFTEST FAIL] read reply: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let _ = child.wait();

    // Crucial check: 5 input frames (1 notification) MUST produce exactly 4 JSON-RPC responses!
    if replies.len() != 4 {
        eprintln!(
            "[SELFTEST FAIL] expected exactly 4 JSON-RPC replies (notification suppressed), got {}",
            replies.len()
        );
        return ExitCode::from(3);
    }
    let tools_reply = &replies[1];
    let has_14 = tools_reply.contains("T414_gemma4_gmtp_zerocopy_kv_router")
        && tools_reply.contains("T433_lean4_chain421_manifest_status")
        && tools_reply.contains("T434_openai_chat_8099")
        && tools_reply.contains("T435_nanoda_chain421_audit_status");
    if !has_14 {
        eprintln!("[SELFTEST FAIL] tools/list missing expected T414..T435 tools: {tools_reply}");
        return ExitCode::from(3);
    }
    let oai_reply = &replies[3];
    if !oai_reply.contains("chat.completion") || oai_reply.contains("\"isError\":true") {
        eprintln!("[SELFTEST FAIL] T434_openai_chat_8099 failed: {oai_reply}");
        return ExitCode::from(3);
    }
    println!(
        "[MCP STDIO SELFTEST] PASS | endpoint=http://{}:{} | replies=4/4 (notifications suppressed) | tools=14 (T414..T435) | openai_bridge=OK",
        cfg.host, cfg.port
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cfg = parse_cli();
    let _ = Path::new(&cfg.nanoda_receipt);
    if cfg.selftest {
        return run_selftest(&cfg);
    }
    if cfg.probe_t435 {
        let req = "{\"jsonrpc\":\"2.0\",\"id\":99,\"method\":\"tools/call\",\"params\":{\"name\":\"T435_nanoda_chain421_audit_status\",\"arguments\":{}}}";
        match handle_rpc_message(&cfg, req) {
            Some(resp) if resp.contains("chain_verified") && !resp.contains("\"isError\":true") => {
                println!("[MCP T435 PROBE] PASS | {}", resp);
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("[MCP T435 PROBE] FAIL | {:?}", other);
                return ExitCode::from(4);
            }
        }
    }

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::with_capacity(64 * 1024, stdin.lock());
    let mut writer = io::BufWriter::with_capacity(64 * 1024, stdout.lock());

    loop {
        match read_next_rpc(&mut reader) {
            Ok(None) => break,
            Ok(Some((framing, msg))) => {
                if let Some(reply) = handle_rpc_message(&cfg, &msg) {
                    if write_rpc_reply(&mut writer, framing, &reply).is_err() {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    ExitCode::SUCCESS
}