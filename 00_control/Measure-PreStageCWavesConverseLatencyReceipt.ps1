# =============================================================================
# ACT-OMEGA NET -- PRE-STAGE-C WAVE B+D LIVE /CONVERSE LATENCY RECEIPT WRITER
# Measures warm loopback POST http://127.0.0.1:8097/converse latency with
# external X-Sovereign-Operator-Key header and writes UTF-8 no-BOM LF receipt
# using fail-closed non-overwrite semantics (NF-W2 Row 3).
# Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
# =============================================================================
[CmdletBinding()]
param(
    [string]$RepoRoot = "",
    [switch]$TestFailClosedGuard
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($RepoRoot)) {
    $RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
} else {
    $RepoRoot = (Resolve-Path $RepoRoot).Path
}

$ReceiptPath = Join-Path $RepoRoot "03_vault\receipts\pre_stage_c_wave_bd_converse_latency_receipt.json"
$EReceiptPath = "E:\Sovereign_Manifold_SSD_Vault\receipts\pre_stage_c_wave_bd_converse_latency_receipt.json"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

function Write-ReceiptFailClosed {
    param(
        [string]$Path,
        [string]$JsonText,
        [bool]$IsMeasured
    )
    if (-not $IsMeasured -and (Test-Path -LiteralPath $Path -PathType Leaf)) {
        $existing = [System.IO.File]::ReadAllText($Path)
        if ($existing -match '"status"\s*:\s*"MEASURED"') {
            return $false
        }
    }
    $dir = Split-Path -Parent $Path
    if ($dir -and -not (Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
    $norm = ($JsonText -replace "`r`n", "`n" -replace "`r", "`n").TrimEnd("`n") + "`n"
    $tmp = "$Path.tmp_$([guid]::NewGuid().ToString('N'))"
    [System.IO.File]::WriteAllText($tmp, $norm, $Utf8NoBom)
    Move-Item -LiteralPath $tmp -Destination $Path -Force
    return $true
}

if ($TestFailClosedGuard) {
    if (-not (Test-Path -LiteralPath $ReceiptPath -PathType Leaf)) {
        throw "FAIL_CLOSED_TEST_PRECONDITION: $ReceiptPath must exist first"
    }
    $shaBefore = (Get-FileHash -LiteralPath $ReceiptPath -Algorithm SHA256).Hash
    $wrote = Write-ReceiptFailClosed -Path $ReceiptPath -JsonText '{"status":"UNMEASURED/OFFLINE"}' -IsMeasured $false
    $shaAfter = (Get-FileHash -LiteralPath $ReceiptPath -Algorithm SHA256).Hash
    if ($wrote -or ($shaBefore -ne $shaAfter)) {
        throw "FAIL_CLOSED_GUARD_BROKEN: MEASURED receipt was overwritten"
    }
    Write-Output ("[CONVERSE-RECEIPT-FAIL-CLOSED-PASS] sha256={0} overwritten=false" -f $shaAfter.ToLowerInvariant())
    exit 0
}

$keyFile = Join-Path $env:USERPROFILE ".act_omega_operator_vault_key"
if (-not (Test-Path -LiteralPath $keyFile -PathType Leaf)) {
    $offlineJson = [ordered]@{
        status = "UNMEASURED/OFFLINE"
        reason = "OPERATOR_KEY_FILE_MISSING"
        measured_at_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    } | ConvertTo-Json -Depth 6
    $null = Write-ReceiptFailClosed -Path $ReceiptPath -JsonText $offlineJson -IsMeasured $false
    throw "Operator key file missing at ~/.act_omega_operator_vault_key"
}

$cffPath = Join-Path $RepoRoot "CITATION.cff"
$liveVersion = "UNMEASURED/OFFLINE"
if (Test-Path -LiteralPath $cffPath -PathType Leaf) {
    $cffRaw = [System.IO.File]::ReadAllText($cffPath)
    if ($cffRaw -match '(?m)^version:\s*"?([0-9]+\.[0-9]+\.[0-9]+)"?') {
        $liveVersion = "v$($Matches[1])"
    }
}

$opKey = ([System.IO.File]::ReadAllText($keyFile)).Trim()
$hdrs = @{ "X-Sovereign-Operator-Key" = $opKey }
$reqBody = '{"prompt":"Write a short Rust function that returns the greatest common divisor of two u64 integers.","mode":"std_rust"}'

# 1. Warm-up pass (ensures 50M SH4Z checkpoint and static tables are resident in RAM)
$null = Invoke-RestMethod -Uri "http://127.0.0.1:8097/converse" -Method Post -Headers $hdrs -ContentType "application/json" -Body $reqBody -DisableKeepAlive -TimeoutSec 60

# 2. Timed live measurement pass
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$webResp = Invoke-WebRequest -Uri "http://127.0.0.1:8097/converse" -Method Post -Headers $hdrs -ContentType "application/json" -Body $reqBody -UseBasicParsing -DisableKeepAlive -TimeoutSec 60
$sw.Stop()
$wallMs = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
$httpCode = [int]$webResp.StatusCode
$respObj = $webResp.Content | ConvertFrom-Json

$respVer = if (-not [string]::IsNullOrWhiteSpace([string]$respObj.version)) { [string]$respObj.version } else { $liveVersion }
$genTokens = [int]$respObj.generation.generated_token_count
$qgPassed = [bool]$respObj.quality_gate.passed
$isMeasured = ([string]$respObj.status -eq "MEASURED") -and ($wallMs -gt 0.0) -and ($genTokens -gt 0)
$statusLabel = if ($isMeasured) { "MEASURED" } else { "UNMEASURED/OFFLINE" }

$doc = [ordered]@{
    status = $statusLabel
    version = $respVer
    benchmark_id = "PRE_STAGE_C_WAVE_BD_LIVE_CONVERSE_LATENCY"
    measured_at_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    endpoint = "POST http://127.0.0.1:8097/converse"
    http_status = $httpCode
    warm_wall_clock_ms = $wallMs
    measurement_latency_us = [int64]$respObj.measurement_latency_us
    generated_token_count = $genTokens
    shell0_entropy_bits = [double]$respObj.matryoshka_shells.shell0_entropy_bits
    shell1_entropy_bits = [double]$respObj.matryoshka_shells.shell1_entropy_bits
    shell2_entropy_bits = [double]$respObj.matryoshka_shells.shell2_entropy_bits
    quality_gate_passed = $qgPassed
}

$jsonText = $doc | ConvertTo-Json -Depth 6
$wroteC = Write-ReceiptFailClosed -Path $ReceiptPath -JsonText $jsonText -IsMeasured $isMeasured
if (Test-Path -LiteralPath "E:\Sovereign_Manifold_SSD_Vault") {
    $null = Write-ReceiptFailClosed -Path $EReceiptPath -JsonText $jsonText -IsMeasured $isMeasured
}

Write-Output ("[CONVERSE-LATENCY-RECEIPT] status={0} http={1} warm_ms={2:F2} server_us={3} generated_tokens={4} qg={5} wrote={6}" -f $statusLabel, $httpCode, $wallMs, $doc.measurement_latency_us, $genTokens, $qgPassed, $wroteC)
if (-not $isMeasured) {
    exit 1
}
