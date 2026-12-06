# =============================================================================
# ACT-OMEGA NET v75.0.0 -- STAGE C FULL-CLUSTER TRAINING RESOURCE GOVERNOR
# Orchestrates Anchor-1 (RTX 3050 6GB sm_86 + i5-12450HX P/E Hybrid Split +
# :8095/:8099/:8097 + 5 Minimized Omega Lab Stations), Pixel 10 (:8090 Gemma 4
# + :8091 PowerVR + :19788 4.543 TOPS buenos TPU + :22222 8c Debian AVF), and
# Pixel 8 (:8092 Mali-G715 SG=16 + :22223 9c Debian AVF).
# Strict 7-bit ASCII, Zero Hardcoded ADB Serials, Zero Tailscale IP Literals.
# Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
# =============================================================================
[CmdletBinding()]
param(
    [ValidateSet("EnterTraining", "Status", "RestoreNominal")]
    [string]$Mode = "Status",
    [string]$RepoRoot = "C:\sovereign_manifold_v31"
)

$ErrorActionPreference = "Continue"

$win32Code = @"
using System;
using System.Runtime.InteropServices;

namespace OmegaStageCGovernor {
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
                ControlMask = 0x1,
                StateMask = enable ? 0x1u : 0x0u
            };
            return SetProcessInformation(hProcess, 4, ref state, (uint)Marshal.SizeOf(state));
        }
    }
}
"@

Add-Type -TypeDefinition $win32Code -ErrorAction SilentlyContinue

# Protected Sovereign, Cluster & Antigravity Processes (NEVER closed, NEVER parked on EcoQoS)
$ProtectedProcesses = @(
    "Antigravity",
    "language_server_windows_x64",
    "language_server",
    "node",
    "v31_swarm",
    "omega_trisilicon_host",
    "omega_sovereign_gateway",
    "deno",
    "duckdb",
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
    "lean",
    "nanoda_bin",
    "stage_b_train_v7410",
    "stage_c_train_v7500"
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
    @{ Name = "OmegaTensor";  Port = 19791; Health = "/api/status";     Exe = "E:\Omega_standalone_developments\13_omega_tensor\OmegaTensor.exe" },
    @{ Name = "OmegaShell";   Port = 19781; Health = "/api/tuner";      Exe = "E:\Omega_standalone_developments\10_omega_shell\OmegaShell.exe" },
    @{ Name = "OmegaBrowser"; Port = 9778;  Health = "/api/status";     Exe = "E:\Omega_standalone_developments\02_omega_browser\OmegaBrowser.exe" },
    @{ Name = "OmegaForge";   Port = 19780; Health = "/api/tools";      Exe = "E:\Omega_standalone_developments\09_omega_forge\OmegaForge.exe" },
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

function Test-PortFast {
    param([int]$Port, [int]$TimeoutMs = 300)
    try {
        $tc = New-Object System.Net.Sockets.TcpClient
        $ar = $tc.BeginConnect("127.0.0.1", $Port, $null, $null)
        $ok = ($ar.AsyncWaitHandle.WaitOne($TimeoutMs, $false) -and $tc.Connected)
        $tc.Close()
        return $ok
    } catch {
        return $false
    }
}

if ($Mode -eq "EnterTraining") {
    Write-Output "[STAGE-C GOVERNOR] Entering Full-Cluster Tri-Silicon + Dual-AVF Training Mode..."

    foreach ($hog in ($VramHogProcesses + $ParkedGpuStations)) {
        Get-Process -Name $hog -ErrorAction SilentlyContinue | ForEach-Object {
            Write-Output ("  Stopping GPU/VRAM consumer: " + $_.ProcessName + " (PID " + $_.Id + ")")
            Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
        }
    }

    $wakeScript = Join-Path $RepoRoot "00_control\Wake-TriSilicon8099AndVerifySeal.ps1"
    if (Test-Path -LiteralPath $wakeScript -PathType Leaf) {
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File $wakeScript | Out-Null
    }

    foreach ($st in $ActiveHelperStations) {
        $running = Get-Process -Name $st.Name -ErrorAction SilentlyContinue
        if (-not $running -and (Test-Path -LiteralPath $st.Exe -PathType Leaf)) {
            $workDir = Split-Path -Parent $st.Exe
            Start-Process -FilePath $st.Exe -WorkingDirectory $workDir -WindowStyle Minimized | Out-Null
            Write-Output ("  Woke station minimized: " + $st.Name + " (:" + $st.Port + ")")
        }
    }

    # Pin core compute daemons onto Golden Cove P-Cores (0x00FF) at AboveNormal priority
    foreach ($pCoreProc in @("v31_swarm", "omega_trisilicon_host", "omega_sovereign_gateway", "stage_b_train_v7410", "stage_c_train_v7500")) {
        Get-Process -Name $pCoreProc -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                $_.ProcessorAffinity = [IntPtr]0x00FF
                $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::AboveNormal
            } catch {}
        }
    }

    # Park background candidates onto Gracemont E-Cores (0x0F00) + EcoQoS + EmptyWorkingSet
    foreach ($eco in $EcoParkCandidates) {
        Get-Process -Name $eco -ErrorAction SilentlyContinue | ForEach-Object {
            if ($ProtectedProcesses -notcontains $_.ProcessName) {
                try {
                    $_.ProcessorAffinity = [IntPtr]0x0F00
                    $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Idle
                    $null = [OmegaStageCGovernor.NativeMethods]::SetEcoQoS($_.Handle, $true)
                    $null = [OmegaStageCGovernor.NativeMethods]::EmptyWorkingSet($_.Handle)
                } catch {}
            }
        }
    }
    Start-Sleep -Milliseconds 600
} elseif ($Mode -eq "RestoreNominal") {
    Write-Output "[STAGE-C GOVERNOR] Restoring nominal all-core affinity (0x0FFF)..."
    foreach ($proc in ($EcoParkCandidates + @("v31_swarm", "omega_trisilicon_host", "omega_sovereign_gateway"))) {
        Get-Process -Name $proc -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                $_.ProcessorAffinity = [IntPtr]0x0FFF
                $_.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Normal
                $null = [OmegaStageCGovernor.NativeMethods]::SetEcoQoS($_.Handle, $false)
            } catch {}
        }
    }
}

$vramCsv = (& nvidia-smi --query-gpu=memory.free,memory.total,temperature.gpu --format=csv,noheader,nounits 2>$null)
$osMem = Get-CimInstance Win32_OperatingSystem
$freeRamGiB = [math]::Round(($osMem.FreePhysicalMemory / 1048576.0), 2)
$cFreeGiB = [math]::Round(((Get-PSDrive C).Free / 1GB), 2)
$eFreeGiB = [math]::Round(((Get-PSDrive E).Free / 1GB), 2)
$fFreeGiB = [math]::Round(((Get-PSDrive F).Free / 1GB), 2)

$portSummary = @()
foreach ($pt in @(8097, 8095, 8099, 5439, 8090, 8091, 8092, 19788, 19791, 22222, 22223)) {
    $stTxt = if (Test-PortFast -Port $pt) { "ON" } else { "OFF" }
    $portSummary += (":" + $pt + "=" + $stTxt)
}

Write-Output ("[STAGE-C-CLUSTER-STATUS] mode=" + $Mode + " vram_free_total_temp='" + $vramCsv + "' ram_free_gib=" + $freeRamGiB + " disk_free_gib(C/E/F)=" + $cFreeGiB + "/" + $eFreeGiB + "/" + $fFreeGiB)
Write-Output ("[STAGE-C-PORT-MATRIX] " + ($portSummary -join " | "))
