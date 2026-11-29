param(
    [ValidateSet("EnterTraining", "Status", "RestoreNominal")]
    [string]$Mode = "Status"
)

$ErrorActionPreference = "Continue"

# Win32 P/Invoke for EmptyWorkingSet + EcoQoS Power Throttling + Minimized Process Launch
$win32Code = @"
using System;
using System.Runtime.InteropServices;

namespace OmegaStageBGovernor {
    public static class NativeMethods {
        [DllImport("psapi.dll", SetLastError = true)]
        public static extern bool EmptyWorkingSet(IntPtr hProcess);

        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool SetProcessInformation(
            IntPtr hProcess,
            int ProcessInformationClass,
            ref PROCESS_POWER_THROTTLING_STATE ProcessInformation,
            uint ProcessInformationSize
        );

        [StructLayout(LayoutKind.Sequential)]
        public struct PROCESS_POWER_THROTTLING_STATE {
            public uint Version;
            public uint ControlMask;
            public uint StateMask;
        }

        public static bool SetEcoQoS(IntPtr hProcess, bool enable) {
            var state = new PROCESS_POWER_THROTTLING_STATE {
                Version = 1,
                ControlMask = 0x1, // PROCESS_POWER_THROTTLING_EXECUTION_SPEED
                StateMask = enable ? 0x1u : 0x0u
            };
            // ProcessPowerThrottling = 4
            return SetProcessInformation(hProcess, 4, ref state, (uint)Marshal.SizeOf(state));
        }
    }
}
"@

Add-Type -TypeDefinition $win32Code -ErrorAction SilentlyContinue

# Protected Sovereign & Antigravity Processes (NEVER closed, NEVER parked on EcoQoS)
$ProtectedProcesses = @(
    "Antigravity",
    "language_server_windows_x64",
    "language_server",
    "node",
    "v31_swarm",
    "deno",
    "cloudflared",
    "adb",
    "ssh",
    "OmegaTensor",
    "OmegaShell",
    "OmegaBrowser",
    "OmegaForge",
    "OmegaSteg",
    "SovereignCockpitHUD",
    "cargo",
    "rustc",
    "lean"
)

# VRAM / Background Hogs cleanly closed during EnterTraining
$VramHogProcesses = @(
    "steam",
    "steamwebhelper",
    "PhoneExperienceHost",
    "CrossDeviceResume",
    "GameBar",
    "GameBarFTServer",
    "XboxPcApp"
)

# 8 Visual/Audio DirectCompute Omega Lab Stations kept OFF during GPU Training
$ParkedGpuStations = @(
    "OmegaMirror",
    "OmegaAV",
    "OmegaSynth",
    "OmegaSonar",
    "OmegaPenrose",
    "OmegaPocket",
    "OmegaBraidRE",
    "OmegaEngine"
)

# 5 Active Helper Omega Lab Stations woken minimized (<85 MB combined RAM, 0% GPU)
$ActiveHelperStations = @(
    @{ Name = "OmegaTensor";  Port = 19791; Health = "/api/status"; Exe = "E:\Omega_standalone_developments\13_omega_tensor\OmegaTensor.exe" },
    @{ Name = "OmegaShell";   Port = 19781; Health = "/api/tuner";  Exe = "E:\Omega_standalone_developments\10_omega_shell\OmegaShell.exe" },
    @{ Name = "OmegaBrowser"; Port = 9778;  Health = "/api/status"; Exe = "E:\Omega_standalone_developments\02_omega_browser\OmegaBrowser.exe" },
    @{ Name = "OmegaForge";   Port = 19780; Health = "/api/tools";  Exe = "E:\Omega_standalone_developments\09_omega_forge\OmegaForge.exe" },
    @{ Name = "OmegaSteg";    Port = 19786; Health = "/api/sec/status"; Exe = "E:\Omega_standalone_developments\08_omega_steg\OmegaSteg.exe" }
)

# Background non-essential processes safe to park on E-cores (0x0F00) + EcoQoS + EmptyWorkingSet
$EcoParkCandidates = @(
    "SearchHost",
    "SearchIndexer",
    "StartMenuExperienceHost",
    "Widgets",
    "WidgetService",
    "OneDrive",
    "NVIDIA Overlay",
    "Nahimic3",
    "NahimicSvc64",
    "msedgewebview2",
    "YourPhone"
)

function Ensure-AdbAndAvfForwards {
    $adbExe = if (Get-Command adb -ErrorAction SilentlyContinue) { "adb" } else { "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" }
    if (-not (Test-Path $adbExe) -and -not (Get-Command $adbExe -ErrorAction SilentlyContinue)) { return }
    $devs = & $adbExe devices -l 2>$null
    foreach ($line in $devs) {
        if ($line -match '^(\S+)\s+device\s+.*model:Pixel_10\b') {
            $s = $Matches[1]
            & $adbExe -s $s forward tcp:19788 tcp:19788 2>$null | Out-Null
            & $adbExe -s $s forward tcp:19789 tcp:19789 2>$null | Out-Null
            & $adbExe -s $s forward tcp:22222 tcp:2222  2>$null | Out-Null
        } elseif ($line -match '^(\S+)\s+device\s+.*model:Pixel_8\b') {
            $s = $Matches[1]
            & $adbExe -s $s forward tcp:19792 tcp:19792 2>$null | Out-Null
            & $adbExe -s $s forward tcp:19793 tcp:19793 2>$null | Out-Null
            & $adbExe -s $s forward tcp:22223 tcp:2222  2>$null | Out-Null
            & $adbExe -s $s forward tcp:22232 tcp:2222  2>$null | Out-Null
        }
    }
}

if ($Mode -eq "EnterTraining") {
    Write-Host "[STAGE-B GOVERNOR] Entering High-VRAM / Hybrid P-Core Training Mode..."

    # 1. Close VRAM hogs + ensure 3D/Audio DirectCompute stations are parked OFF
    foreach ($hog in ($VramHogProcesses + $ParkedGpuStations)) {
        Get-Process -Name $hog -ErrorAction SilentlyContinue | ForEach-Object {
            Write-Host "  Stopping GPU/VRAM consumer: $($_.ProcessName) (PID $($_.Id))"
            Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
        }
    }

    # 2. Ensure ADB + Dual-AVF SSH port forwards (:22222 & :22223)
    Ensure-AdbAndAvfForwards

    # 3. Wake the 5 Active Helper Stations minimized (WindowStyle Minimized -> 0% foreground GPU contention)
    foreach ($st in $ActiveHelperStations) {
        $running = Get-Process -Name $st.Name -ErrorAction SilentlyContinue
        if (-not $running -and (Test-Path $st.Exe)) {
            $workDir = Split-Path -Parent $st.Exe
            Start-Process -FilePath $st.Exe -WorkingDirectory $workDir -WindowStyle Minimized | Out-Null
            Write-Host "  Woke station minimized: $($st.Name) (:$($st.Port))"
        }
    }
    Start-Sleep -Milliseconds 900

    # 4. Pin v31_swarm to i5-12450HX P-Cores (0x00FF = logical CPUs 0..7) & AboveNormal priority
    Get-Process -Name "v31_swarm" -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            $_.ProcessorAffinity = [IntPtr]0x00FF
            $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::AboveNormal
            [void][OmegaStageBGovernor.NativeMethods]::SetEcoQoS($_.Handle, $false)
        } catch {}
    }

    # 5. Park non-critical background processes onto E-Cores (0x0F00 = logical CPUs 8..11) + EcoQoS
    foreach ($cand in $EcoParkCandidates) {
        if ($ProtectedProcesses -contains $cand) { continue }
        Get-Process -Name $cand -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                $_.ProcessorAffinity = [IntPtr]0x0F00
                $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Idle
                [void][OmegaStageBGovernor.NativeMethods]::SetEcoQoS($_.Handle, $true)
                [void][OmegaStageBGovernor.NativeMethods]::EmptyWorkingSet($_.Handle)
            } catch {}
        }
    }

    # 6. Non-destructive EmptyWorkingSet trim on cold IDE caches (keeps processes 100% alive & responsive)
    foreach ($trimTarget in @("language_server_windows_x64", "language_server", "chrome", "msedge")) {
        Get-Process -Name $trimTarget -ErrorAction SilentlyContinue | ForEach-Object {
            try { [void][OmegaStageBGovernor.NativeMethods]::EmptyWorkingSet($_.Handle) } catch {}
        }
    }
    Start-Sleep -Milliseconds 400
}
elseif ($Mode -eq "RestoreNominal") {
    Write-Host "[STAGE-B GOVERNOR] Restoring all host affinities & QoS to Windows default (0x0FFF)..."
    foreach ($cand in ($EcoParkCandidates + @("v31_swarm"))) {
        Get-Process -Name $cand -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                $_.ProcessorAffinity = [IntPtr]0x0FFF
                $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Normal
                [void][OmegaStageBGovernor.NativeMethods]::SetEcoQoS($_.Handle, $false)
            } catch {}
        }
    }
}

# Report Live Measured Status JSON + Summary
$gpuCsv = (& nvidia-smi --query-gpu=memory.total,memory.used,memory.free,temperature.gpu,power.draw --format=csv,noheader,nounits 2>$null) -split ','
$vramTotalMb = if ($gpuCsv.Count -ge 1) { [int]$gpuCsv[0].Trim() } else { 0 }
$vramUsedMb  = if ($gpuCsv.Count -ge 2) { [int]$gpuCsv[1].Trim() } else { 0 }
$vramFreeMb  = if ($gpuCsv.Count -ge 3) { [int]$gpuCsv[2].Trim() } else { 0 }
$gpuTempC    = if ($gpuCsv.Count -ge 4) { [int]$gpuCsv[3].Trim() } else { 0 }
$gpuPowerW   = if ($gpuCsv.Count -ge 5) { [double]$gpuCsv[4].Trim() } else { 0.0 }

$os = Get-CimInstance Win32_OperatingSystem
$ddr5FreeGb  = [math]::Round($os.FreePhysicalMemory / 1MB, 2)
$ddr5TotalGb = [math]::Round($os.TotalVisibleMemorySize / 1MB, 2)

$stationReport = @()
foreach ($st in $ActiveHelperStations) {
    $ok = $false
    try {
        $r = Invoke-WebRequest -Uri "http://127.0.0.1:$($st.Port)$($st.Health)" -UseBasicParsing -TimeoutSec 2 -ErrorAction Stop
        $ok = ($r.StatusCode -eq 200)
    } catch {}
    $stationReport += [PSCustomObject]@{
        station = $st.Name
        port    = $st.Port
        online  = $ok
    }
}

$parkedAlive = @(Get-Process -Name $ParkedGpuStations -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ProcessName -Unique)

$summary = [ordered]@{
    mode                     = $Mode
    timestamp_utc            = [DateTime]::UtcNow.ToString("o")
    rtx3050_vram_total_mb    = $vramTotalMb
    rtx3050_vram_used_mb     = $vramUsedMb
    rtx3050_vram_free_mb     = $vramFreeMb
    rtx3050_temp_c           = $gpuTempC
    rtx3050_power_w          = $gpuPowerW
    host_ddr5_free_gb        = $ddr5FreeGb
    host_ddr5_total_gb       = $ddr5TotalGb
    active_5_stations        = $stationReport
    parked_8_gpu_stations_on = $parkedAlive.Count
}

$summary | ConvertTo-Json -Depth 4
