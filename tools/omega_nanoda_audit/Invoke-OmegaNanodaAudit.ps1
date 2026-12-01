# Invoke-OmegaNanodaAudit.ps1
# ACT-Omega v74.4.0 (CHAIN 421) Standalone Second-Kernel 3-Axiom Verifier
# Streams lake env leanexport/lean4export -> omega_nanoda_pipe -> nanoda_bin
# Enforces ["propext", "Classical.choice", "Quot.sound"] (0 sorryAx, 0 Lean.trustCompiler, 0 custom axioms).

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$LeanWorkspace,
    [Parameter(Mandatory = $true)][string[]]$Modules,
    [string[]]$Declarations = @(),
    [string[]]$PpDeclars = @(),
    [string]$PpOut = "",
    [string]$SummaryOut = "",
    [string]$ToolRoot = "",
    [string]$LakeExe = "",
    [string]$Lean4ExportExe = "",
    [string]$NanodaExe = "",
    [int]$Threads = 0,
    [int]$StackSizeMb = 128,
    [switch]$StrictDeclAxioms,
    [switch]$ExpectReject,
    [switch]$BuildLeanFirst,
    [switch]$NoNatExtension,
    [switch]$NoStringExtension
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($ToolRoot)) {
    $ToolRoot = $PSScriptRoot
}
$pipeExe = Join-Path $ToolRoot "bin\omega_nanoda_pipe.exe"
if (-not (Test-Path -LiteralPath $pipeExe -PathType Leaf)) {
    throw ("omega_nanoda_pipe.exe not found at: " + $pipeExe)
}

if ([string]::IsNullOrWhiteSpace($LakeExe)) {
    $elanRoot = Join-Path $HOME ".elan\toolchains"
    $v436Lake = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\lake.exe"
    if (Test-Path -LiteralPath $v436Lake -PathType Leaf) {
        $LakeExe = $v436Lake
    } else {
        $LakeExe = "lake.exe"
    }
}
if ([string]::IsNullOrWhiteSpace($Lean4ExportExe)) {
    $elanRoot = Join-Path $HOME ".elan\toolchains"
    $coreExport = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\leanexport.exe"
    $coreExport4 = Join-Path $elanRoot "leanprover--lean4---v4.36.0\bin\lean4export.exe"
    if (Test-Path -LiteralPath $coreExport -PathType Leaf) {
        $Lean4ExportExe = $coreExport
    } elseif (Test-Path -LiteralPath $coreExport4 -PathType Leaf) {
        $Lean4ExportExe = $coreExport4
    } else {
        $Lean4ExportExe = Join-Path $ToolRoot "lean4export\.lake\build\bin\lean4export.exe"
    }
}
if ([string]::IsNullOrWhiteSpace($NanodaExe)) {
    $NanodaExe = Join-Path $ToolRoot "nanoda_lib\target\release\nanoda_bin.exe"
}

$lakeBinDir = Split-Path -Parent $LakeExe
if (-not [string]::IsNullOrWhiteSpace($lakeBinDir) -and (Test-Path -LiteralPath $lakeBinDir -PathType Container)) {
    if (-not (($env:PATH -split ";") -contains $lakeBinDir)) {
        $env:PATH = $lakeBinDir + ";" + $env:PATH
    }
    $tcRoot = Split-Path -Parent $lakeBinDir
    if (Test-Path -LiteralPath (Join-Path $tcRoot "lib\lean") -PathType Container) {
        $env:LEAN_SYSROOT = $tcRoot
    }
}

if ($BuildLeanFirst.IsPresent) {
    Push-Location $LeanWorkspace
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $LakeExe build
        $buildExit = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prevEap
        Pop-Location
    }
    if ($buildExit -ne 0) {
        throw ("lake build failed in " + $LeanWorkspace + " (exit " + $buildExit + ")")
    }
}

$effThreads = if ($Threads -gt 0) { $Threads } else { [Environment]::ProcessorCount }
$cfgName = if ($StrictDeclAxioms.IsPresent) { "nanoda_strict_3axiom_hard.json" } else { "nanoda_strict_3axiom_module.json" }
$cfgOut = Join-Path $ToolRoot $cfgName

[string[]]$pArgs = @(
    "--workspace",   $LeanWorkspace,
    "--lake",        $LakeExe,
    "--lean4export", $Lean4ExportExe,
    "--nanoda",      $NanodaExe,
    "--config-out",  $cfgOut,
    "--threads",     ([string]$effThreads),
    "--stack-mb",    ([string]$StackSizeMb)
)
if ($NoNatExtension.IsPresent)    { $pArgs += "--no-nat-ext" } else { $pArgs += "--nat-ext" }
if ($NoStringExtension.IsPresent) { $pArgs += "--no-string-ext" } else { $pArgs += "--string-ext" }
if ($StrictDeclAxioms.IsPresent)  { $pArgs += "--strict-decl-axioms" }
if ($ExpectReject.IsPresent)      { $pArgs += "--expect-reject" }
if (-not [string]::IsNullOrWhiteSpace($PpOut))      { $pArgs += @("--pp-out", $PpOut) }
if (-not [string]::IsNullOrWhiteSpace($SummaryOut)) { $pArgs += @("--summary-out", $SummaryOut) }
if ($null -ne $PpDeclars -and $PpDeclars.Length -gt 0) {
    $pArgs += @("--pp-declars", ($PpDeclars -join ","))
}
foreach ($m in $Modules) {
    if (-not [string]::IsNullOrWhiteSpace($m)) { $pArgs += $m }
}
if ($null -ne $Declarations -and $Declarations.Length -gt 0) {
    $pArgs += "--"
    foreach ($d in $Declarations) {
        if (-not [string]::IsNullOrWhiteSpace($d)) { $pArgs += $d }
    }
}

$prevEap2 = $ErrorActionPreference
$ErrorActionPreference = "Continue"
& $pipeExe @pArgs
$pipeExit = $LASTEXITCODE
$ErrorActionPreference = $prevEap2
if ($pipeExit -ne 0) {
    throw ("Invoke-OmegaNanodaAudit failed with exit code " + $pipeExit)
}