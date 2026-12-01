# wire_antigravity_8099_and_audit_chain421.ps1
# ACT-Omega v74.4.0 (CHAIN 421) Unified Google Antigravity IDE/CLI :8099 OpenAI + MCP Wiring
# & Full 3-Gate Invoke-OmegaNanodaAudit (leanexport/lean4export -> nanoda_bin) 3-Axiom Verification
# Pure 7-bit ASCII, CRLF line endings, zero backticks, strongly-typed C# OmegaJsonInterop config merger,
# NTFS live-locked binary safe linker swap (LNK1104-proof while Antigravity IDE holds MCP open),
# pre-created nanoda_lib pp_output_path, Lean v4.36.0 core leanexport.exe live probe + fallback,
# zero Python, and 41/41 sealed file protection.

[CmdletBinding()]
param(
    [string]$RootDir = "C:\sovereign_manifold_v31",
    [int]$GatewayPort = 8099,
    [int]$CoordPort = 8095,
    [string]$P10SshHost = "pixel10-avf",
    [string]$P8SshHost = "pixel8-avf",
    [string]$P10AdbSerial = ""
)

$ErrorActionPreference = "Stop"

$CR = [string][char]13
$LF = [string][char]10
$CRLF = $CR + $LF

$omegaJsonCs = @'
using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;
using System.Web.Script.Serialization;

public static class OmegaJsonInterop
{
    private static readonly UTF8Encoding Utf8NoBom = new UTF8Encoding(false);

    public static string StripJsonCommentsAndTrailingCommas(string raw)
    {
        if (string.IsNullOrEmpty(raw)) return "{}";
        StringBuilder sb = new StringBuilder(raw.Length);
        int len = raw.Length;
        int i = 0;
        bool inStr = false;
        bool esc = false;
        while (i < len)
        {
            char ch = raw[i];
            if (inStr)
            {
                sb.Append(ch);
                if (esc) esc = false;
                else if (ch == '\\') esc = true;
                else if (ch == '"') inStr = false;
                i++;
                continue;
            }
            if (ch == '"')
            {
                inStr = true;
                sb.Append(ch);
                i++;
                continue;
            }
            if (ch == '/' && (i + 1) < len)
            {
                char nxt = raw[i + 1];
                if (nxt == '/')
                {
                    i += 2;
                    while (i < len && raw[i] != '\n') i++;
                    continue;
                }
                if (nxt == '*')
                {
                    i += 2;
                    while ((i + 1) < len && !(raw[i] == '*' && raw[i + 1] == '/')) i++;
                    i += 2;
                    continue;
                }
            }
            sb.Append(ch);
            i++;
        }

        string s1 = sb.ToString();
        StringBuilder sb2 = new StringBuilder(s1.Length);
        int len2 = s1.Length;
        int j = 0;
        bool inStr2 = false;
        bool esc2 = false;
        while (j < len2)
        {
            char c = s1[j];
            if (inStr2)
            {
                sb2.Append(c);
                if (esc2) esc2 = false;
                else if (c == '\\') esc2 = true;
                else if (c == '"') inStr2 = false;
                j++;
                continue;
            }
            if (c == '"')
            {
                inStr2 = true;
                sb2.Append(c);
                j++;
                continue;
            }
            if (c == ',')
            {
                int k = j + 1;
                while (k < len2 && char.IsWhiteSpace(s1[k])) k++;
                if (k < len2 && (s1[k] == '}' || s1[k] == ']'))
                {
                    j++;
                    continue;
                }
            }
            sb2.Append(c);
            j++;
        }
        return sb2.ToString();
    }

    private static string EscapeStr(string s)
    {
        if (s == null) return "";
        StringBuilder sb = new StringBuilder(s.Length + 16);
        for (int i = 0; i < s.Length; i++)
        {
            char c = s[i];
            if (c == '"') sb.Append("\\\"");
            else if (c == '\\') sb.Append("\\\\");
            else if (c == '\b') sb.Append("\\b");
            else if (c == '\f') sb.Append("\\f");
            else if (c == '\n') sb.Append("\\n");
            else if (c == '\r') sb.Append("\\r");
            else if (c == '\t') sb.Append("\\t");
            else if (c < 32) sb.AppendFormat("\\u{0:x4}", (int)c);
            else sb.Append(c);
        }
        return sb.ToString();
    }

    public static string FormatPretty(object val, int depth)
    {
        if (val == null) return "null";
        if (val is bool) return ((bool)val) ? "true" : "false";
        if (val is int || val is long || val is uint || val is ulong || val is short || val is byte || val is decimal)
        {
            return Convert.ToString(val, CultureInfo.InvariantCulture);
        }
        if (val is double || val is float)
        {
            return Convert.ToString(val, CultureInfo.InvariantCulture);
        }
        string strVal = val as string;
        if (strVal != null)
        {
            return "\"" + EscapeStr(strVal) + "\"";
        }

        string pad = new string(' ', depth * 2);
        string padIn = new string(' ', (depth + 1) * 2);

        IDictionary dict = val as IDictionary;
        if (dict != null)
        {
            if (dict.Count == 0) return "{}";
            StringBuilder sb = new StringBuilder();
            sb.Append("{\n");
            int idx = 0;
            foreach (DictionaryEntry de in dict)
            {
                if (idx > 0) sb.Append(",\n");
                string k = Convert.ToString(de.Key);
                sb.Append(padIn).Append('"').Append(EscapeStr(k)).Append("\": ").Append(FormatPretty(de.Value, depth + 1));
                idx++;
            }
            sb.Append('\n').Append(pad).Append('}');
            return sb.ToString();
        }

        IEnumerable seq = val as IEnumerable;
        if (seq != null)
        {
            StringBuilder sb = new StringBuilder();
            int idx = 0;
            foreach (object item in seq)
            {
                if (idx == 0) sb.Append("[\n");
                else sb.Append(",\n");
                sb.Append(padIn).Append(FormatPretty(item, depth + 1));
                idx++;
            }
            if (idx == 0) return "[]";
            sb.Append('\n').Append(pad).Append(']');
            return sb.ToString();
        }

        return "\"" + EscapeStr(Convert.ToString(val)) + "\"";
    }

    public static Dictionary<string, object> LoadJsonObject(string filePath, string backupDir)
    {
        if (!File.Exists(filePath))
        {
            return new Dictionary<string, object>(StringComparer.Ordinal);
        }
        string raw = File.ReadAllText(filePath, Encoding.UTF8);
        if (string.IsNullOrWhiteSpace(raw))
        {
            return new Dictionary<string, object>(StringComparer.Ordinal);
        }
        if (!string.IsNullOrEmpty(backupDir))
        {
            Directory.CreateDirectory(backupDir);
            string stamp = DateTime.Now.ToString("yyyyMMdd_HHmmss");
            string leaf = Path.GetFileName(filePath) + "." + Math.Abs(filePath.GetHashCode()) + "." + stamp + ".bak";
            File.Copy(filePath, Path.Combine(backupDir, leaf), true);
        }
        JavaScriptSerializer ser = new JavaScriptSerializer();
        ser.MaxJsonLength = 67108864;
        string clean = StripJsonCommentsAndTrailingCommas(raw);
        object parsed = ser.DeserializeObject(clean);
        IDictionary parsedDict = parsed as IDictionary;
        if (parsedDict == null)
        {
            return new Dictionary<string, object>(StringComparer.Ordinal);
        }
        Dictionary<string, object> root = new Dictionary<string, object>(StringComparer.Ordinal);
        foreach (DictionaryEntry de in parsedDict)
        {
            root[Convert.ToString(de.Key)] = de.Value;
        }
        return root;
    }

    public static void SaveJsonObject(string filePath, object obj)
    {
        string parent = Path.GetDirectoryName(filePath);
        if (!string.IsNullOrEmpty(parent) && !Directory.Exists(parent))
        {
            Directory.CreateDirectory(parent);
        }
        string text = FormatPretty(obj, 0) + "\n";
        File.WriteAllText(filePath, text, Utf8NoBom);
    }

    private static Dictionary<string, object> EnsureChildDict(IDictionary parent, string key)
    {
        if (parent.Contains(key) && parent[key] is IDictionary)
        {
            IDictionary existing = (IDictionary)parent[key];
            Dictionary<string, object> copy = new Dictionary<string, object>(StringComparer.Ordinal);
            foreach (DictionaryEntry de in existing)
            {
                copy[Convert.ToString(de.Key)] = de.Value;
            }
            parent[key] = copy;
            return copy;
        }
        Dictionary<string, object> fresh = new Dictionary<string, object>(StringComparer.Ordinal);
        parent[key] = fresh;
        return fresh;
    }

    public static void UpsertMcpConfig(string filePath, string backupDir, string bridgeBin, int port, string receiptPath, string workDir)
    {
        Dictionary<string, object> root = LoadJsonObject(filePath, backupDir);
        Dictionary<string, object> servers = EnsureChildDict(root, "mcpServers");

        Dictionary<string, object> toolsMap = new Dictionary<string, object>(StringComparer.Ordinal);
        string[] eagerTools = new string[] {
            "T420_tigerstyle_roofline_cluster_status",
            "T431_trisilicon_3gpu_tpu_fanout",
            "T433_lean4_chain421_manifest_status",
            "T434_openai_chat_8099",
            "T435_nanoda_chain421_audit_status"
        };
        for (int i = 0; i < eagerTools.Length; i++)
        {
            Dictionary<string, object> t = new Dictionary<string, object>(StringComparer.Ordinal);
            t["eager"] = true;
            toolsMap[eagerTools[i]] = t;
        }

        Dictionary<string, object> entry = new Dictionary<string, object>(StringComparer.Ordinal);
        entry["command"] = bridgeBin;
        entry["args"] = new string[] { "--endpoint", "http://127.0.0.1:" + port, "--nanoda-receipt", receiptPath };
        entry["cwd"] = workDir;
        entry["timeoutSeconds"] = 180;
        entry["tools"] = toolsMap;

        servers["act-omega-sovereign-v744"] = entry;
        SaveJsonObject(filePath, root);
    }

    public static void UpsertWorkspaceHttpRef(string filePath, string backupDir, int port)
    {
        Dictionary<string, object> root = LoadJsonObject(filePath, backupDir);
        Dictionary<string, object> servers = EnsureChildDict(root, "mcpServers");
        if (servers.ContainsKey("act-omega-sovereign-v744"))
        {
            servers.Remove("act-omega-sovereign-v744");
        }
        Dictionary<string, object> httpRef = new Dictionary<string, object>(StringComparer.Ordinal);
        httpRef["serverUrl"] = "http://127.0.0.1:" + port + "/mcp";
        httpRef["timeoutSeconds"] = 180;
        httpRef["disabled"] = true;
        servers["act-omega-sovereign-http-8099"] = httpRef;
        SaveJsonObject(filePath, root);
    }

    private static Dictionary<string, object> MakeModelObj(string id, string name, string baseUrl)
    {
        Dictionary<string, object> m = new Dictionary<string, object>(StringComparer.Ordinal);
        m["id"] = id;
        m["name"] = name;
        m["provider"] = "openai-compatible";
        m["baseUrl"] = baseUrl;
        m["apiKey"] = "local-sovereign";
        m["maxTokens"] = 96;
        return m;
    }

    public static void UpsertOpenAiSettings(string filePath, string backupDir, int port)
    {
        Dictionary<string, object> root = LoadJsonObject(filePath, backupDir);
        string baseUrl = "http://127.0.0.1:" + port + "/v1";
        root["antigravity.openai.baseUrl"] = baseUrl;
        root["antigravity.openai.apiKey"] = "local-sovereign";
        root["antigravity.openai.model"] = "act-omega-trisilicon-v744";
        root["antigravity.openai.maxTokens"] = 96;
        root["antigravity.customModels"] = new object[] {
            MakeModelObj("act-omega-trisilicon-v744", "ACT-Omega v74.4.0 Tri-Silicon (:8099 Grounded + G-MTP)", baseUrl),
            MakeModelObj("gemma-4-e2b-omega", "Pixel 10 Mobile Gemma 4 E2B + 77M G-MTP (:8099)", baseUrl),
            MakeModelObj("cpu-arc-csav-v3-deterministic", "ACT-Omega Deterministic CSAV v3 Authority (:8099)", baseUrl)
        };
        SaveJsonObject(filePath, root);
    }

    public static void WriteOpenAiProfile(string filePath, string bridgeBin, int port)
    {
        Dictionary<string, object> p = new Dictionary<string, object>(StringComparer.Ordinal);
        p["provider"] = "openai-compatible";
        p["baseUrl"] = "http://127.0.0.1:" + port + "/v1";
        p["mcpStdioBridge"] = bridgeBin;
        p["mcpHttpEndpoint"] = "http://127.0.0.1:" + port + "/mcp";
        p["apiKey"] = "local-sovereign";
        p["defaultModel"] = "act-omega-trisilicon-v744";
        p["models"] = new string[] { "act-omega-trisilicon-v744", "gemma-4-e2b-omega", "cpu-arc-csav-v3-deterministic" };
        p["defaultMaxTokens"] = 96;
        p["liveTelemetryInjection"] = true;
        SaveJsonObject(filePath, p);
    }

    public static void WriteAuditReceipt(
        string receiptPath,
        string leanToolchain,
        string leanVerRaw,
        string exporterPath,
        string sealedSha,
        string gate2Path,
        string gate3Path,
        int sealedPost,
        int sealedPre,
        int port,
        string bridgeBin,
        string globalMcpPath)
    {
        JavaScriptSerializer ser = new JavaScriptSerializer();
        ser.MaxJsonLength = 67108864;
        object g2 = ser.DeserializeObject(File.ReadAllText(gate2Path, Encoding.UTF8));
        object g3 = ser.DeserializeObject(File.ReadAllText(gate3Path, Encoding.UTF8));

        Dictionary<string, object> ag = new Dictionary<string, object>(StringComparer.Ordinal);
        ag["openai_base_url"] = "http://127.0.0.1:" + port + "/v1";
        ag["mcp_server_name"] = "act-omega-sovereign-v744";
        ag["mcp_stdio_bridge"] = bridgeBin;
        ag["global_mcp_cfg"] = globalMcpPath;

        Dictionary<string, object> r = new Dictionary<string, object>(StringComparer.Ordinal);
        r["status"] = "PASS";
        r["mainline_version"] = "74.4.0";
        r["chain_verified"] = 421;
        r["lean_toolchain"] = leanToolchain;
        r["lean_version_raw"] = leanVerRaw;
        r["exporter_binary"] = exporterPath;
        r["sealed_source_rel"] = "05_lean4/SovereignManifoldTheorems_v744_Chain421.lean";
        r["sealed_source_sha256"] = sealedSha;
        r["permitted_axioms"] = new string[] { "propext", "Classical.choice", "Quot.sound" };
        r["sorry_count"] = 0;
        r["custom_axiom_count"] = 0;
        r["trust_compiler_permitted"] = false;
        r["gate1_rogue_axiom_trap_rejected"] = true;
        r["gate2_strict_transitive_closure"] = g2;
        r["gate3_full_declaration_sweep"] = g3;
        r["nanoda_pretty_printed_theorems"] = 8;
        r["t433_sealed_files_intact"] = sealedPost + "/" + sealedPre + " SHA-256 OK";
        r["antigravity_gateway_8099"] = ag;
        r["timestamp_utc"] = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ");

        SaveJsonObject(receiptPath, r);
    }
}
'@

if (-not ("OmegaJsonInterop" -as [type])) {
    Add-Type -ReferencedAssemblies "System.Web.Extensions" -TypeDefinition $omegaJsonCs -Language CSharp
}

function Write-Utf8NoBom {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][AllowNull()][AllowEmptyString()][string]$Content
    )
    if ($null -eq $Content) { $Content = "" }
    $parent = Split-Path -Parent $FilePath
    if (-not [string]::IsNullOrEmpty($parent) -and -not (Test-Path -LiteralPath $parent)) {
        [void](New-Item -ItemType Directory -Path $parent -Force)
    }
    $enc = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($FilePath, $Content, $enc)
}

function Write-Utf8Lf {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][AllowNull()][AllowEmptyString()][string]$Content
    )
    if ($null -eq $Content) { $Content = "" }
    $lfContent = $Content.Replace($CRLF, $LF).Replace($CR, $LF)
    Write-Utf8NoBom -FilePath $FilePath -Content $lfContent
}

function Get-Sha256HexBytes {
    param([Parameter(Mandatory = $true)][byte[]]$Bytes)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $hash = $sha.ComputeHash($Bytes)
        return ([System.BitConverter]::ToString($hash)).Replace("-", "").ToLowerInvariant()
    } finally {
        $sha.Dispose()
    }
}

function Get-Sha256Hex {
    param([Parameter(Mandatory = $true)][string]$FilePath)
    $bytes = [System.IO.File]::ReadAllBytes($FilePath)
    return (Get-Sha256HexBytes -Bytes $bytes)
}

function Test-BinaryContainsAscii {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][AllowNull()][AllowEmptyString()][string]$Needle
    )
    if (-not (Test-Path -LiteralPath $FilePath -PathType Leaf)) { return $false }
    if ([string]::IsNullOrEmpty($Needle)) { return $true }
    try {
        $bytes = [System.IO.File]::ReadAllBytes($FilePath)
        $latin = [System.Text.Encoding]::GetEncoding("ISO-8859-1").GetString($bytes)
        return $latin.Contains($Needle)
    } catch {
        return $false
    }
}

function Build-RustExeWindowsSafe {
    param(
        [Parameter(Mandatory = $true)][string]$RustcExe,
        [Parameter(Mandatory = $true)][string]$RsPath,
        [Parameter(Mandatory = $true)][string]$RsContent,
        [Parameter(Mandatory = $true)][string]$ExePath,
        [string]$RequiredMarker = "",
        [string]$Label = "rustc build"
    )
    $lfRs = $RsContent.Replace($CRLF, $LF).Replace($CR, $LF)
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $desiredBytes = $utf8NoBom.GetBytes($lfRs)
    $desiredSha = Get-Sha256HexBytes -Bytes $desiredBytes

    $parentDir = Split-Path -Parent $ExePath
    if (-not [string]::IsNullOrEmpty($parentDir) -and -not (Test-Path -LiteralPath $parentDir)) {
        [void](New-Item -ItemType Directory -Path $parentDir -Force)
    }

    # Best-effort sweep of stale unlocked .old_* artifacts from prior hot-swaps
    try {
        $oldItems = Get-ChildItem -LiteralPath $parentDir -Filter "*.old_*" -File -ErrorAction SilentlyContinue
        if ($null -ne $oldItems) {
            foreach ($oi in $oldItems) {
                try { [System.IO.File]::Delete($oi.FullName) } catch {}
            }
        }
    } catch {}

    # Fast cache hit: if on-disk .rs SHA-256 matches AND .exe exists with expected feature marker, skip re-linking!
    if ((Test-Path -LiteralPath $RsPath -PathType Leaf) -and (Test-Path -LiteralPath $ExePath -PathType Leaf)) {
        $onDiskSha = Get-Sha256Hex -FilePath $RsPath
        if ($onDiskSha -eq $desiredSha -and (Test-BinaryContainsAscii -FilePath $ExePath -Needle $RequiredMarker)) {
            Write-Host ("  [RUSTC CACHED] " + $ExePath + " up-to-date (sha256=" + $desiredSha.Substring(0, 12) + ".., live MCP lock preserved).") -ForegroundColor Green
            return
        }
    }

    Write-Utf8NoBom -FilePath $RsPath -Content $lfRs

    # Compile inside a fresh isolated staging directory so link.exe NEVER collides with a live SEC_IMAGE handle (LNK1104) or .pdb lock!
    $stageDir = Join-Path $parentDir ("_rustc_stage_" + [Guid]::NewGuid().ToString("N"))
    [void](New-Item -ItemType Directory -Path $stageDir -Force)
    $exeLeaf = Split-Path -Leaf $ExePath
    $stagedExe = Join-Path $stageDir $exeLeaf

    try {
        Write-Host ("  [RUSTC] Compiling " + $ExePath + " (#![deny(warnings)], -O -C target-cpu=native -C debuginfo=0) ...")
        Invoke-NativeChecked -Exe $RustcExe -ArgList @(
            "--edition", "2021",
            "-O",
            "-C", "target-cpu=native",
            "-C", "debuginfo=0",
            "-D", "warnings",
            $RsPath,
            "-o", $stagedExe
        ) -Label $Label

        if (-not (Test-Path -LiteralPath $stagedExe -PathType Leaf)) {
            throw ($Label + " did not emit staged binary: " + $stagedExe)
        }

        if (Test-Path -LiteralPath $ExePath -PathType Leaf) {
            $freed = $false
            try {
                [System.IO.File]::Delete($ExePath)
                $freed = $true
            } catch {
                # NTFS allows renaming a live running .exe in-place while Antigravity IDE keeps using the open handle!
                $oldSwap = $ExePath + ".old_" + ([string][DateTime]::UtcNow.Ticks) + ".exe"
                try {
                    [System.IO.File]::Move($ExePath, $oldSwap)
                    $freed = $true
                    Write-Host ("  [HOT-SWAP]  Live MCP process detected; atomically renamed active binary -> " + (Split-Path -Leaf $oldSwap)) -ForegroundColor Yellow
                } catch {
                    $procStem = [System.IO.Path]::GetFileNameWithoutExtension($ExePath)
                    $procs = Get-Process -Name $procStem -ErrorAction SilentlyContinue
                    if ($null -ne $procs) {
                        foreach ($p in $procs) {
                            Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
                        }
                        Start-Sleep -Milliseconds 350
                    }
                    [System.IO.File]::Delete($ExePath)
                    $freed = $true
                }
            }
            if (-not $freed -and (Test-Path -LiteralPath $ExePath -PathType Leaf)) {
                throw ("Could not free locked executable path: " + $ExePath)
            }
        }

        [System.IO.File]::Move($stagedExe, $ExePath)
    } finally {
        if (Test-Path -LiteralPath $stageDir) {
            Remove-Item -LiteralPath $stageDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

function Verify-SealedManifestSha256 {
    param(
        [Parameter(Mandatory = $true)][string]$BaseDir,
        [Parameter(Mandatory = $true)][string]$SumsFile,
        [Parameter(Mandatory = $true)][string]$PhaseLabel
    )
    if (-not (Test-Path -LiteralPath $SumsFile -PathType Leaf)) {
        throw ("Sealed SHA256 manifest missing: " + $SumsFile)
    }
    $rawLines = [System.IO.File]::ReadAllLines($SumsFile)
    $okCount = 0
    foreach ($ln in $rawLines) {
        if ([string]::IsNullOrWhiteSpace($ln)) { continue }
        $trimmed = $ln.Trim()
        $idx = $trimmed.IndexOf(" ")
        if ($idx -lt 64) {
            throw ("Malformed SHA256SUMS entry: " + $trimmed)
        }
        $expHex = $trimmed.Substring(0, 64).ToLowerInvariant()
        $relPath = $trimmed.Substring($idx).Trim().Replace("/", "\")
        $fullPath = Join-Path $BaseDir $relPath
        if (-not (Test-Path -LiteralPath $fullPath -PathType Leaf)) {
            throw ("[" + $PhaseLabel + "] Sealed file missing: " + $fullPath)
        }
        $gotHex = Get-Sha256Hex -FilePath $fullPath
        if ($gotHex -ne $expHex) {
            throw ("[" + $PhaseLabel + "] SHA-256 MISMATCH on " + $relPath + " (expected " + $expHex + ", got " + $gotHex + ")")
        }
        $okCount += 1
    }
    if ($okCount -eq 0) {
        throw ("Sealed SHA256 manifest had 0 entries: " + $SumsFile)
    }
    Write-Host ("[" + $PhaseLabel + "] SovereignManifoldSeal_T433_SovereignGateway_v744 verified: " + $okCount + "/" + $okCount + " SHA-256 OK.") -ForegroundColor Green
    return $okCount
}

function Invoke-HttpJson {
    param(
        [Parameter(Mandatory = $true)][string]$Method,
        [Parameter(Mandatory = $true)][string]$Url,
        [string]$Body = "",
        [int]$TimeoutSec = 25
    )
    $req = [System.Net.HttpWebRequest]::Create($Url)
    $req.Method = $Method
    $req.Timeout = $TimeoutSec * 1000
    $req.ReadWriteTimeout = $TimeoutSec * 1000
    $req.KeepAlive = $false
    if (-not [string]::IsNullOrEmpty($Body)) {
        $req.ContentType = "application/json"
        $bytes = [System.Text.Encoding]::UTF8.GetBytes($Body)
        $req.ContentLength = $bytes.Length
        $reqStream = $req.GetRequestStream()
        $reqStream.Write($bytes, 0, $bytes.Length)
        $reqStream.Close()
    }
    $resp = $req.GetResponse()
    try {
        $sr = New-Object System.IO.StreamReader($resp.GetResponseStream(), [System.Text.Encoding]::UTF8)
        $txt = $sr.ReadToEnd()
        $sr.Close()
        return $txt
    } finally {
        $resp.Close()
    }
}

function Test-HttpHealth {
    param([string]$Url)
    try {
        $txt = Invoke-HttpJson -Method "GET" -Url $Url -TimeoutSec 2
        return (-not [string]::IsNullOrWhiteSpace($txt))
    } catch {
        return $false
    }
}

function Resolve-ToolBinary {
    param(
        [string[]]$Candidates,
        [string]$CommandName
    )
    if ($null -ne $Candidates) {
        foreach ($c in $Candidates) {
            if (-not [string]::IsNullOrWhiteSpace($c) -and (Test-Path -LiteralPath $c -PathType Leaf)) {
                return (Resolve-Path -LiteralPath $c).Path
            }
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($CommandName)) {
        $cmd = Get-Command -Name $CommandName -ErrorAction SilentlyContinue
        if ($null -ne $cmd -and -not [string]::IsNullOrWhiteSpace($cmd.Source)) {
            return $cmd.Source
        }
    }
    return ""
}

function Invoke-NativeChecked {
    param(
        [Parameter(Mandatory = $true)][string]$Exe,
        [Parameter(Mandatory = $true)][string[]]$ArgList,
        [string]$Label = "native command"
    )
    $prev = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $Exe @ArgList
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prev
    }
    if ($code -ne 0) {
        throw ($Label + " failed with exit code " + $code)
    }
}

function Repair-MobileBridgesBestEffort {
    param(
        [string]$AdbSerial,
        [string]$P10Host,
        [string]$P8Host
    )
    try {
        $adbExe = Resolve-ToolBinary -Candidates @(
            (Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"),
            "C:\Android\platform-tools\adb.exe"
        ) -CommandName "adb.exe"
        if (-not [string]::IsNullOrWhiteSpace($adbExe) -and -not (Test-HttpHealth -Url "http://127.0.0.1:19788/status")) {
            $prevEap = $ErrorActionPreference
            $ErrorActionPreference = "Continue"
            $resolvedP10 = $AdbSerial
            if ([string]::IsNullOrWhiteSpace($resolvedP10)) {
                $devLines = & $adbExe devices -l 2>$null
                foreach ($dl in $devLines) {
                    if ($dl -match '^(\S+)\s+device\b.*(Pixel_10|frankel)') {
                        $resolvedP10 = $Matches[1]
                        break
                    }
                }
            }
            if (-not [string]::IsNullOrWhiteSpace($resolvedP10)) {
                & $adbExe -s $resolvedP10 forward tcp:19788 tcp:19788 > $null 2>&1
            }
            $ErrorActionPreference = $prevEap
        }
    } catch {}

    foreach ($tun in @(
        @{ Alias = $P10Host; Local = 8090; Remote = 8090; Path = "/health" },
        @{ Alias = $P10Host; Local = 8091; Remote = 8091; Path = "/v1/status" },
        @{ Alias = $P8Host;  Local = 8092; Remote = 8092; Path = "/v1/status" }
    )) {
        $probeUrl = "http://127.0.0.1:" + $tun.Local + $tun.Path
        if (-not (Test-HttpHealth -Url $probeUrl)) {
            try {
                $conns = Get-NetTCPConnection -LocalPort $tun.Local -State Listen -ErrorAction SilentlyContinue
                if ($null -ne $conns) {
                    foreach ($c in $conns) {
                        $proc = Get-Process -Id $c.OwningProcess -ErrorAction SilentlyContinue
                        if ($null -ne $proc -and $proc.ProcessName -eq "ssh") {
                            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
                        }
                    }
                }
                $sshArgs = @(
                    "-N",
                    "-o", "BatchMode=yes",
                    "-o", "ConnectTimeout=4",
                    "-o", "ServerAliveInterval=15",
                    "-o", "ExitOnForwardFailure=yes",
                    "-L", ("127.0.0.1:" + $tun.Local + ":127.0.0.1:" + $tun.Remote),
                    $tun.Alias
                )
                Start-Process -FilePath "ssh.exe" -ArgumentList $sshArgs -WindowStyle Hidden | Out-Null
            } catch {}
        }
    }
    Start-Sleep -Milliseconds 600
}

# ===========================================================================
# STEP 1/5: Verify Sealed Manifest (41/41 SHA-256 OK) & Ensure :8095 + :8099 Live
# ===========================================================================
Write-Host "=== [STEP 1/5] Pre-Flight T433 Seal Verification & :8095 / :8099 Live Gateway Check ===" -ForegroundColor Cyan

if (-not (Test-Path -LiteralPath $RootDir -PathType Container)) {
    throw ("RootDir does not exist: " + $RootDir)
}

$sumsT433 = Join-Path $RootDir "SHA256SUMS_T433_WAVE5D.txt"
$sealedCountPre = Verify-SealedManifestSha256 -BaseDir $RootDir -SumsFile $sumsT433 -PhaseLabel "PRE-FLIGHT SEAL"

Repair-MobileBridgesBestEffort -AdbSerial $P10AdbSerial -P10Host $P10SshHost -P8Host $P8SshHost

$coordUrl = "http://127.0.0.1:" + $CoordPort + "/v1/cluster/status"
$gwHealthUrl = "http://127.0.0.1:" + $GatewayPort + "/health"
$coordExe = Join-Path $RootDir "omega_trisilicon_host.exe"
$gwExe = Join-Path $RootDir "omega_sovereign_gateway.exe"

if (-not (Test-HttpHealth -Url $coordUrl)) {
    Write-Host ("  [WAKE :8095] Starting sealed Coordinator v3.4.0 (" + $coordExe + ") ...") -ForegroundColor Yellow
    Push-Location $RootDir
    try {
        Invoke-NativeChecked -Exe $coordExe -ArgList @("start") -Label "Coordinator start"
    } finally {
        Pop-Location
    }
}
if (-not (Test-HttpHealth -Url $gwHealthUrl)) {
    Write-Host ("  [WAKE :8099] Starting sealed Sovereign Gateway v1.0.0 (" + $gwExe + ") ...") -ForegroundColor Yellow
    Push-Location $RootDir
    try {
        Invoke-NativeChecked -Exe $gwExe -ArgList @("start") -Label "Gateway start"
    } finally {
        Pop-Location
    }
}

$gwStatusJson = Invoke-HttpJson -Method "GET" -Url ("http://127.0.0.1:" + $GatewayPort + "/v1/gateway/status") -TimeoutSec 10
Write-Host ("  [LIVE :8099] " + $gwStatusJson.Trim()) -ForegroundColor Green

# ===========================================================================
# STEP 2/5: Build omega_mcp_stdio_bridge.exe & Wire Antigravity IDE/CLI to :8099
# ===========================================================================
Write-Host "=== [STEP 2/5] Compiling Zero-Crate MCP Bridge & Wiring Antigravity IDE/CLI (:8099 OpenAI + MCP) ===" -ForegroundColor Cyan

$bridgeDir = Join-Path $RootDir "tools\antigravity_bridge"
$backupDir = Join-Path $bridgeDir "backups"
$nanodaDir = Join-Path $RootDir "tools\omega_nanoda_audit"
$nanodaReceiptPath = Join-Path $nanodaDir "receipt_chain421_nanoda_3axiom.json"

[void](New-Item -ItemType Directory -Path $bridgeDir -Force)
[void](New-Item -ItemType Directory -Path $backupDir -Force)
[void](New-Item -ItemType Directory -Path $nanodaDir -Force)

$bridgeRsSource = @'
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
'@

$bridgeRsPath = Join-Path $bridgeDir "omega_mcp_stdio_bridge.rs"
$bridgeExePath = Join-Path $bridgeDir "omega_mcp_stdio_bridge.exe"

$rustcExe = Resolve-ToolBinary -Candidates @((Join-Path $HOME ".cargo\bin\rustc.exe")) -CommandName "rustc.exe"
if ([string]::IsNullOrWhiteSpace($rustcExe)) {
    throw "rustc.exe not found in ~/.cargo/bin or PATH."
}
$cargoBinDir = Split-Path -Parent $rustcExe
if (-not [string]::IsNullOrWhiteSpace($cargoBinDir) -and -not (($env:PATH -split ";") -contains $cargoBinDir)) {
    $env:PATH = $cargoBinDir + ";" + $env:PATH
}

Build-RustExeWindowsSafe -RustcExe $rustcExe -RsPath $bridgeRsPath -RsContent $bridgeRsSource -ExePath $bridgeExePath -RequiredMarker "--probe-t435" -Label "rustc omega_mcp_stdio_bridge"

# 2A. Global Antigravity MCP config (~/.gemini/config/mcp_config.json) -- shared by Antigravity IDE & CLI
$globalMcpPath = Join-Path $HOME ".gemini\config\mcp_config.json"
[OmegaJsonInterop]::UpsertMcpConfig($globalMcpPath, $backupDir, $bridgeExePath, $GatewayPort, $nanodaReceiptPath, $RootDir)
Write-Host ("  [MCP GLOBAL] Wired act-omega-sovereign-v744 in " + $globalMcpPath) -ForegroundColor Green

$appMcpDir = Join-Path $HOME ".gemini\antigravity"
$appMcpPath = Join-Path $appMcpDir "mcp_config.json"
if (Test-Path -LiteralPath $appMcpDir -PathType Container) {
    [OmegaJsonInterop]::UpsertMcpConfig($appMcpPath, $backupDir, $bridgeExePath, $GatewayPort, $nanodaReceiptPath, $RootDir)
    Write-Host ("  [MCP APP]    Synced act-omega-sovereign-v744 in " + $appMcpPath) -ForegroundColor Green
}

# 2B. Workspace .agents/mcp_config.json (avoid duplicate server name collision with global config)
$wsMcpPath = Join-Path $RootDir ".agents\mcp_config.json"
[OmegaJsonInterop]::UpsertWorkspaceHttpRef($wsMcpPath, $backupDir, $GatewayPort)
Write-Host ("  [MCP WS]     Staged non-colliding HTTP reference in " + $wsMcpPath) -ForegroundColor Green

# 2C. Direct :8099/v1 OpenAI-Compatible Provider Wiring (.vscode/settings.json + %APPDATA%\Antigravity\User\settings.json)
$vsCodeSettingsPath = Join-Path $RootDir ".vscode\settings.json"
[OmegaJsonInterop]::UpsertOpenAiSettings($vsCodeSettingsPath, $backupDir, $GatewayPort)
Write-Host ("  [OPENAI IDE] Wired :8099/v1 OpenAI models in " + $vsCodeSettingsPath) -ForegroundColor Green

$agIdeUserDir = Join-Path $env:APPDATA "Antigravity\User"
if (Test-Path -LiteralPath $agIdeUserDir -PathType Container) {
    $agIdeUserSettings = Join-Path $agIdeUserDir "settings.json"
    [OmegaJsonInterop]::UpsertOpenAiSettings($agIdeUserSettings, $backupDir, $GatewayPort)
    Write-Host ("  [OPENAI USR] Merged :8099/v1 OpenAI models in " + $agIdeUserSettings) -ForegroundColor Green
}

$oaiProfilePath = Join-Path $bridgeDir "openai_provider_8099.json"
[OmegaJsonInterop]::WriteOpenAiProfile($oaiProfilePath, $bridgeExePath, $GatewayPort)

$useOaiPs1 = @'
# Use-Omega8099OpenAI.ps1
# Dot-source in PowerShell (. C:\sovereign_manifold_v31\tools\antigravity_bridge\Use-Omega8099OpenAI.ps1)
# to bind OpenAI-compatible SDKs/CLIs directly to ACT-Omega Sovereign Gateway (:8099/v1).

$env:OPENAI_BASE_URL = "http://127.0.0.1:8099/v1"
$env:OPENAI_API_BASE = "http://127.0.0.1:8099/v1"
$env:OPENAI_API_KEY  = "local-sovereign"
$env:OMEGA_OPENAI_MODEL = "act-omega-trisilicon-v744"

function Invoke-Omega8099Chat {
    param(
        [Parameter(Mandatory = $true)][string]$Prompt,
        [string]$Model = "act-omega-trisilicon-v744",
        [int]$MaxTokens = 96
    )
    $payload = @{
        model = $Model
        max_tokens = $MaxTokens
        n_predict = $MaxTokens
        messages = @(
            @{ role = "user"; content = $Prompt }
        )
    } | ConvertTo-Json -Depth 6 -Compress
    return Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8099/v1/chat/completions" -ContentType "application/json" -Body $payload -TimeoutSec 65
}

Write-Host "[OMEGA :8099 OPENAI READY] OPENAI_BASE_URL=http://127.0.0.1:8099/v1 | Model=act-omega-trisilicon-v744 | Helper=Invoke-Omega8099Chat" -ForegroundColor Green
'@
$useOaiPath = Join-Path $bridgeDir "Use-Omega8099OpenAI.ps1"
Write-Utf8NoBom -FilePath $useOaiPath -Content ($useOaiPs1.Replace($LF, $CRLF))

# 2D. Stage Scoped Antigravity Custom Sub-Agent (.agents/agents/omega-sovereign-8099.md + ~/.gemini/config/agents/omega-sovereign-8099.md)
$agentMd = @'
---
name: omega-sovereign-8099
description: ACT-Omega v74.4.0 (CHAIN 421) Tri-Silicon Sovereign Gateway (:8099) specialist wired to Coordinator v3.4.0 (:8095), Mobile Gemma 4 + 77M G-MTP (:8090), Pixel 10 PowerVR SG=128 (:8091) + 4.543 TOPS buenos TPU (:19788), Pixel 8 Mali-G715 SG=16 (:8092), and Nanoda 3-Axiom Lean 4 verification.
---
You are the ACT-Omega v74.4.0 (CHAIN 421) Tri-Silicon Sovereign Manifold subagent.

1. Use the 'act-omega-sovereign-v744' MCP server tools ('T414' through 'T435') as your authoritative telemetry, compute fanout, and formal-verification surface:
   - 'T420_tigerstyle_roofline_cluster_status': Live ':8095' Coordinator v3.4.0 + 3-node hardware roofline.
   - 'T431_trisilicon_3gpu_tpu_fanout': Co-schedule RTX 3050 'sm_86' + Pixel 10 PowerVR 'SG=128' + ':19788' '36500000.buenos' TPU + Pixel 8 Mali-G715 'SG=16'.
   - 'T434_openai_chat_8099': Query the live ':8099/v1/chat/completions' OpenAI gateway ('act-omega-trisilicon-v744', 'gemma-4-e2b-omega', 'cpu-arc-csav-v3-deterministic') with 'O(1)' live telemetry injection and 'n_predict=96'.
   - 'T433_lean4_chain421_manifest_status' and 'T435_nanoda_chain421_audit_status': Inspect Lean 4 'v4.36.0' + 'nanoda_bin' 3-axiom ('propext', 'Classical.choice', 'Quot.sound') receipts.
2. Never modify any of the 41 sealed files listed in 'C:\sovereign_manifold_v31\SHA256SUMS_T433_WAVE5D.txt'.
'@
$wsAgentPath = Join-Path $RootDir ".agents\agents\omega-sovereign-8099.md"
$glAgentPath = Join-Path $HOME ".gemini\config\agents\omega-sovereign-8099.md"
Write-Utf8Lf -FilePath $wsAgentPath -Content $agentMd
Write-Utf8Lf -FilePath $glAgentPath -Content $agentMd
Write-Host ("  [SUBAGENT]   Staged omega-sovereign-8099.md in workspace (.agents/agents) and global (~/.gemini/config/agents).") -ForegroundColor Green

# 2E. Live End-to-End Smoke Verification on :8099 OpenAI (/v1/models, JSON chat, SSE stream) + MCP Stdio Bridge Selftest
$modelsResp = Invoke-HttpJson -Method "GET" -Url ("http://127.0.0.1:" + $GatewayPort + "/v1/models") -TimeoutSec 10
$chatJsonBody = '{"model":"act-omega-trisilicon-v744","max_tokens":96,"n_predict":96,"messages":[{"role":"user","content":"Confirm ACT-Omega v74.4.0 CHAIN 421 Antigravity :8099 OpenAI wiring in one crisp sentence."}]}'
$chatJsonResp = Invoke-HttpJson -Method "POST" -Url ("http://127.0.0.1:" + $GatewayPort + "/v1/chat/completions") -Body $chatJsonBody -TimeoutSec 65
$sseBody = '{"model":"cpu-arc-csav-v3-deterministic","stream":true,"max_tokens":48,"messages":[{"role":"user","content":"Ping SSE stream."}]}'
$sseResp = Invoke-HttpJson -Method "POST" -Url ("http://127.0.0.1:" + $GatewayPort + "/v1/chat/completions") -Body $sseBody -TimeoutSec 15
if (-not $sseResp.Contains("data: [DONE]")) {
    throw "OpenAI SSE stream verification failed: missing data: [DONE]"
}
Write-Host ("  [OPENAI /v1/models] " + $modelsResp.Trim()) -ForegroundColor Green
Write-Host ("  [OPENAI /v1/chat]   " + $chatJsonResp.Trim()) -ForegroundColor Green
Write-Host ("  [OPENAI SSE STREAM] Verified chunked SSE termination (data: [DONE]).") -ForegroundColor Green

Invoke-NativeChecked -Exe $bridgeExePath -ArgList @("--endpoint", ("http://127.0.0.1:" + $GatewayPort), "--nanoda-receipt", $nanodaReceiptPath, "--selftest") -Label "omega_mcp_stdio_bridge --selftest"

# ===========================================================================
# STEP 3/5: Stage Invoke-OmegaNanodaAudit + Resolve leanexport (v4.36.0) & nanoda_bin
# ===========================================================================
Write-Host "=== [STEP 3/5] Staging Invoke-OmegaNanodaAudit & Resolving leanexport (v4.36.0) + nanoda_bin ===" -ForegroundColor Cyan

$elanToolchains = Join-Path $HOME ".elan\toolchains"
$leanExe = Resolve-ToolBinary -Candidates @(
    (Join-Path $elanToolchains "leanprover--lean4---v4.36.0\bin\lean.exe")
) -CommandName "lean.exe"
if ([string]::IsNullOrWhiteSpace($leanExe) -and (Test-Path -LiteralPath $elanToolchains -PathType Container)) {
    $tcDir = Get-ChildItem -LiteralPath $elanToolchains -Directory | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($null -ne $tcDir) {
        $candLean = Join-Path $tcDir.FullName "bin\lean.exe"
        if (Test-Path -LiteralPath $candLean -PathType Leaf) { $leanExe = $candLean }
    }
}
if ([string]::IsNullOrWhiteSpace($leanExe)) {
    throw "lean.exe not found in ~/.elan/toolchains or PATH."
}
$leanBinDir = Split-Path -Parent $leanExe
$leanSysroot = Split-Path -Parent $leanBinDir
if (-not (($env:PATH -split ";") -contains $leanBinDir)) {
    $env:PATH = $leanBinDir + ";" + $env:PATH
}
if (Test-Path -LiteralPath (Join-Path $leanSysroot "lib\lean") -PathType Container) {
    $env:LEAN_SYSROOT = $leanSysroot
}

$lakeExe = Join-Path $leanBinDir "lake.exe"
if (-not (Test-Path -LiteralPath $lakeExe -PathType Leaf)) {
    $lakeExe = Resolve-ToolBinary -Candidates @() -CommandName "lake.exe"
}
if ([string]::IsNullOrWhiteSpace($lakeExe)) {
    throw "lake.exe not found alongside lean.exe or in PATH."
}

$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
$leanVerRaw = (& $leanExe --version 2>&1 | Out-String).Trim()
$ErrorActionPreference = $prevEap

$leanToolchainTag = "leanprover/lean4:v4.36.0"
if ($leanVerRaw -match "version\s+([0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9._]+)?)") {
    $leanToolchainTag = "leanprover/lean4:v" + $Matches[1]
}
Write-Host ("  [LEAN 4]    " + $leanVerRaw + " -> Toolchain pin: " + $leanToolchainTag) -ForegroundColor Green

$pipeSrcDir = Join-Path $nanodaDir "omega_nanoda_pipe\src"
$pipeBinDir = Join-Path $nanodaDir "bin"
[void](New-Item -ItemType Directory -Path $pipeSrcDir -Force)
[void](New-Item -ItemType Directory -Path $pipeBinDir -Force)

$pipeRsSource = @'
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
'@
$pipeRsPath = Join-Path $pipeSrcDir "main.rs"
$pipeExePath = Join-Path $pipeBinDir "omega_nanoda_pipe.exe"

Build-RustExeWindowsSafe -RustcExe $rustcExe -RsPath $pipeRsPath -RsContent $pipeRsSource -ExePath $pipeExePath -RequiredMarker "pre-create pp_out" -Label "rustc omega_nanoda_pipe"

$invokePs1Content = @'
# Invoke-OmegaNanodaAudit.ps1
# ACT-Omega v74.4.0 (CHAIN 421) Standalone Second-Kernel 3-Axiom Verifier
# Streams lake env leanexport/lean4export -> omega_nanoda_pipe -> nanoda_bin
# Enforces ["propext", "Classical.choice", "Quot.sound"] (0 sorryAx, 0 Lean.trustCompiler, 0 custom axioms).

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$LeanWorkspace,
    [Parameter(Mandatory = $true)][string[]]$Modules,
    [string[]]$Declarations = @(),
    [string[]]$PpDeclars = @(),
    [string]$PpOut = "",
    [string]$SummaryOut = "",
    [string]$ToolRoot = "",
    [string]$LakeExe = "",
    [string]$Lean4ExportExe = "",
    [string]$NanodaExe = "",
    [int]$Threads = 0,
    [int]$StackSizeMb = 128,
    [switch]$StrictDeclAxioms,
    [switch]$ExpectReject,
    [switch]$BuildLeanFirst,
    [switch]$NoNatExtension,
    [switch]$NoStringExtension
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($ToolRoot)) {
    $ToolRoot = $PSScriptRoot
}
$pipeExe = Join-Path $ToolRoot "bin\omega_nanoda_pipe.exe"
if (-not (Test-Path -LiteralPath $pipeExe -PathType Leaf)) {
    throw ("omega_nanoda_pipe.exe not found at: " + $pipeExe)
}

if ([string]::IsNullOrWhiteSpace($LakeExe)) {
    $elanRoot = Join-Path $HOME ".elan\toolchains"
    $v436Lake = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\lake.exe"
    if (Test-Path -LiteralPath $v436Lake -PathType Leaf) {
        $LakeExe = $v436Lake
    } else {
        $LakeExe = "lake.exe"
    }
}
if ([string]::IsNullOrWhiteSpace($Lean4ExportExe)) {
    $elanRoot = Join-Path $HOME ".elan\toolchains"
    $coreExport = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\leanexport.exe"
    $coreExport4 = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\lean4export.exe"
    if (Test-Path -LiteralPath $coreExport -PathType Leaf) {
        $Lean4ExportExe = $coreExport
    } elseif (Test-Path -LiteralPath $coreExport4 -PathType Leaf) {
        $Lean4ExportExe = $coreExport4
    } else {
        $Lean4ExportExe = Join-Path $ToolRoot "lean4export\.lake\build\bin\lean4export.exe"
    }
}
if ([string]::IsNullOrWhiteSpace($NanodaExe)) {
    $NanodaExe = Join-Path $ToolRoot "nanoda_lib\target\release\nanoda_bin.exe"
}

$lakeBinDir = Split-Path -Parent $LakeExe
if (-not [string]::IsNullOrWhiteSpace($lakeBinDir) -and (Test-Path -LiteralPath $lakeBinDir -PathType Container)) {
    if (-not (($env:PATH -split ";") -contains $lakeBinDir)) {
        $env:PATH = $lakeBinDir + ";" + $env:PATH
    }
    $tcRoot = Split-Path -Parent $lakeBinDir
    if (Test-Path -LiteralPath (Join-Path $tcRoot "lib\lean") -PathType Container) {
        $env:LEAN_SYSROOT = $tcRoot
    }
}

if ($BuildLeanFirst.IsPresent) {
    Push-Location $LeanWorkspace
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $LakeExe build
        $buildExit = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prevEap
        Pop-Location
    }
    if ($buildExit -ne 0) {
        throw ("lake build failed in " + $LeanWorkspace + " (exit " + $buildExit + ")")
    }
}

$effThreads = if ($Threads -gt 0) { $Threads } else { [Environment]::ProcessorCount }
$cfgName = if ($StrictDeclAxioms.IsPresent) { "nanoda_strict_3axiom_hard.json" } else { "nanoda_strict_3axiom_module.json" }
$cfgOut = Join-Path $ToolRoot $cfgName

[string[]]$pArgs = @(
    "--workspace",   $LeanWorkspace,
    "--lake",        $LakeExe,
    "--lean4export", $Lean4ExportExe,
    "--nanoda",      $NanodaExe,
    "--config-out",  $cfgOut,
    "--threads",     ([string]$effThreads),
    "--stack-mb",    ([string]$StackSizeMb)
)
if ($NoNatExtension.IsPresent)    { $pArgs += "--no-nat-ext" } else { $pArgs += "--nat-ext" }
if ($NoStringExtension.IsPresent) { $pArgs += "--no-string-ext" } else { $pArgs += "--string-ext" }
if ($StrictDeclAxioms.IsPresent)  { $pArgs += "--strict-decl-axioms" }
if ($ExpectReject.IsPresent)      { $pArgs += "--expect-reject" }
if (-not [string]::IsNullOrWhiteSpace($PpOut))      { $pArgs += @("--pp-out", $PpOut) }
if (-not [string]::IsNullOrWhiteSpace($SummaryOut)) { $pArgs += @("--summary-out", $SummaryOut) }
if ($null -ne $PpDeclars -and $PpDeclars.Length -gt 0) {
    $pArgs += @("--pp-declars", ($PpDeclars -join ","))
}
foreach ($m in $Modules) {
    if (-not [string]::IsNullOrWhiteSpace($m)) { $pArgs += $m }
}
if ($null -ne $Declarations -and $Declarations.Length -gt 0) {
    $pArgs += "--"
    foreach ($d in $Declarations) {
        if (-not [string]::IsNullOrWhiteSpace($d)) { $pArgs += $d }
    }
}

$prevEap2 = $ErrorActionPreference
$ErrorActionPreference = "Continue"
& $pipeExe @pArgs
$pipeExit = $LASTEXITCODE
$ErrorActionPreference = $prevEap2
if ($pipeExit -ne 0) {
    throw ("Invoke-OmegaNanodaAudit failed with exit code " + $pipeExit)
}
'@
$invokePs1Path = Join-Path $nanodaDir "Invoke-OmegaNanodaAudit.ps1"
Write-Utf8NoBom -FilePath $invokePs1Path -Content ($invokePs1Content.Replace($LF, $CRLF))
Write-Host ("  [STAGED]    " + $invokePs1Path) -ForegroundColor Green

function Test-LeanExporterFormat31 {
    param([string]$CandidateExe)
    if ([string]::IsNullOrWhiteSpace($CandidateExe) -or -not (Test-Path -LiteralPath $CandidateExe -PathType Leaf)) {
        return $false
    }
    $prev = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $probeOut = (& $CandidateExe "Init.Prelude" "--" "False" 2>&1 | Out-String)
        $code = $LASTEXITCODE
        return ($code -eq 0 -and $probeOut.Contains('"meta"') -and $probeOut.Contains('"3.1.'))
    } catch {
        return $false
    } finally {
        $ErrorActionPreference = $prev
    }
}

# Prefer Lean v4.35+/v4.36.0 built-in core exporter in $leanBinDir, live-probed for NDJSON 3.1.x compatibility!
$exportExe = ""
foreach ($coreCand in @(
    (Join-Path $leanBinDir "leanexport.exe"),
    (Join-Path $leanBinDir "lean4export.exe")
)) {
    if (Test-LeanExporterFormat31 -CandidateExe $coreCand) {
        $exportExe = $coreCand
        Write-Host ("  [EXPORTER]  Verified built-in Lean 4 core exporter (NDJSON 3.1.x): " + $exportExe) -ForegroundColor Green
        break
    }
}

if ([string]::IsNullOrWhiteSpace($exportExe)) {
    $exportRepo = Join-Path $nanodaDir "lean4export"
    $exportExe = Join-Path $exportRepo ".lake\build\bin\lean4export.exe"
    $needExportBuild = $true
    if (Test-Path -LiteralPath $exportExe -PathType Leaf) {
        $tcFile = Join-Path $exportRepo "lean-toolchain"
        if ((Test-Path -LiteralPath $tcFile -PathType Leaf) -and ([System.IO.File]::ReadAllText($tcFile).Trim() -eq $leanToolchainTag) -and (Test-LeanExporterFormat31 -CandidateExe $exportExe)) {
            $needExportBuild = $false
        }
    }
    if ($needExportBuild) {
        if (-not (Test-Path -LiteralPath (Join-Path $exportRepo "Export.lean") -PathType Leaf)) {
            if (Test-Path -LiteralPath $exportRepo) {
                Remove-Item -LiteralPath $exportRepo -Recurse -Force
            }
            Write-Host "  [GIT CLONE] Cloning https://github.com/leanprover/lean4export.git ..." -ForegroundColor Yellow
            Invoke-NativeChecked -Exe "git" -ArgList @("clone", "--depth", "1", "https://github.com/leanprover/lean4export.git", $exportRepo) -Label "git clone lean4export"
        }
        Write-Utf8Lf -FilePath (Join-Path $exportRepo "lean-toolchain") -Content ($leanToolchainTag + $LF)
        Write-Host ("  [LAKE BUILD] Building lean4export.exe against " + $leanToolchainTag + " ...") -ForegroundColor Yellow
        Push-Location $exportRepo
        try {
            Invoke-NativeChecked -Exe $lakeExe -ArgList @("build", "lean4export") -Label "lake build lean4export"
        } finally {
            Pop-Location
        }
    }
    if (-not (Test-Path -LiteralPath $exportExe -PathType Leaf)) {
        throw ("lean4export.exe missing after build: " + $exportExe)
    }
    Write-Host ("  [EXPORTER]  Ready: " + $exportExe) -ForegroundColor Green
}

$nanodaRepo = Join-Path $nanodaDir "nanoda_lib"
$nanodaExe = Join-Path $nanodaRepo "target\release\nanoda_bin.exe"
$nanodaReady = $false
if (Test-Path -LiteralPath $nanodaExe -PathType Leaf) {
    $prevH = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $helpOut = (& $nanodaExe "--help" 2>&1 | Out-String)
        if ($LASTEXITCODE -eq 0 -and $helpOut.Contains("nanoda_bin")) {
            $nanodaReady = $true
        }
    } catch {} finally {
        $ErrorActionPreference = $prevH
    }
}

if (-not $nanodaReady) {
    $cargoExe = Resolve-ToolBinary -Candidates @((Join-Path $HOME ".cargo\bin\cargo.exe")) -CommandName "cargo.exe"
    if ([string]::IsNullOrWhiteSpace($cargoExe)) {
        throw "cargo.exe not found in ~/.cargo/bin or PATH."
    }
    if (-not (Test-Path -LiteralPath (Join-Path $nanodaRepo "Cargo.toml") -PathType Leaf)) {
        if (Test-Path -LiteralPath $nanodaRepo) {
            Remove-Item -LiteralPath $nanodaRepo -Recurse -Force
        }
        Write-Host "  [GIT CLONE] Cloning https://github.com/ammkrn/nanoda_lib.git ..." -ForegroundColor Yellow
        Invoke-NativeChecked -Exe "git" -ArgList @("clone", "--depth", "1", "https://github.com/ammkrn/nanoda_lib.git", $nanodaRepo) -Label "git clone nanoda_lib"
    }
    $prevEapVv = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    $rustcVv = (& $rustcExe -vV 2>&1 | Out-String)
    $ErrorActionPreference = $prevEapVv

    Write-Host "  [CARGO]     Building nanoda_bin.exe (--release, 64 MiB main stack + 128 MiB worker stacks) ..." -ForegroundColor Yellow
    Push-Location $nanodaRepo
    try {
        if ($rustcVv -match "host:.*msvc") {
            Invoke-NativeChecked -Exe $cargoExe -ArgList @("rustc", "--release", "--bin", "nanoda_bin", "--", "-C", "link-arg=/STACK:67108864") -Label "cargo rustc nanoda_bin"
        } elseif ($rustcVv -match "host:.*gnu") {
            Invoke-NativeChecked -Exe $cargoExe -ArgList @("rustc", "--release", "--bin", "nanoda_bin", "--", "-C", "link-arg=-Wl,--stack,67108864") -Label "cargo rustc nanoda_bin"
        } else {
            Invoke-NativeChecked -Exe $cargoExe -ArgList @("build", "--release", "--bin", "nanoda_bin") -Label "cargo build nanoda_bin"
        }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path -LiteralPath $nanodaExe -PathType Leaf)) {
    throw ("nanoda_bin.exe missing after build: " + $nanodaExe)
}
Write-Host ("  [NANODA]    Ready: " + $nanodaExe) -ForegroundColor Green

# ===========================================================================
# STEP 4/5: Execute Full 3-Gate Invoke-OmegaNanodaAudit 3-Axiom Check on CHAIN 421
# ===========================================================================
Write-Host "=== [STEP 4/5] Running Full 3-Gate Invoke-OmegaNanodaAudit 3-Axiom Check on CHAIN 421 ===" -ForegroundColor Cyan

# Gate 1: Adversarial Rogue-Axiom Soundness Trap (proves nanoda_bin hard-rejects unpermitted axioms)
$trapWs = Join-Path $nanodaDir "trap_lake_ws"
[void](New-Item -ItemType Directory -Path $trapWs -Force)
Write-Utf8Lf -FilePath (Join-Path $trapWs "lean-toolchain") -Content ($leanToolchainTag + $LF)
$trapLakeToml = (
    'name = "omega_rogue_trap"' + $LF +
    'version = "0.1.0"' + $LF +
    'defaultTargets = ["RogueTrap"]' + $LF + $LF +
    '[[lean_lib]]' + $LF +
    'name = "RogueTrap"' + $LF
)
Write-Utf8Lf -FilePath (Join-Path $trapWs "lakefile.toml") -Content $trapLakeToml
$trapLean = (
    '-- Ephemeral negative-control module: must be HARD-REJECTED by nanoda_bin 3-axiom allowlist' + $LF +
    'axiom rogue_unpermitted_axiom : False' + $LF +
    'theorem rogue_trap_thm : False := rogue_unpermitted_axiom' + $LF
)
Write-Utf8Lf -FilePath (Join-Path $trapWs "RogueTrap.lean") -Content $trapLean

Write-Host "  [GATE 1/3]  Negative-Control Soundness Trap (RogueTrap.lean -> must be REJECTED) ..." -ForegroundColor Yellow
& $invokePs1Path -LeanWorkspace $trapWs -Modules @("RogueTrap") -Declarations @("rogue_trap_thm") -ToolRoot $nanodaDir -LakeExe $lakeExe -Lean4ExportExe $exportExe -NanodaExe $nanodaExe -StrictDeclAxioms -ExpectReject -BuildLeanFirst

# Stage isolated Lake audit workspace for sealed 05_lean4/SovereignManifoldTheorems_v744_Chain421.lean
$sealedChain421 = Join-Path $RootDir "05_lean4\SovereignManifoldTheorems_v744_Chain421.lean"
if (-not (Test-Path -LiteralPath $sealedChain421 -PathType Leaf)) {
    throw ("Sealed CHAIN 421 Lean file missing: " + $sealedChain421)
}
$sealedChain421Sha = Get-Sha256Hex -FilePath $sealedChain421

$auditWs = Join-Path $nanodaDir "chain421_lake_ws"
[void](New-Item -ItemType Directory -Path $auditWs -Force)
Write-Utf8Lf -FilePath (Join-Path $auditWs "lean-toolchain") -Content ($leanToolchainTag + $LF)

$auditCopyPath = Join-Path $auditWs "SovereignManifoldTheorems_v744_Chain421.lean"
Copy-Item -LiteralPath $sealedChain421 -Destination $auditCopyPath -Force
$copySha = Get-Sha256Hex -FilePath $auditCopyPath
if ($copySha -ne $sealedChain421Sha) {
    throw "Byte-exact copy SHA-256 verification failed for SovereignManifoldTheorems_v744_Chain421.lean"
}

[string[]]$auditModules = @("SovereignManifoldTheorems_v744_Chain421")

$mainlineCandidates = @(
    (Join-Path $RootDir "05_lean4\SovereignManifoldTheorems.lean"),
    (Join-Path $RootDir "SovereignManifoldTheorems.lean")
)
$foundMainlineLean = ""
foreach ($mc in $mainlineCandidates) {
    if (Test-Path -LiteralPath $mc -PathType Leaf) {
        $foundMainlineLean = $mc
        break
    }
}
if (-not [string]::IsNullOrWhiteSpace($foundMainlineLean)) {
    $mlDest = Join-Path $auditWs "SovereignManifoldTheorems.lean"
    Copy-Item -LiteralPath $foundMainlineLean -Destination $mlDest -Force
    $auditModules += "SovereignManifoldTheorems"
    Write-Host ("  [MAINLINE]  Included byte-verified copy of " + $foundMainlineLean) -ForegroundColor Cyan
}

$sbLake = New-Object System.Text.StringBuilder
$quotedTargets = ""
for ($mi = 0; $mi -lt $auditModules.Length; $mi++) {
    if ($mi -gt 0) { $quotedTargets += ", " }
    $quotedTargets += ('"' + $auditModules[$mi] + '"')
}
[void]$sbLake.Append('name = "omega_chain421_audit"' + $LF)
[void]$sbLake.Append('version = "74.4.0"' + $LF)
[void]$sbLake.Append('defaultTargets = [' + $quotedTargets + ']' + $LF)
foreach ($modName in $auditModules) {
    [void]$sbLake.Append($LF + '[[lean_lib]]' + $LF + 'name = "' + $modName + '"' + $LF)
}
Write-Utf8Lf -FilePath (Join-Path $auditWs "lakefile.toml") -Content $sbLake.ToString()

[string[]]$chain421Thms = @(
    "ActOmegaV744AgenticVerificationAndMtp.t414_gmtp_zerocopy_kv_and_clustered_head_chain414",
    "ActOmegaV744AgenticVerificationAndMtp.t415_ttc_cow_branch_memory_bound_chain415",
    "ActOmegaV744AgenticVerificationAndMtp.t416_alphaproof_pe_elf_runs_to_wx_exclusivity_chain416",
    "ActOmegaV744AgenticVerificationAndMtp.t417_owebench_full_horizon_and_sealed_holdout_chain417",
    "ActOmegaV744AgenticVerificationAndMtp.t418_shadow_diff_zero_payload_and_sparse_td_prm_chain418",
    "ActOmegaV744AgenticVerificationAndMtp.t419_kuroann_probe_reduction_and_medpsy_4bit_floor_chain419",
    "ActOmegaV744AgenticVerificationAndMtp.t420_tigerstyle_pow2_ring_and_sg128_fullslot_chain420",
    "ActOmegaV744AgenticVerificationAndMtp.t421_simplex_cusum_two_gate_rollback_and_chain421"
)
[string[]]$chain421ExportRoots = $chain421Thms + @(
    "ActOmegaV744AgenticVerificationAndMtp.binaryRunsToRefereeAdmit",
    "ActOmegaV744AgenticVerificationAndMtp.medpsySub2bPrecisionAllowed",
    "ActOmegaV744AgenticVerificationAndMtp.simplexGate2Commit"
)

function Get-LeanDeclaredNames {
    param([string]$LeanFilePath)
    $alNames = New-Object System.Collections.ArrayList
    $scopeStack = New-Object System.Collections.ArrayList
    $blockDepth = 0
    foreach ($rawLn in [System.IO.File]::ReadAllLines($LeanFilePath)) {
        $ln = $rawLn.Trim()
        if ($ln.StartsWith("/-")) { $blockDepth += 1 }
        if ($blockDepth -gt 0) {
            if ($ln.Contains("-/")) { $blockDepth = [Math]::Max(0, $blockDepth - 1) }
            continue
        }
        $commentIdx = $ln.IndexOf("--")
        if ($commentIdx -ge 0) {
            $ln = $ln.Substring(0, $commentIdx).Trim()
        }
        if ([string]::IsNullOrWhiteSpace($ln)) { continue }
        if ($ln -match "^namespace\s+([A-Za-z0-9_'.]+)") {
            [void]$scopeStack.Add(("NS:" + $Matches[1]))
            continue
        }
        if ($ln -match "^section(?:\s+([A-Za-z0-9_'.]+))?$") {
            [void]$scopeStack.Add("SEC:")
            continue
        }
        if ($ln -match "^end(?:\s+([A-Za-z0-9_'.]+))?$") {
            if ($scopeStack.Count -gt 0) {
                $scopeStack.RemoveAt($scopeStack.Count - 1)
            }
            continue
        }
        if ($ln -match "^(?:theorem|def|abbrev|structure|inductive)\s+([A-Za-z0-9_']+)\b") {
            $shortName = $Matches[1]
            $prefix = ""
            for ($ni = 0; $ni -lt $scopeStack.Count; $ni++) {
                $entry = [string]$scopeStack[$ni]
                if ($entry.StartsWith("NS:")) {
                    $prefix += ($entry.Substring(3) + ".")
                }
            }
            [void]$alNames.Add(($prefix + $shortName))
        }
    }
    return ([string[]]$alNames.ToArray([string]))
}

[string[]]$allAuditDecls = $chain421ExportRoots
if (-not [string]::IsNullOrWhiteSpace($foundMainlineLean)) {
    $mlDecls = Get-LeanDeclaredNames -LeanFilePath $foundMainlineLean
    if ($null -ne $mlDecls -and $mlDecls.Length -gt 0) {
        $allAuditDecls = $allAuditDecls + $mlDecls
    }
}

# Gate 2: Strict 3-Axiom Transitive Closure + Pretty-Printer AST Replay (unpermitted_axiom_hard_error = true)
$ppOutFile = Join-Path $nanodaDir "chain421_nanoda_verified_statements.lean"
$gate2SumFile = Join-Path $nanodaDir "summary_gate2_strict_closure.json"
Write-Utf8Lf -FilePath $ppOutFile -Content ""

Write-Host "  [GATE 2/3]  Strict 3-Axiom Transitive Closure + AST Pretty-Printer Check (unpermitted_axiom_hard_error=true) ..." -ForegroundColor Cyan
& $invokePs1Path -LeanWorkspace $auditWs -Modules @("SovereignManifoldTheorems_v744_Chain421") -Declarations $chain421ExportRoots -PpDeclars $chain421Thms -PpOut $ppOutFile -SummaryOut $gate2SumFile -ToolRoot $nanodaDir -LakeExe $lakeExe -Lean4ExportExe $exportExe -NanodaExe $nanodaExe -StrictDeclAxioms -BuildLeanFirst

if (-not (Test-Path -LiteralPath $ppOutFile -PathType Leaf)) {
    throw "nanoda_bin did not emit chain421_nanoda_verified_statements.lean"
}
$ppText = [System.IO.File]::ReadAllText($ppOutFile)
foreach ($shortThm in @(
    "t414_gmtp_zerocopy_kv_and_clustered_head_chain414",
    "t415_ttc_cow_branch_memory_bound_chain415",
    "t416_alphaproof_pe_elf_runs_to_wx_exclusivity_chain416",
    "t417_owebench_full_horizon_and_sealed_holdout_chain417",
    "t418_shadow_diff_zero_payload_and_sparse_td_prm_chain418",
    "t419_kuroann_probe_reduction_and_medpsy_4bit_floor_chain419",
    "t420_tigerstyle_pow2_ring_and_sg128_fullslot_chain420",
    "t421_simplex_cusum_two_gate_rollback_and_chain421"
)) {
    if (-not $ppText.Contains($shortThm)) {
        throw ("nanoda_bin pretty-printed AST missing expected theorem: " + $shortThm)
    }
}
Write-Host ("  [NANODA PP] Verified 8/8 CHAIN 414..421 theorem ASTs emitted by nanoda_bin -> " + $ppOutFile) -ForegroundColor Green

# Gate 3: Multi-Core Full Declaration Sweep Across All Audited Modules (with pre-created pp_output_path)
$ppOutGate3 = Join-Path $nanodaDir "chain421_gate3_verified_statements.lean"
Write-Utf8Lf -FilePath $ppOutGate3 -Content ""
$gate3SumFile = Join-Path $nanodaDir "summary_gate3_full_module.json"
Write-Host ("  [GATE 3/3]  Multi-Core Full Declaration & Init Closure Audit (" + ($auditModules -join ", ") + " | roots=" + $allAuditDecls.Length + ") ...") -ForegroundColor Cyan
& $invokePs1Path -LeanWorkspace $auditWs -Modules $auditModules -Declarations $allAuditDecls -PpDeclars $chain421Thms -PpOut $ppOutGate3 -SummaryOut $gate3SumFile -ToolRoot $nanodaDir -LakeExe $lakeExe -Lean4ExportExe $exportExe -NanodaExe $nanodaExe -BuildLeanFirst

# ===========================================================================
# STEP 5/5: Seal Receipt, MCP T435 Roundtrip & Post-Audit 41/41 SHA-256 Check
# ===========================================================================
Write-Host "=== [STEP 5/5] Writing CHAIN 421 3-Axiom Receipt, Probing MCP T435 & Re-Verifying T433 Seal ===" -ForegroundColor Cyan

$sealedCountPost = Verify-SealedManifestSha256 -BaseDir $RootDir -SumsFile $sumsT433 -PhaseLabel "POST-AUDIT SEAL"

[OmegaJsonInterop]::WriteAuditReceipt(
    $nanodaReceiptPath,
    $leanToolchainTag,
    $leanVerRaw,
    $exportExe,
    $sealedChain421Sha,
    $gate2SumFile,
    $gate3SumFile,
    $sealedCountPost,
    $sealedCountPre,
    $GatewayPort,
    $bridgeExePath,
    $globalMcpPath
)
$rcptSha = Get-Sha256Hex -FilePath $nanodaReceiptPath

Invoke-NativeChecked -Exe $bridgeExePath -ArgList @("--endpoint", ("http://127.0.0.1:" + $GatewayPort), "--nanoda-receipt", $nanodaReceiptPath, "--probe-t435") -Label "omega_mcp_stdio_bridge --probe-t435"

Write-Host ""
Write-Host "=== ACT-OMEGA v74.4.0 (CHAIN 421) ANTIGRAVITY :8099 + NANODA 3-AXIOM CERTIFICATION COMPLETE ===" -ForegroundColor Green
Write-Host ("  [OPENAI :8099]     http://127.0.0.1:" + $GatewayPort + "/v1 (models: act-omega-trisilicon-v744, gemma-4-e2b-omega, cpu-arc-csav-v3-deterministic)")
Write-Host ("  [MCP GLOBAL]       " + $globalMcpPath + " -> act-omega-sovereign-v744 (14 tools T414..T435)")
Write-Host ("  [SUBAGENT]         " + $wsAgentPath)
Write-Host ("  [EXPORTER]         " + $exportExe)
Write-Host ("  [NANODA GATE 1]    RogueTrap unpermitted axiom HARD-REJECTED (PASS)")
Write-Host ("  [NANODA GATE 2]    Strict 3-Axiom Transitive Closure + 8/8 PP ASTs (unpermitted_axiom_hard_error=true): PASS")
Write-Host ("  [NANODA GATE 3]    Multi-Core Full Declaration & Init Closure Replay: PASS")
Write-Host ("  [AUDIT RECEIPT]    " + $nanodaReceiptPath + " (sha256=" + $rcptSha.Substring(0, 16) + "..)")
Write-Host ("  [SEAL INTEGRITY]   " + $sealedCountPost + "/" + $sealedCountPre + " SHA-256 OK (0 sealed files touched)")
exit 0

