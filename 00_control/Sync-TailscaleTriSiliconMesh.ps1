# Sync-TailscaleTriSiliconMesh.ps1
# ACT-Omega Net v74.4.0 (CHAIN 442 | Dual-Transport USB + Tailscale WireGuard Mesh)
# Queries local tailscale CLI at runtime, writes full mesh endpoints exclusively outside git
# to C:\Users\Nbell\.act_omega_tailscale_mesh.json, and writes a redacted IP-free status
# receipt to 03_vault/receipts/tailscale_trisilicon_mesh_status_receipt.json.
# Strictly 7-bit ASCII, zero hardcoded ADB serials, zero CGNAT 100.x.y.z literals, zero Python.

[CmdletBinding()]
param(
    [string]$RepoRoot = "C:\sovereign_manifold_v31",
    [switch]$EnableLoopbackServe
)

$ErrorActionPreference = "Stop"

$tsCandidates = @(
    "C:\Program Files\Tailscale\tailscale.exe",
    "C:\Program Files (x86)\Tailscale\tailscale.exe"
)
$tsExe = ""
foreach ($cand in $tsCandidates) {
    if (Test-Path -LiteralPath $cand -PathType Leaf) {
        $tsExe = $cand
        break
    }
}
if ([string]::IsNullOrWhiteSpace($tsExe)) {
    $cmd = Get-Command tailscale.exe -ErrorAction SilentlyContinue
    if ($null -ne $cmd) { $tsExe = $cmd.Source }
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$sw = [System.Diagnostics.Stopwatch]::StartNew()

$meshState = "UNMEASURED/OFFLINE"
$backendState = "MISSING_CLI"
$selfHost = ""
$onlineNodes = @()
$redactedNodes = @()

if (-not [string]::IsNullOrWhiteSpace($tsExe)) {
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    $rawJson = & $tsExe status --json 2>$null
    $tsExit = $LASTEXITCODE
    $ErrorActionPreference = $prevEap

    if ($tsExit -eq 0 -and -not [string]::IsNullOrWhiteSpace(($rawJson -join ""))) {
        $st = ($rawJson -join "`n") | ConvertFrom-Json
        $backendState = [string]$st.BackendState
        if ($null -ne $st.Self) {
            $selfHost = [string]$st.Self.HostName
            $onlineNodes += [ordered]@{
                role = "self_anchor"
                hostname = [string]$st.Self.HostName
                dns_name = [string]$st.Self.DNSName
                os = [string]$st.Self.OS
                online = [bool]$st.Self.Online
                tailscale_ips = @($st.Self.TailscaleIPs)
            }
            $redactedNodes += [ordered]@{
                role = "self_anchor"
                hostname = [string]$st.Self.HostName
                os = [string]$st.Self.OS
                online = [bool]$st.Self.Online
                ip_redacted_external = $true
            }
        }
        if ($null -ne $st.Peer) {
            foreach ($prop in $st.Peer.PSObject.Properties) {
                $p = $prop.Value
                $onlineNodes += [ordered]@{
                    role = "tailnet_peer"
                    hostname = [string]$p.HostName
                    dns_name = [string]$p.DNSName
                    os = [string]$p.OS
                    online = [bool]$p.Online
                    relay = [string]$p.Relay
                    cur_addr_present = (-not [string]::IsNullOrWhiteSpace([string]$p.CurAddr))
                    tailscale_ips = @($p.TailscaleIPs)
                }
                $redactedNodes += [ordered]@{
                    role = "tailnet_peer"
                    hostname = [string]$p.HostName
                    os = [string]$p.OS
                    online = [bool]$p.Online
                    relay = [string]$p.Relay
                    direct_wireguard_active = (-not [string]::IsNullOrWhiteSpace([string]$p.CurAddr))
                    ip_redacted_external = $true
                }
            }
        }
        if ($backendState -eq "Running") {
            $meshState = "MEASURED"
        }
        if ($EnableLoopbackServe.IsPresent -and $backendState -eq "Running") {
            $ErrorActionPreference = "Continue"
            [void](& $tsExe serve --bg --https=8443 http://127.0.0.1:8097 2>$null)
            [void](& $tsExe serve --bg --https=8444 http://127.0.0.1:8099 2>$null)
            $ErrorActionPreference = $prevEap
        }
    }
}
$sw.Stop()

# 1. External-Only Full Mesh Descriptor (NEVER inside git repo)
$extMeshPath = Join-Path $HOME ".act_omega_tailscale_mesh.json"
$extObj = [ordered]@{
    status = $meshState
    version = "v74.4.0"
    backend_state = $backendState
    loopback_muse_s1_bind = "127.0.0.1"
    nodes = $onlineNodes
    updated_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
}
[System.IO.File]::WriteAllText($extMeshPath, (($extObj | ConvertTo-Json -Depth 6) + "`n"), $utf8NoBom)

# 2. Redacted Zero-IP Receipt inside 03_vault/receipts + E:\
$onlineCount = @($redactedNodes | Where-Object { $_.online -eq $true }).Count
$receiptObj = [ordered]@{
    status = $meshState
    version = "v74.4.0"
    chain = "CHAIN_442"
    backend_state = $backendState
    self_hostname = $selfHost
    total_nodes_discovered = $redactedNodes.Count
    online_nodes_count = $onlineCount
    loopback_muse_s1_preserved = $true
    cgnat_ips_stored_in_repo = 0
    external_mesh_descriptor = "~/.act_omega_tailscale_mesh.json"
    transport_failover_order = @("usb_adb_loopback_127_0_0_1", "tailscale_wireguard_mesh", "cloudflare_named_tunnel_https")
    nodes_redacted = $redactedNodes
    elapsed_ms = [int]$sw.ElapsedMilliseconds
    timestamp_utc = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
}
$receiptJson = ($receiptObj | ConvertTo-Json -Depth 6) + "`n"
$vaultReceipt = Join-Path $RepoRoot "03_vault\receipts\tailscale_trisilicon_mesh_status_receipt.json"
[System.IO.File]::WriteAllText($vaultReceipt, $receiptJson, $utf8NoBom)
if (Test-Path -LiteralPath "E:\Sovereign_Manifold_SSD_Vault\receipts" -PathType Container) {
    [System.IO.File]::WriteAllText("E:\Sovereign_Manifold_SSD_Vault\receipts\tailscale_trisilicon_mesh_status_receipt.json", $receiptJson, $utf8NoBom)
}

Write-Host ("TAILSCALE_MESH_SYNC_OK: status=" + $meshState + " | backend=" + $backendState + " | online_nodes=" + $onlineCount + "/" + $redactedNodes.Count + " | repo_cgnat_ips=0") -ForegroundColor Green
exit 0
