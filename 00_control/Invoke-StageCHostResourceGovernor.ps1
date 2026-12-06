# 00_control\Invoke-StageCHostResourceGovernor.ps1
# ACT-Omega Net v75.0.0 -- Reversible Host CPU/VRAM Resource Governor for Stage C 184M Training
# Keeps :8097 API/MCP, :5173 HUD, :5439 PGWire, :8095 Coordinator, :8099 Gateway, and ADB/AVF tunnels 100% live!

param(
    [ValidateSet("EnterTraining", "ExitTraining", "Status")]
    [string]$Mode = "Status"
)

$ErrorActionPreference = "Continue"

function Set-CurlDownloadAffinityECores {
    $curls = Get-Process -Name "curl" -ErrorAction SilentlyContinue
    $pinned = 0
    foreach ($p in $curls) {
        try {
            $p.ProcessorAffinity = [IntPtr]0x0F00
            $p.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::BelowNormal
            $pinned++
        } catch {}
    }
    return $pinned
}

if ($Mode -eq "EnterTraining") {
    $pinned = Set-CurlDownloadAffinityECores
    $tray = Get-Process -Name "SovereignCockpitHUD" -ErrorAction SilentlyContinue
    $stoppedTray = $false
    if ($tray) {
        Stop-Process -Name "SovereignCockpitHUD" -Force -ErrorAction SilentlyContinue
        $stoppedTray = $true
    }
    Write-Host "[STAGE-C-GOVERNOR] Mode=EnterTraining | PinnedCurlECores=$pinned | PausedTrayOverlay=$stoppedTray"
} elseif ($Mode -eq "ExitTraining") {
    $trayExe = "C:\sovereign_manifold_v31\00_control\SovereignCockpitHUD.exe"
    $restarted = $false
    if ((Test-Path $trayExe) -and -not (Get-Process -Name "SovereignCockpitHUD" -ErrorAction SilentlyContinue)) {
        Start-Process -FilePath $trayExe -WindowStyle Minimized | Out-Null
        $restarted = $true
    }
    Write-Host "[STAGE-C-GOVERNOR] Mode=ExitTraining | RestoredTrayOverlay=$restarted"
} else {
    $pinned = Set-CurlDownloadAffinityECores
    Write-Host "[STAGE-C-GOVERNOR] Mode=Status | ActiveCurlECores=$pinned"
}
