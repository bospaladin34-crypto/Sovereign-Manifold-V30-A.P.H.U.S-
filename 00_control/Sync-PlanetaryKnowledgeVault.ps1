# =============================================================================
# ACT-OMEGA NET v75.0.0 -- PLANETARY OFFLINE KNOWLEDGE LATTICE HARVESTER
# Pulls Track A1 OpenZIM archives (7x DevDocs + iFixit 3.3 GB) synchronously to
# E:\ with live upstream SHA-256 verification, and launches Track A2 detached
# E-core (0x0F00) resumable curl streams for Wikipedia Maxi (119 GB -> E:\),
# Project Gutenberg (206 GB -> F:\), and OpenStreetMap Planet (90 GB -> F:\).
# Strict 7-bit ASCII, Zero Python, Zero Hardcoded Hash Literals.
# Primary Author & Principal Systems Architect: Donevin Frownfelter (@bospaladin34-crypto)
# =============================================================================
[CmdletBinding()]
param(
    [ValidateSet("PullTrackA1AndStartA2", "Status", "WorkerSingleArchive")]
    [string]$Mode = "PullTrackA1AndStartA2",
    [string]$RepoRoot = "",
    [string]$WorkerUrl = "",
    [string]$WorkerChecksumUrl = "",
    [string]$WorkerDestPath = "",
    [string]$WorkerHashAlg = "SHA256"
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($RepoRoot)) {
    $RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
} else {
    $RepoRoot = (Resolve-Path $RepoRoot).Path
}

$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$CurlExe = "C:\Windows\System32\curl.exe"
$HotZimDir = "E:\Sovereign_Manifold_SSD_Vault\planetary_zim_hot"
$DevDocsDir = Join-Path $HotZimDir "devdocs"
$ColdPlanetaryDir = "F:\Sovereign_Cold_Vault\planetary_library"
$SyncLogDir = "E:\Sovereign_Manifold_SSD_Vault\logs\planetary_sync"
$ReceiptPath = Join-Path $RepoRoot "03_vault\receipts\planetary_knowledge_vault_sync_receipt.json"
$EReceiptPath = "E:\Sovereign_Manifold_SSD_Vault\receipts\planetary_knowledge_vault_sync_receipt.json"

New-Item -ItemType Directory -Path $HotZimDir, $DevDocsDir, $ColdPlanetaryDir, $SyncLogDir -Force | Out-Null

function Write-ReceiptFailClosed {
    param([string]$Path, [string]$JsonText, [bool]$IsMeasured)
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

function Fetch-UpstreamDigest {
    param([string]$ChecksumUrl, [string]$SaveSidecarPath)
    if (Test-Path -LiteralPath $SaveSidecarPath -PathType Leaf) {
        $cached = ([System.IO.File]::ReadAllText($SaveSidecarPath)).Trim()
        if ($cached -match '^([0-9a-fA-F]{32,64})\b') {
            return $Matches[1].ToLowerInvariant()
        }
    }
    $resp = (Invoke-WebRequest -Uri $ChecksumUrl -UseBasicParsing -TimeoutSec 20).Content.Trim()
    [System.IO.File]::WriteAllText($SaveSidecarPath, ($resp + "`n"), $Utf8NoBom)
    if ($resp -match '^([0-9a-fA-F]{32,64})\b') {
        return $Matches[1].ToLowerInvariant()
    }
    throw ("UNPARSEABLE_UPSTREAM_CHECKSUM: " + $ChecksumUrl)
}

function Sync-SingleArchiveVerified {
    param(
        [string]$Url,
        [string]$ChecksumUrl,
        [string]$DestPath,
        [string]$HashAlg = "SHA256",
        [bool]$PinECores = $false
    )
    if ($PinECores) {
        try {
            $curProc = [System.Diagnostics.Process]::GetCurrentProcess()
            $curProc.ProcessorAffinity = [IntPtr]0x0F00
            $curProc.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::Idle
        } catch {}
    }

    $sidecarExt = if ($HashAlg -eq "MD5") { ".md5" } else { ".sha256" }
    $sidecarPath = $DestPath + $sidecarExt
    $expectedHash = Fetch-UpstreamDigest -ChecksumUrl $ChecksumUrl -SaveSidecarPath $sidecarPath

    if (Test-Path -LiteralPath $DestPath -PathType Leaf) {
        $actExisting = (Get-FileHash -LiteralPath $DestPath -Algorithm $HashAlg).Hash.ToLowerInvariant()
        if ($actExisting -eq $expectedHash) {
            return $actExisting
        }
    }

    $partPath = $DestPath + ".part"
    & $CurlExe -L -C - --retry 40 --retry-delay 5 --connect-timeout 20 --fail -s -S -o $partPath $Url
    if ($LASTEXITCODE -ne 0) {
        throw ("CURL_DOWNLOAD_FAILED_EXIT_" + $LASTEXITCODE + ": " + $Url)
    }

    $actualHash = (Get-FileHash -LiteralPath $partPath -Algorithm $HashAlg).Hash.ToLowerInvariant()
    if ($actualHash -ne $expectedHash) {
        throw ("HASH_MISMATCH for " + $DestPath + ": expected=" + $expectedHash + " actual=" + $actualHash)
    }
    Move-Item -LiteralPath $partPath -Destination $DestPath -Force
    return $actualHash
}

if ($Mode -eq "WorkerSingleArchive") {
    $logFile = Join-Path $SyncLogDir ((Split-Path -Leaf $WorkerDestPath) + ".sync.log")
    try {
        $startMsg = "[START " + (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ") + "] " + $WorkerUrl + " -> " + $WorkerDestPath
        [System.IO.File]::AppendAllText($logFile, ($startMsg + "`n"), $Utf8NoBom)
        $digest = Sync-SingleArchiveVerified -Url $WorkerUrl -ChecksumUrl $WorkerChecksumUrl -DestPath $WorkerDestPath -HashAlg $WorkerHashAlg -PinECores $true
        $doneMsg = "[COMPLETE " + (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ") + "] verified_" + $WorkerHashAlg.ToLowerInvariant() + "=" + $digest
        [System.IO.File]::AppendAllText($logFile, ($doneMsg + "`n"), $Utf8NoBom)
        exit 0
    } catch {
        $errMsg = "[ERROR " + (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ") + "] " + $_.Exception.Message
        [System.IO.File]::AppendAllText($logFile, ($errMsg + "`n"), $Utf8NoBom)
        exit 1
    }
}

$TrackA1Manifest = @(
    @{ Name = "devdocs_en_rust_2026-10.zim";   Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_rust_2026-10.zim";   Dest = (Join-Path $DevDocsDir "devdocs_en_rust_2026-10.zim");   Alg = "SHA256" },
    @{ Name = "devdocs_en_c_2026-10.zim";      Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_c_2026-10.zim";      Dest = (Join-Path $DevDocsDir "devdocs_en_c_2026-10.zim");      Alg = "SHA256" },
    @{ Name = "devdocs_en_cpp_2026-10.zim";    Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_cpp_2026-10.zim";    Dest = (Join-Path $DevDocsDir "devdocs_en_cpp_2026-10.zim");    Alg = "SHA256" },
    @{ Name = "devdocs_en_sqlite_2026-10.zim"; Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_sqlite_2026-10.zim"; Dest = (Join-Path $DevDocsDir "devdocs_en_sqlite_2026-10.zim"); Alg = "SHA256" },
    @{ Name = "devdocs_en_http_2026-10.zim";   Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_http_2026-10.zim";   Dest = (Join-Path $DevDocsDir "devdocs_en_http_2026-10.zim");   Alg = "SHA256" },
    @{ Name = "devdocs_en_git_2026-10.zim";    Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_git_2026-10.zim";    Dest = (Join-Path $DevDocsDir "devdocs_en_git_2026-10.zim");    Alg = "SHA256" },
    @{ Name = "devdocs_en_bash_2026-10.zim";   Url = "https://download.kiwix.org/zim/devdocs/devdocs_en_bash_2026-10.zim";   Dest = (Join-Path $DevDocsDir "devdocs_en_bash_2026-10.zim");   Alg = "SHA256" },
    @{ Name = "ifixit_en_all_2025-12.zim";     Url = "https://download.kiwix.org/zim/ifixit/ifixit_en_all_2025-12.zim";      Dest = (Join-Path $HotZimDir "ifixit_en_all_2025-12.zim");      Alg = "SHA256" }
)

$TrackA2Manifest = @(
    @{
        Name = "wikipedia_en_all_maxi_2026-08.zim"
        Url = "https://download.kiwix.org/zim/wikipedia/wikipedia_en_all_maxi_2026-08.zim"
        SumUrl = "https://download.kiwix.org/zim/wikipedia/wikipedia_en_all_maxi_2026-08.zim.sha256"
        Dest = (Join-Path $HotZimDir "wikipedia_en_all_maxi_2026-08.zim")
        Alg = "SHA256"
    },
    @{
        Name = "gutenberg_en_all_2025-11.zim"
        Url = "https://download.kiwix.org/zim/gutenberg/gutenberg_en_all_2025-11.zim"
        SumUrl = "https://download.kiwix.org/zim/gutenberg/gutenberg_en_all_2025-11.zim.sha256"
        Dest = (Join-Path $ColdPlanetaryDir "gutenberg_en_all_2025-11.zim")
        Alg = "SHA256"
    },
    @{
        Name = "planet-latest.osm.pbf"
        Url = "https://planet.openstreetmap.org/pbf/planet-latest.osm.pbf"
        SumUrl = "https://planet.openstreetmap.org/pbf/planet-latest.osm.pbf.md5"
        Dest = (Join-Path $ColdPlanetaryDir "planet-latest.osm.pbf")
        Alg = "MD5"
    }
)

if ($Mode -eq "PullTrackA1AndStartA2") {
    # 1. Start Track A2 detached E-core background streams first so network pipeline saturates immediately
    $selfScript = $MyInvocation.MyCommand.Path
    $startup = New-CimInstance -ClassName Win32_ProcessStartup -Property @{ ShowWindow = [uint16]0 } -ClientOnly
    foreach ($a2 in $TrackA2Manifest) {
        $sideExt = if ($a2.Alg -eq "MD5") { ".md5" } else { ".sha256" }
        $null = Fetch-UpstreamDigest -ChecksumUrl $a2.SumUrl -SaveSidecarPath ($a2.Dest + $sideExt)
        if (-not (Test-Path -LiteralPath $a2.Dest -PathType Leaf)) {
            $leafName = $a2.Name
            $existingWorker = Get-CimInstance Win32_Process -Filter (" (Name = 'powershell.exe' OR Name = 'curl.exe') AND CommandLine LIKE '%" + $leafName + "%'") -ErrorAction SilentlyContinue
            if (-not $existingWorker) {
                $cmdLine = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"" + $selfScript + "`" -Mode WorkerSingleArchive -RepoRoot `"" + $RepoRoot + "`" -WorkerUrl `"" + $a2.Url + "`" -WorkerChecksumUrl `"" + $a2.SumUrl + "`" -WorkerDestPath `"" + $a2.Dest + "`" -WorkerHashAlg " + $a2.Alg
                $null = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
                    CommandLine = $cmdLine
                    CurrentDirectory = $RepoRoot
                    ProcessStartupInformation = $startup
                }
                Write-Output ("[TRACK-A2-STARTED] " + $a2.Name + " -> " + $a2.Dest + " (0x0F00 E-Core detached)")
            } else {
                Write-Output ("[TRACK-A2-ACTIVE] " + $a2.Name + " already streaming")
            }
        }
    }

    # 2. Pull Track A1 synchronously and verify every SHA-256
    foreach ($a1 in $TrackA1Manifest) {
        Write-Output ("[TRACK-A1-PULL] " + $a1.Name + " -> " + $a1.Dest)
        $sha = Sync-SingleArchiveVerified -Url $a1.Url -ChecksumUrl ($a1.Url + ".sha256") -DestPath $a1.Dest -HashAlg "SHA256" -PinECores $false
        $szMb = [math]::Round(((Get-Item -LiteralPath $a1.Dest).Length / 1MB), 2)
        Write-Output ("[TRACK-A1-VERIFIED] " + $a1.Name + " size_mib=" + $szMb + " sha256=" + $sha)
    }
}

# Build live status & fail-closed receipt
$cffPath = Join-Path $RepoRoot "CITATION.cff"
$liveVer = "UNMEASURED/OFFLINE"
if (Test-Path -LiteralPath $cffPath -PathType Leaf) {
    $cffTxt = [System.IO.File]::ReadAllText($cffPath)
    if ($cffTxt -match '(?m)^version:\s*"?([0-9]+\.[0-9]+\.[0-9]+)"?') {
        $liveVer = "v" + $Matches[1]
    }
}

$a1Records = @()
$allA1Verified = $true
$a1TotalBytes = [int64]0
foreach ($a1 in $TrackA1Manifest) {
    if (Test-Path -LiteralPath $a1.Dest -PathType Leaf) {
        $fi = Get-Item -LiteralPath $a1.Dest
        $magicBytes = New-Object byte[] 4
        $fs = [System.IO.File]::OpenRead($a1.Dest)
        try { $null = $fs.Read($magicBytes, 0, 4) } finally { $fs.Dispose() }
        $zimMagicOk = ($magicBytes[0] -eq 0x5A -and $magicBytes[1] -eq 0x49 -and $magicBytes[2] -eq 0x4D -and $magicBytes[3] -eq 0x04)
        $shaHex = (Get-FileHash -LiteralPath $a1.Dest -Algorithm SHA256).Hash.ToLowerInvariant()
        $a1TotalBytes += $fi.Length
        if (-not $zimMagicOk) { $allA1Verified = $false }
        $a1Records += [ordered]@{
            archive = $a1.Name
            state = if ($zimMagicOk) { "VERIFIED_READY" } else { "INVALID_MAGIC" }
            bytes = [int64]$fi.Length
            zim_v4_magic_ok = $zimMagicOk
            sha256 = $shaHex
        }
    } else {
        $allA1Verified = $false
        $a1Records += [ordered]@{
            archive = $a1.Name
            state = "MISSING"
            bytes = 0
            zim_v4_magic_ok = $false
            sha256 = "UNMEASURED/OFFLINE"
        }
    }
}

$a2Records = @()
foreach ($a2 in $TrackA2Manifest) {
    $partP = $a2.Dest + ".part"
    $leaf = $a2.Name
    $actCurl = Get-CimInstance Win32_Process -Filter ("Name = 'curl.exe' AND CommandLine LIKE '%" + $leaf + "%'") -ErrorAction SilentlyContinue
    $curlTransferred = [int64]0
    if ($null -ne $actCurl) {
        $curlTransferred = [int64]($actCurl | Measure-Object -Property WriteTransferCount -Maximum).Maximum
    }
    if (Test-Path -LiteralPath $a2.Dest -PathType Leaf) {
        $fi2 = Get-Item -LiteralPath $a2.Dest
        $a2Records += [ordered]@{
            archive = $a2.Name
            drive = (Split-Path -Qualifier $a2.Dest)
            state = "VERIFIED_READY"
            bytes_on_disk = [int64]$fi2.Length
            active_curl_worker = ($null -ne $actCurl)
        }
    } elseif (Test-Path -LiteralPath $partP -PathType Leaf) {
        $fip = Get-Item -LiteralPath $partP
        $effBytes = [Math]::Max([int64]$fip.Length, $curlTransferred)
        $a2Records += [ordered]@{
            archive = $a2.Name
            drive = (Split-Path -Qualifier $a2.Dest)
            state = if ($null -ne $actCurl) { "STREAMING_IN_PROGRESS" } else { "PARTIAL_PAUSED" }
            bytes_on_disk = $effBytes
            active_curl_worker = ($null -ne $actCurl)
        }
    } else {
        $a2Records += [ordered]@{
            archive = $a2.Name
            drive = (Split-Path -Qualifier $a2.Dest)
            state = if ($null -ne $actCurl) { "STARTING_STREAM" } else { "NOT_STARTED" }
            bytes_on_disk = 0
            active_curl_worker = ($null -ne $actCurl)
        }
    }
}

$isMeas = $allA1Verified -and ($a1TotalBytes -gt 0)
$doc = [ordered]@{
    status = if ($isMeas) { "MEASURED" } else { "UNMEASURED/OFFLINE" }
    version = $liveVer
    measured_at_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    e_free_gib = [math]::Round(((Get-PSDrive E).Free / 1GB), 2)
    f_free_gib = [math]::Round(((Get-PSDrive F).Free / 1GB), 2)
    track_a1_all_verified = $allA1Verified
    track_a1_total_bytes = $a1TotalBytes
    track_a1_archives = $a1Records
    track_a2_streams = $a2Records
}

$jsonOut = $doc | ConvertTo-Json -Depth 6
$wrote = Write-ReceiptFailClosed -Path $ReceiptPath -JsonText $jsonOut -IsMeasured $isMeas
if (Test-Path -LiteralPath "E:\Sovereign_Manifold_SSD_Vault") {
    $null = Write-ReceiptFailClosed -Path $EReceiptPath -JsonText $jsonOut -IsMeasured $isMeas
}

Write-Output ("[PLANETARY-VAULT-RECEIPT] status=" + $doc.status + " a1_verified=" + $allA1Verified + " a1_mib=" + ([math]::Round($a1TotalBytes / 1MB, 2)) + " wrote=" + $wrote)
