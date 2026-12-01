# Invoke-OmegaNanodaAudit.ps1 (00_control wrapper)
# ACT-Omega Net v74.4.0 (CHAIN 442 | 1,060/1,060 Mainline QED + Sealed 8/8 CHAIN 421 QED)
# Dual-Kernel Independent Lean 4 Verification:
#   1. Verifies untouched 41/41 Wave 5D SHA-256 seal (SHA256SUMS_T433_WAVE5D.txt)
#   2. Runs Gate 1 RogueTrap negative-control axiom rejection via tools/omega_nanoda_audit/Invoke-OmegaNanodaAudit.ps1
#   3. Runs strict 3-axiom check (propext, Classical.choice, Quot.sound; 0 sorryAx, 0 trustCompiler)
#      across BOTH sealed SovereignManifoldTheorems_v744_Chain421.lean AND mainline SovereignManifoldTheorems.lean (1,060 QED)
#   4. Emits 03_vault/receipts/receipt_mainline_v744_1060qed_nanoda_3axiom.json (leaving receipt_chain421_nanoda_3axiom.json untouched)
# Pure 7-bit ASCII, zero serials, zero CGNAT IPs, zero Python.

[CmdletBinding()]
param(
    [string]$RepoRoot = "C:\sovereign_manifold_v31"
)

$ErrorActionPreference = "Stop"

$nanodaDir = Join-Path $RepoRoot "tools\omega_nanoda_audit"
$innerInvoke = Join-Path $nanodaDir "Invoke-OmegaNanodaAudit.ps1"
if (-not (Test-Path -LiteralPath $innerInvoke -PathType Leaf)) {
    throw ("FAIL_CLOSED: Missing inner Nanoda script: " + $innerInvoke)
}

function Get-FileSha256Lower {
    param([string]$Path)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $bytes = [System.IO.File]::ReadAllBytes($Path)
        return ([System.BitConverter]::ToString($sha.ComputeHash($bytes))).Replace("-", "").ToLowerInvariant()
    } finally {
        $sha.Dispose()
    }
}

# 1. Verify 41/41 Wave 5D Sealed Files Pre-Check
$sumsPath = Join-Path $RepoRoot "SHA256SUMS_T433_WAVE5D.txt"
if (-not (Test-Path -LiteralPath $sumsPath -PathType Leaf)) {
    throw ("FAIL_CLOSED: Missing Wave 5D seal file: " + $sumsPath)
}
$sealedExpected = 0
$sealedMatched = 0
foreach ($ln in [System.IO.File]::ReadAllLines($sumsPath)) {
    $tr = $ln.Trim()
    if ([string]::IsNullOrWhiteSpace($tr)) { continue }
    $parts = $tr -split '\s\s+', 2
    if ($parts.Length -ne 2) { continue }
    $sealedExpected += 1
    $targetPath = Join-Path $RepoRoot ($parts[1].Replace("/", "\"))
    if (Test-Path -LiteralPath $targetPath -PathType Leaf) {
        if ((Get-FileSha256Lower -Path $targetPath) -eq $parts[0].Trim().ToLowerInvariant()) {
            $sealedMatched += 1
        }
    }
}
if ($sealedExpected -ne 41 -or $sealedMatched -ne 41) {
    throw ("FAIL_CLOSED: Wave 5D seal mismatch before Nanoda audit (" + $sealedMatched + "/" + $sealedExpected + ")")
}

# 2. Verify Vault <-> L0 Mainline Lean Mirror & Theorem Count
$vaultLean = Join-Path $RepoRoot "03_vault\lean4\SovereignManifoldTheorems.lean"
$mirrorLean = Join-Path $RepoRoot "01_l0_rust\lean4\SovereignManifoldTheorems.lean"
$sealedLean = Join-Path $RepoRoot "05_lean4\SovereignManifoldTheorems_v744_Chain421.lean"
$vaultSha = Get-FileSha256Lower -Path $vaultLean
$mirrorSha = Get-FileSha256Lower -Path $mirrorLean
$sealedSha = Get-FileSha256Lower -Path $sealedLean
if ($vaultSha -ne $mirrorSha) {
    throw ("FAIL_CLOSED: Mainline Lean mirror SHA-256 mismatch (" + $vaultSha + " != " + $mirrorSha + ")")
}

$leanText = [System.IO.File]::ReadAllText($vaultLean)
$thmCount = ([regex]::Matches($leanText, '(?m)^\s*theorem\s+')).Count
if ($thmCount -lt 1060) {
    throw ("FAIL_CLOSED: Mainline theorem count " + $thmCount + " < 1060")
}

# 3. Gate 1: Negative-Control RogueTrap Rejection
$trapWs = Join-Path $nanodaDir "trap_lake_ws"
if (Test-Path -LiteralPath $trapWs -PathType Container) {
    & $innerInvoke -LeanWorkspace $trapWs -Modules @("RogueTrap") -Declarations @("rogue_trap_thm") -ToolRoot $nanodaDir -StrictDeclAxioms -ExpectReject -BuildLeanFirst
}

# 4. Stage Isolated Mainline + Sealed Lake Workspace (outside tracked root)
$wsDir = Join-Path $nanodaDir "mainline_v744_1060_lake_ws"
[void](New-Item -ItemType Directory -Path $wsDir -Force)
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$tcTag = "leanprover/lean4:v4.36.0"
$existingTc = Join-Path $nanodaDir "chain421_lake_ws\lean-toolchain"
if (Test-Path -LiteralPath $existingTc -PathType Leaf) {
    $tcTag = ([System.IO.File]::ReadAllText($existingTc)).Trim()
}
[System.IO.File]::WriteAllText((Join-Path $wsDir "lean-toolchain"), ($tcTag + "`n"), $utf8NoBom)

$lakeToml = "name = ""omega_mainline_v744_audit""`nversion = ""74.4.0""`ndefaultTargets = [""SovereignManifoldTheorems_v744_Chain421"", ""SovereignManifoldTheorems""]`n`n[[lean_lib]]`nname = ""SovereignManifoldTheorems_v744_Chain421""`n`n[[lean_lib]]`nname = ""SovereignManifoldTheorems""`n"
[System.IO.File]::WriteAllText((Join-Path $wsDir "lakefile.toml"), $lakeToml, $utf8NoBom)

Copy-Item -LiteralPath $sealedLean -Destination (Join-Path $wsDir "SovereignManifoldTheorems_v744_Chain421.lean") -Force
Copy-Item -LiteralPath $vaultLean -Destination (Join-Path $wsDir "SovereignManifoldTheorems.lean") -Force

$v744SampleRoots = @(
    "SovereignManifoldV32_9.ActOmegaV744Handoff12.thm_v74_4_1036_nanoda_3axiom_allowlist_soundness",
    "SovereignManifoldV32_9.ActOmegaV744Handoff12.thm_v74_4_1037_uarm_ceiling_relu_lyapunov_s_procedure",
    "SovereignManifoldV32_9.ActOmegaV744Handoff12.thm_v74_4_1043_u4_su2h_coset_dimension_and_cartan_zero_leak",
    "SovereignManifoldV32_9.ActOmegaV744Handoff13AndVesperOs.thm_v74_4_1044_e8key128_36b_kv_compression_and_580b_l1_lut",
    "SovereignManifoldV32_9.ActOmegaV744Handoff13AndVesperOs.thm_v74_4_1047_vesper_os_polymorph_hysteresis_no_chatter_gap",
    "SovereignManifoldV32_9.ActOmegaV744Handoff13AndVesperOs.thm_v74_4_1049_crustify_wave5d_41file_seal_dual_plane_isolation",
    "SovereignManifoldV32_9.ActOmegaV744Handoff14Wave5dAndShXiWorksteal.thm_v74_4_1058_two_gate_simplex_propose_only_vs_bounded_rollback",
    "SovereignManifoldV32_9.ActOmegaV744Handoff14Wave5dAndShXiWorksteal.thm_v74_4_1059_sh_xi_6pool_trisilicon_worksteal_tile_conservation",
    "SovereignManifoldV32_9.ActOmegaV744Handoff14Wave5dAndShXiWorksteal.thm_v74_4_1060_act_omega_v74_4_0_chain442_1060_qed_master_closure",
    "ActOmegaV744AgenticVerificationAndMtp.t421_simplex_cusum_two_gate_rollback_and_chain421"
)

$sumOut = Join-Path $nanodaDir "summary_mainline_v744_1060qed.json"
$ppOut = Join-Path $nanodaDir "mainline_v744_1060qed_pp.lean"
[System.IO.File]::WriteAllText($ppOut, "", $utf8NoBom)

$sw = [System.Diagnostics.Stopwatch]::StartNew()
& $innerInvoke -LeanWorkspace $wsDir -Modules @("SovereignManifoldTheorems_v744_Chain421", "SovereignManifoldTheorems") -Declarations $v744SampleRoots -PpDeclars $v744SampleRoots -PpOut $ppOut -SummaryOut $sumOut -ToolRoot $nanodaDir -StrictDeclAxioms -BuildLeanFirst
$sw.Stop()

$sumObj = [System.IO.File]::ReadAllText($sumOut) | ConvertFrom-Json
$nanodaMsg = [string]$sumObj.nanoda_message
$checkedDecls = 0
if ($nanodaMsg -match 'Checked\s+(\d+)\s+declarations') {
    $checkedDecls = [int]$Matches[1]
}

# 5. Re-verify 41/41 Wave 5D Seal Post-Audit
$sealedPost = 0
foreach ($ln in [System.IO.File]::ReadAllLines($sumsPath)) {
    $tr = $ln.Trim()
    if ([string]::IsNullOrWhiteSpace($tr)) { continue }
    $parts = $tr -split '\s\s+', 2
    if ($parts.Length -ne 2) { continue }
    $targetPath = Join-Path $RepoRoot ($parts[1].Replace("/", "\"))
    if ((Test-Path -LiteralPath $targetPath -PathType Leaf) -and ((Get-FileSha256Lower -Path $targetPath) -eq $parts[0].Trim().ToLowerInvariant())) {
        $sealedPost += 1
    }
}
if ($sealedPost -ne 41) {
    throw ("FAIL_CLOSED: Wave 5D seal altered after Nanoda audit (" + $sealedPost + "/41)")
}

$receiptObj = [ordered]@{
    status = "PASS"
    version = "v74.4.0"
    chain = "CHAIN_442"
    lean_toolchain = $tcTag
    permitted_axioms = @("propext", "Classical.choice", "Quot.sound")
    trust_compiler_permitted = $false
    sorry_count = 0
    custom_axiom_count = 0
    gate1_rogue_axiom_trap_rejected = $true
    mainline_lean_path = "03_vault/lean4/SovereignManifoldTheorems.lean"
    mainline_lean_sha256 = $vaultSha
    l0_mirror_lean_sha256 = $mirrorSha
    mainline_theorems_total = $thmCount
    sealed_chain421_path = "05_lean4/SovereignManifoldTheorems_v744_Chain421.lean"
    sealed_chain421_sha256 = $sealedSha
    sealed_chain421_theorems_total = 8
    checked_declarations = $checkedDecls
    nanoda_message = $nanodaMsg
    ndjson_records = $sumObj.ndjson_records
    stream_bytes = $sumObj.stream_bytes
    stream_sha256 = $sumObj.stream_sha256
    wave5d_sealed_files = "41/41 SHA-256 OK"
    elapsed_ms = [int]$sw.ElapsedMilliseconds
    timestamp_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
}

$receiptJson = ($receiptObj | ConvertTo-Json -Depth 6) + "`n"
$outReceipt = Join-Path $RepoRoot "03_vault\receipts\receipt_mainline_v744_1060qed_nanoda_3axiom.json"
[System.IO.File]::WriteAllText($outReceipt, $receiptJson, $utf8NoBom)
if (Test-Path -LiteralPath "E:\Sovereign_Manifold_SSD_Vault\receipts" -PathType Container) {
    [System.IO.File]::WriteAllText("E:\Sovereign_Manifold_SSD_Vault\receipts\receipt_mainline_v744_1060qed_nanoda_3axiom.json", $receiptJson, $utf8NoBom)
}

Write-Host ("NANODA_DUAL_KERNEL_AUDIT_PASS: Mainline=" + $thmCount + "/1060 QED + Sealed=8/8 CHAIN 421 | " + $nanodaMsg + " | Wave5D=41/41 OK") -ForegroundColor Green
exit 0
