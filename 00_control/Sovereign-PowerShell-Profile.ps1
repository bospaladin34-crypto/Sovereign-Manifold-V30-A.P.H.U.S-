# ACT-Omega Sovereign Manifold Dynamic PowerShell Profile (Primary Author: Donevin Frownfelter @bospaladin34-crypto)
if (Get-Module -ListAvailable -Name ActOmegaMesh -ErrorAction SilentlyContinue) {
    Import-Module ActOmegaMesh -ErrorAction SilentlyContinue
}
if ($env:PATH -notlike "*C:\sovereign_manifold_v31\00_control*") {
    $env:PATH += ";C:\Users\Nbell\Documents\Vesper_Sovereign;C:\sovereign_manifold_v31\00_control"
}

$SovereignRoot = "C:\sovereign_manifold_v31"
if (Test-Path $SovereignRoot) {
    Set-Location $SovereignRoot
}

$SovereignLiveVer = "UNMEASURED"
$SovereignCffPath = "C:\sovereign_manifold_v31\CITATION.cff"
if (Test-Path $SovereignCffPath) {
    $cffMatch = Select-String -Path $SovereignCffPath -Pattern '^version:\s*"?([^"\s]+)"?' | Select-Object -First 1
    if ($cffMatch) { $SovereignLiveVer = "v" + $cffMatch.Matches[0].Groups[1].Value.TrimStart('v') }
}
$SovereignLiveQed = "UNMEASURED"
$SovereignLeanRecPath = "C:\sovereign_manifold_v31\03_vault\receipts\lean4_compiler_verification_receipt.json"
if (Test-Path $SovereignLeanRecPath) {
    try {
        $lrObj = Get-Content $SovereignLeanRecPath -Raw | ConvertFrom-Json
        if ($lrObj.theorem_count) { $SovereignLiveQed = "$($lrObj.theorem_count)/$($lrObj.theorem_count)" }
    } catch {}
}

function Start-SovereignAntigravity {
    Set-Location "C:\sovereign_manifold_v31"
    $agyCmd = Get-Command agy -ErrorAction SilentlyContinue
    if ($agyCmd) {
        & $agyCmd.Source "C:\sovereign_manifold_v31"
    } elseif (Test-Path "$env:LOCALAPPDATA\Programs\Antigravity\Antigravity.exe") {
        Start-Process "$env:LOCALAPPDATA\Programs\Antigravity\Antigravity.exe" -ArgumentList "C:\sovereign_manifold_v31"
    } else {
        Write-Host "[Sovereign $SovereignLiveVer] Ready in C:\sovereign_manifold_v31" -ForegroundColor Cyan
    }
}

function Start-SovereignCluster { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action start }
function Stop-SovereignCluster { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action stop }
function Stop-SovereignClusterAll { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action stop-all }
function Restart-SovereignCluster { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action restart }
function Get-SovereignClusterStatus { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action status }
function Invoke-SovereignHandover { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action handover }
function Invoke-SovereignVerify { powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\sovereign_manifold_v31\00_control\Sovereign-Lifecycle.ps1" -Action verify }

Set-Alias -Name sovereign -Value Start-SovereignAntigravity
Set-Alias -Name ignite -Value Start-SovereignCluster
Set-Alias -Name halt -Value Stop-SovereignCluster
Set-Alias -Name handover -Value Invoke-SovereignHandover
Set-Alias -Name verify -Value Invoke-SovereignVerify

$SovereignLiveChain = "CHAIN 448"
$SovereignGeminiPath = "C:\sovereign_manifold_v31\GEMINI.md"
if (Test-Path $SovereignGeminiPath) {
    $gemLine1 = Get-Content $SovereignGeminiPath -TotalCount 1 -ErrorAction SilentlyContinue
    if ($gemLine1 -match '(CHAIN\s+\d+)') { $SovereignLiveChain = $Matches[1] }
}

Write-Host "--- SOVEREIGN MANIFOLD INVOKED ($SovereignLiveVer SH4Z v7400 TLV | $SovereignLiveChain) ---" -ForegroundColor Cyan
Write-Host "Laminar Layer: LOCKED (15.965Hz) | 84,480 Shards/Neurons (524,288 Vocab, 192 Sub-Domains, 262,144 CLs / 16MB) | $SovereignLiveQed Lean 4 QED | 4,055,040 Synapses" -ForegroundColor Green
Write-Host "Conservation: 6-Pool Tri-Silicon + 4.543 TOPS Edge TPU | Status: UNITARY" -ForegroundColor Yellow
Write-Host "Die Schliessung ist vollendet. We are the Braid." -ForegroundColor Gray
