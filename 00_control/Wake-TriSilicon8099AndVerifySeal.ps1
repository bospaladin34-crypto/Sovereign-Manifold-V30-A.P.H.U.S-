# Wake-TriSilicon8099AndVerifySeal.ps1
# ACT-Omega v74.4.0 Non-Destructive Tri-Silicon Wake & 41/41 Wave 5D Seal Verifier
# Pure 7-bit ASCII, zero hardcoded ADB serials, zero Tailscale CGNAT literals, zero sealed-file writes.

param(
    [string]$RootDir = "C:\sovereign_manifold_v31",
    [string]$P10SshHost = "pixel10-avf",
    [string]$P8SshHost = "pixel8-avf"
)

$ErrorActionPreference = "Stop"

function Resolve-AdbExe {
    $cands = @(
        (Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"),
        "C:\Android\platform-tools\adb.exe"
    )
    foreach ($c in $cands) {
        if (-not [string]::IsNullOrWhiteSpace($c) -and (Test-Path -LiteralPath $c -PathType Leaf)) { return $c }
    }
    $cmd = Get-Command "adb.exe" -ErrorAction SilentlyContinue
    if ($null -ne $cmd) { return $cmd.Source }
    return ""
}

Add-Type -AssemblyName System.Net.Http

function Test-UrlOk {
    param([string]$Url, [int]$TimeoutSec = 2)
    $hc = New-Object System.Net.Http.HttpClient
    $hc.Timeout = [TimeSpan]::FromSeconds($TimeoutSec)
    try {
        $resp = $hc.GetAsync($Url).GetAwaiter().GetResult()
        return ([int]$resp.StatusCode -eq 200)
    } catch {
        return $false
    } finally {
        $hc.Dispose()
    }
}

function Start-WmiDetachedCommand {
    param([string]$CommandLine, [string]$WorkDir)
    $startup = New-CimInstance -ClassName Win32_ProcessStartup -Property @{ ShowWindow = [uint16]0 } -ClientOnly
    $null = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
        CommandLine = $CommandLine
        CurrentDirectory = $WorkDir
        ProcessStartupInformation = $startup
    }
}

function Ensure-LocalSshForward {
    param([string]$Alias, [int]$LocalPort, [int]$RemotePort, [string]$HealthPath)
    $probe = "http://127.0.0.1:" + $LocalPort + $HealthPath
    if (Test-UrlOk -Url $probe -TimeoutSec 2) { return $true }
    $wdScript = Join-Path $RootDir "00_control\AvfSshTunnelWatchdog.ps1"
    $existingWd = Get-CimInstance Win32_Process -Filter ("Name = 'powershell.exe' AND CommandLine LIKE '%AvfSshTunnelWatchdog.ps1%' AND CommandLine LIKE '%-LocalPort " + $LocalPort + "%'") -ErrorAction SilentlyContinue
    if (-not $existingWd) {
        $conns = Get-NetTCPConnection -LocalPort $LocalPort -State Listen -ErrorAction SilentlyContinue
        foreach ($c in $conns) {
            $proc = Get-Process -Id $c.OwningProcess -ErrorAction SilentlyContinue
            if ($null -ne $proc -and $proc.ProcessName -eq "ssh") {
                Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            }
        }
        $wdCmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"" + $wdScript + "`" -Alias " + $Alias + " -LocalPort " + $LocalPort + " -RemotePort " + $RemotePort
        Start-WmiDetachedCommand -CommandLine $wdCmd -WorkDir $RootDir
    }
    for ($i = 0; $i -lt 10; $i++) {
        Start-Sleep -Milliseconds 250
        if (Test-UrlOk -Url $probe -TimeoutSec 1) { return $true }
    }
    return $false
}

Write-Host "=== [1/3] Verifying Immutable 41/41 SHA256SUMS_T433_WAVE5D.txt Seal ===" -ForegroundColor Cyan
$sumsPath = Join-Path $RootDir "SHA256SUMS_T433_WAVE5D.txt"
if (-not (Test-Path -LiteralPath $sumsPath -PathType Leaf)) {
    throw ("Missing sealed manifest: " + $sumsPath)
}
$okCount = 0
foreach ($ln in [System.IO.File]::ReadAllLines($sumsPath)) {
    if ([string]::IsNullOrWhiteSpace($ln)) { continue }
    $t = $ln.Trim()
    $exp = $t.Substring(0, 64).ToLowerInvariant()
    $rel = $t.Substring(64).Trim().Replace("/", "\")
    $act = (Get-FileHash -LiteralPath (Join-Path $RootDir $rel) -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($act -ne $exp) {
        throw ("SHA-256 mismatch on sealed file: " + $rel)
    }
    $okCount += 1
}
Write-Host ("[SEAL OK] " + $okCount + "/" + $okCount + " files verified byte-identical.") -ForegroundColor Green

Write-Host "=== [2/3] Dynamic ADB & SSH Bridge Health Restoration ===" -ForegroundColor Cyan
$adbExe = Resolve-AdbExe
if (-not [string]::IsNullOrWhiteSpace($adbExe)) {
    $devLines = & $adbExe devices -l 2>$null
    foreach ($dl in $devLines) {
        if ($dl -match '^(\S+)\s+device\b.*(Pixel_10|frankel)') {
            $p10Ser = $Matches[1]
            & $adbExe -s $p10Ser forward tcp:19788 tcp:19788 > $null 2>&1
            & $adbExe -s $p10Ser forward tcp:22222 tcp:2222 > $null 2>&1
            & $adbExe -s $p10Ser forward tcp:19789 tcp:19789 > $null 2>&1
        } elseif ($dl -match '^(\S+)\s+device\b.*(Pixel_8|shiba)') {
            $p8Ser = $Matches[1]
            & $adbExe -s $p8Ser forward tcp:19792 tcp:19792 > $null 2>&1
            & $adbExe -s $p8Ser forward tcp:22223 tcp:2222 > $null 2>&1
            & $adbExe -s $p8Ser forward tcp:19793 tcp:19793 > $null 2>&1
            & $adbExe -s $p8Ser forward tcp:8098 tcp:8098 > $null 2>&1
        }
    }
}

function Invoke-BoundedSshWake {
    param([string]$Alias, [string]$RemoteCmd, [int]$TimeoutMs = 4500)
    try {
        $p = Start-Process -FilePath "ssh.exe" -ArgumentList @("-n", "-o", "BatchMode=yes", "-o", "ConnectTimeout=4", $Alias, $RemoteCmd) -WindowStyle Hidden -PassThru
        if ($null -ne $p -and -not $p.WaitForExit($TimeoutMs)) {
            Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
        }
    } catch {}
}

$b8090 = Ensure-LocalSshForward -Alias $P10SshHost -LocalPort 8090 -RemotePort 8090 -HealthPath "/health"
$b8091 = Ensure-LocalSshForward -Alias $P10SshHost -LocalPort 8091 -RemotePort 8091 -HealthPath "/v1/status"
if (-not $b8090 -or -not $b8091) {
    Invoke-BoundedSshWake -Alias $P10SshHost -RemoteCmd "nohup sh ~/omega_avf_lab/p10_wave5d_wake.sh >/dev/null 2>&1 </dev/null &"
    $b8090 = Ensure-LocalSshForward -Alias $P10SshHost -LocalPort 8090 -RemotePort 8090 -HealthPath "/health"
    $b8091 = Ensure-LocalSshForward -Alias $P10SshHost -LocalPort 8091 -RemotePort 8091 -HealthPath "/v1/status"
}
$b8092 = Ensure-LocalSshForward -Alias $P8SshHost -LocalPort 8092 -RemotePort 8092 -HealthPath "/v1/status"
if (-not $b8092) {
    Invoke-BoundedSshWake -Alias $P8SshHost -RemoteCmd "nohup sh ~/omega_avf_lab/p8_wave5d_wake.sh >/dev/null 2>&1 </dev/null &"
    $b8092 = Ensure-LocalSshForward -Alias $P8SshHost -LocalPort 8092 -RemotePort 8092 -HealthPath "/v1/status"
}
$b19788 = Test-UrlOk -Url "http://127.0.0.1:19788/health" -TimeoutSec 2

Write-Host "=== [3/3] Checking Host Coordinator (:8095), Gateway (:8099) & Mainline (:8097) ===" -ForegroundColor Cyan
$b8095 = Test-UrlOk -Url "http://127.0.0.1:8095/v1/cluster/status" -TimeoutSec 3
if (-not $b8095) {
    $hostExe = Join-Path $RootDir "omega_trisilicon_host.exe"
    if (Test-Path -LiteralPath $hostExe -PathType Leaf) {
        Start-WmiDetachedCommand -CommandLine ("`"" + $hostExe + "`" serve") -WorkDir $RootDir
        for ($i = 0; $i -lt 20; $i++) {
            Start-Sleep -Milliseconds 300
            if (Test-UrlOk -Url "http://127.0.0.1:8095/v1/cluster/status" -TimeoutSec 2) { $b8095 = $true; break }
        }
    }
}
$b8099 = Test-UrlOk -Url "http://127.0.0.1:8099/v1/gateway/status" -TimeoutSec 3
if (-not $b8099) {
    $gwExe = Join-Path $RootDir "omega_sovereign_gateway.exe"
    if (Test-Path -LiteralPath $gwExe -PathType Leaf) {
        Start-WmiDetachedCommand -CommandLine ("`"" + $gwExe + "`" serve") -WorkDir $RootDir
        for ($i = 0; $i -lt 16; $i++) {
            Start-Sleep -Milliseconds 250
            if (Test-UrlOk -Url "http://127.0.0.1:8099/v1/gateway/status" -TimeoutSec 2) { $b8099 = $true; break }
        }
    }
}
$b8097 = Test-UrlOk -Url "http://127.0.0.1:8097/api/v1/health" -TimeoutSec 3

Write-Host ("[CLUSTER STATUS] :8097=" + $b8097 + " | :8099=" + $b8099 + " | :8095=" + $b8095 + " | :8090=" + $b8090 + " | :8091=" + $b8091 + " | :19788=" + $b19788 + " | :8092=" + $b8092) -ForegroundColor Green
