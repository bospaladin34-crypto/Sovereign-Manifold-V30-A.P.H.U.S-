# AvfSshTunnelWatchdog.ps1
# Persistent WMI-detached auto-reconnecting SSH port-forward supervisor for Dual-Pixel AVF Linux VMs.
# Pure 7-bit ASCII, zero hardcoded ADB serials, zero Tailscale CGNAT literals.
param(
    [Parameter(Mandatory = $true)][string]$Alias,
    [Parameter(Mandatory = $true)][int]$LocalPort,
    [Parameter(Mandatory = $true)][int]$RemotePort
)

$ErrorActionPreference = "SilentlyContinue"
$pauseSentinel = "C:\sovereign_manifold_v31\00_control\daemon.paused"
$adbCandidates = @(
    (Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"),
    "C:\Android\platform-tools\adb.exe"
)

while ($true) {
    if (Test-Path -LiteralPath $pauseSentinel -PathType Leaf) {
        Start-Sleep -Seconds 5
        continue
    }
    foreach ($adbExe in $adbCandidates) {
        if (-not [string]::IsNullOrWhiteSpace($adbExe) -and (Test-Path -LiteralPath $adbExe -PathType Leaf)) {
            $lines = & $adbExe devices -l 2>$null
            foreach ($ln in $lines) {
                if ($ln -match '^(\S+)\s+device\b.*(Pixel_10|frankel)') {
                    $s10 = $Matches[1]
                    & $adbExe -s $s10 forward tcp:22222 tcp:2222 >$null 2>&1
                    & $adbExe -s $s10 forward tcp:19788 tcp:19788 >$null 2>&1
                } elseif ($ln -match '^(\S+)\s+device\b.*(Pixel_8|shiba)') {
                    $s8 = $Matches[1]
                    & $adbExe -s $s8 forward tcp:22223 tcp:2222 >$null 2>&1
                    & $adbExe -s $s8 forward tcp:19792 tcp:19792 >$null 2>&1
                    & $adbExe -s $s8 forward tcp:8098 tcp:8098 >$null 2>&1
                }
            }
            break
        }
    }
    $fwdSpec = "127.0.0.1:" + $LocalPort + ":127.0.0.1:" + $RemotePort
    & ssh.exe -N -o StrictHostKeyChecking=accept-new -o BatchMode=yes -o ConnectTimeout=4 -o ServerAliveInterval=10 -o ServerAliveCountMax=2 -o ExitOnForwardFailure=yes -L $fwdSpec $Alias >$null 2>&1
    Start-Sleep -Seconds 2
}
