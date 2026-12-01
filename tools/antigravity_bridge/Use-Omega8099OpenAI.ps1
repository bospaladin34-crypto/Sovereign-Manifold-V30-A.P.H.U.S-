# Use-Omega8099OpenAI.ps1
# Dot-source in PowerShell (. C:\sovereign_manifold_v31\tools\antigravity_bridge\Use-Omega8099OpenAI.ps1)
# to bind OpenAI-compatible SDKs/CLIs directly to ACT-Omega Sovereign Gateway (:8099/v1).

$env:OPENAI_BASE_URL = "http://127.0.0.1:8099/v1"
$env:OPENAI_API_BASE = "http://127.0.0.1:8099/v1"
$env:OPENAI_API_KEY  = "local-sovereign"
$env:OMEGA_OPENAI_MODEL = "act-omega-trisilicon-v744"

function Invoke-Omega8099Chat {
    param(
        [Parameter(Mandatory = $true)][string]$Prompt,
        [string]$Model = "act-omega-trisilicon-v744",
        [int]$MaxTokens = 96
    )
    $payload = @{
        model = $Model
        max_tokens = $MaxTokens
        n_predict = $MaxTokens
        messages = @(
            @{ role = "user"; content = $Prompt }
        )
    } | ConvertTo-Json -Depth 6 -Compress
    return Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8099/v1/chat/completions" -ContentType "application/json" -Body $payload -TimeoutSec 65
}

Write-Host "[OMEGA :8099 OPENAI READY] OPENAI_BASE_URL=http://127.0.0.1:8099/v1 | Model=act-omega-trisilicon-v744 | Helper=Invoke-Omega8099Chat" -ForegroundColor Green