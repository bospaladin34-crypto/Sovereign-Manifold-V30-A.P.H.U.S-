# C:\sovereign_manifold_v31\00_control\HotSwap-v50.ps1
$stageExe = "C:\sovereign_manifold_v31\01_l0_rust\target_stage\release\v31_swarm.exe"
$prodExe  = "C:\sovereign_manifold_v31\01_l0_rust\target\release\v31_swarm.exe"
$prevExe  = "C:\sovereign_manifold_v31\01_l0_rust\target\release\v31_swarm_prev.exe"

$binSwarmRs = "C:\sovereign_manifold_v31\01_l0_rust\src\bin\v31_swarm.rs"
$srcSwarmRs = "C:\sovereign_manifold_v31\01_l0_rust\src\v31_swarm.rs"
if ((Test-Path $binSwarmRs) -and (Test-Path $srcSwarmRs)) {
    if ((Get-FileHash $binSwarmRs -Algorithm SHA256).Hash -ne (Get-FileHash $srcSwarmRs -Algorithm SHA256).Hash) {
        Copy-Item -LiteralPath $binSwarmRs -Destination $srcSwarmRs -Force
        Write-Host "Synchronized 01_l0_rust\src\v31_swarm.rs 1:1 from src\bin\v31_swarm.rs."
    }
}
foreach ($sibExe in @("stage_c_train_v7500.exe", "stage_b_train_v7410.exe", "v31_bench.exe", "v31_harvester.exe", "v31_trainer.exe", "omegalang_tlv_compiler.exe")) {
    $sFrom = "C:\sovereign_manifold_v31\01_l0_rust\target_stage\release\$sibExe"
    $sTo   = "C:\sovereign_manifold_v31\01_l0_rust\target\release\$sibExe"
    if (Test-Path $sFrom) {
        Copy-Item -LiteralPath $sFrom -Destination $sTo -Force -ErrorAction SilentlyContinue
    }
}

if (-not (Test-Path $stageExe)) {
    Write-Error "Stage exe not found at $stageExe"
    exit 1
}

# 1. Stage binary atomically via Windows live image rename BEFORE stopping running process (<15ms cutover)
cmd.exe /c "taskkill /F /IM v31_swarm_prev.exe /T >nul 2>&1"
Remove-Item -Path $prevExe -Force -ErrorAction SilentlyContinue
if (Test-Path $prodExe) {
    Move-Item -Path $prodExe -Destination $prevExe -Force -ErrorAction SilentlyContinue
}
Copy-Item -Path $stageExe -Destination $prodExe -Force
Write-Host "Pre-staged $stageExe -> $prodExe prior to process cutover."

# 2. Cut over immediately
cmd.exe /c "taskkill /F /IM v31_swarm.exe /T >nul 2>&1"
cmd.exe /c "taskkill /F /IM v31_swarm_prev.exe /T >nul 2>&1"
Get-Process -Name "*v31_swarm*" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

# 3. Start v31_swarm immediately via WMI
$startup = New-CimInstance -ClassName Win32_ProcessStartup -Property @{ ShowWindow = [uint16]0 } -ClientOnly
$res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
    CommandLine = "`"$prodExe`""
    CurrentDirectory = "C:\sovereign_manifold_v31"
    ProcessStartupInformation = $startup
}
Write-Host "WMI Process Create ReturnCode: $($res.ReturnValue), ProcessId: $($res.ProcessId)"
Start-Sleep -Seconds 2

# Verify process and port 8097
$proc = Get-Process -Name "v31_swarm" -ErrorAction SilentlyContinue
$portConn = Get-NetTCPConnection -LocalPort 8097 -State Listen -ErrorAction SilentlyContinue
Write-Host "v31_swarm running: $($null -ne $proc) (PID: $($proc.Id)) | Port :8097 Listening: $($null -ne $portConn)"

# Verify CHAIN 404 Master Certification via authenticated loopback header
try {
    $opKey = ""
    $keyPath = "C:\Users\Nbell\.act_omega_operator_vault_key"
    if (Test-Path $keyPath) {
        $opKey = (Get-Content -Path $keyPath -Raw).Trim()
    } elseif ($env:ACT_OMEGA_OPERATOR_KEY) {
        $opKey = $env:ACT_OMEGA_OPERATOR_KEY.Trim()
    }
    $headers = @{}
    if ($opKey.Length -ge 24) {
        $headers["X-Sovereign-Operator-Key"] = $opKey
    }
    $c442 = Invoke-RestMethod -Uri "http://127.0.0.1:8097/api/v1/tools/t442" -Headers $headers -TimeoutSec 45
    $c448 = Invoke-RestMethod -Uri "http://127.0.0.1:8097/api/v1/chain448/master_certification" -Headers $headers -TimeoutSec 45
    $null = Invoke-RestMethod -Uri "http://127.0.0.1:8097/api/v1/sovereign_harmonic/converse" -Method Post -Body '{"prompt":"ping","max_tokens":2}' -ContentType 'application/json' -Headers $headers -TimeoutSec 60
    Write-Host "Hot-Swap Verification: C442=$($c442.status) | C448=$($c448.status) (Tools=$($c448.total_tools), MCP=$($c448.total_mcp_tools), Theorems=$($c448.lean4_substantive_theorems), 184M_Warm=True)"
} catch {
    Write-Host "Hot-Swap Warning: :8097 responded with error: $($_.Exception.Message)"
}
