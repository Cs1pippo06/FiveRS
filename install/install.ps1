<#
.SYNOPSIS
    Installs the FiveRS runtime into an FXServer folder, or removes it.

.DESCRIPTION
    Does what docs/server.md describes by hand:

      1. checks that the folder holds FXServer of the build this release is
         made for, and that the server is not running;
      2. checks citizen-scripting-wasm.dll against SHA256SUMS, both next to
         this script, and copies it next to FXServer.exe;
      3. adds "citizen:scripting:wasm" to components.json, after
         "citizen:scripting:lua", keeping a copy of the original file as
         components.json.bak.

    -Uninstall removes the entry from components.json and the DLL.

    Unpack the release into the server folder and run install.cmd there, or
    run this script from anywhere with -Server.

.PARAMETER Server
    The FXServer folder, the one with FXServer.exe. Default: the folder of
    this script when it holds FXServer.exe; otherwise the script asks.

.PARAMETER Uninstall
    Removes FiveRS from the server instead of installing it.

.PARAMETER Force
    Installs on another FXServer build than the one the release is made
    for. The runtime may then fail to load or crash the server.
#>
[CmdletBinding()]
param(
    [string]$Server,
    [switch]$Uninstall,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

# The FXServer build this release is built and tested for.
$FxServerBuild = 38435
$Component = 'citizen:scripting:wasm'
$Dll = 'citizen-scripting-wasm.dll'

function Write-Step([string]$Text) { Write-Host "==> $Text" -ForegroundColor Cyan }
function Stop-Install([string]$Text) {
    Write-Host "ERROR: $Text" -ForegroundColor Red
    exit 1
}

# The server folder.
if (-not $Server) {
    if (Test-Path (Join-Path $PSScriptRoot 'FXServer.exe')) {
        $Server = $PSScriptRoot
    } else {
        $Server = (Read-Host 'FXServer folder (the one with FXServer.exe)').Trim('" ')
    }
}
if (-not $Server -or -not (Test-Path (Join-Path $Server 'FXServer.exe'))) {
    Stop-Install "No FXServer.exe in '$Server'."
}
$Server = (Resolve-Path $Server).Path
$componentsPath = Join-Path $Server 'components.json'
if (-not (Test-Path $componentsPath)) { Stop-Install "No components.json in $Server." }

# A running server keeps the DLL and components.json in use.
$running = Get-Process -Name FXServer -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and ((Split-Path $_.Path) -eq $Server) }
if ($running) { Stop-Install 'The server is running: stop it, then run the installer again.' }

$components = [Collections.Generic.List[string]]::new([string[]](Get-Content -Raw $componentsPath | ConvertFrom-Json))

function Save-Components {
    $backup = Join-Path $Server 'components.json.bak'
    if (-not (Test-Path $backup)) { Copy-Item $componentsPath $backup }
    [IO.File]::WriteAllText($componentsPath, (ConvertTo-Json -InputObject $components.ToArray()) + "`n")
}

if ($Uninstall) {
    Write-Step "Removing FiveRS from $Server"
    if ($components.Remove($Component)) { Save-Components }
    $installed = Join-Path $Server $Dll
    if (Test-Path $installed) { Remove-Item -Force $installed }
    Write-Step 'FiveRS removed. Resources that use .wasm scripts no longer start.'
    exit 0
}

# The FXServer build, as the server prints it: "SERVER v1.0.0.<build>".
$impl = Join-Path $Server 'citizen-server-impl.dll'
if (-not (Test-Path $impl)) { Stop-Install "No citizen-server-impl.dll in $Server." }
$text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($impl))
$match = [regex]::Match($text, 'SERVER v1\.0\.0\.(\d+)')
$build = if ($match.Success) { [int]$match.Groups[1].Value } else { 0 }
if ($build -ne $FxServerBuild) {
    $found = if ($build) { "build $build" } else { 'an FXServer whose build is unknown' }
    if (-not $Force) {
        $other = if ($build) { " or a FiveRS release made for build $build" } else { '' }
        Stop-Install "This FiveRS release is for FXServer build $FxServerBuild, and $Server holds $found. Use the official FXServer build $FxServerBuild$other. -Force installs anyway; the runtime may then fail to load or crash the server."
    }
    Write-Host "WARNING: installing on $found, not on build $FxServerBuild (-Force)." -ForegroundColor Yellow
}

# The DLL, checked against SHA256SUMS of the release.
$source = Join-Path $PSScriptRoot $Dll
$sums = Join-Path $PSScriptRoot 'SHA256SUMS'
if (-not (Test-Path $source)) { Stop-Install "No $Dll next to this script." }
if (-not (Test-Path $sums)) { Stop-Install 'No SHA256SUMS next to this script.' }
$expected = Get-Content $sums | ForEach-Object {
    $parts = $_ -split '\s+\*?', 2
    if ($parts.Count -eq 2 -and $parts[1].Trim() -eq $Dll) { $parts[0] }
} | Select-Object -First 1
if (-not $expected) { Stop-Install "SHA256SUMS has no line for $Dll." }
$actual = (Get-FileHash -Algorithm SHA256 $source).Hash
if ($actual -ne $expected.ToUpperInvariant()) {
    Stop-Install "$Dll is damaged or not the one of this release (SHA-256 $actual). Download the release again."
}

Write-Step "Installing FiveRS into $Server (FXServer build $build)"
$target = Join-Path $Server $Dll
if ($source -ne $target) { Copy-Item -Force $source $target }

if (-not $components.Contains($Component)) {
    $at = $components.IndexOf('citizen:scripting:lua')
    if ($at -lt 0) { Stop-Install 'components.json has no citizen:scripting:lua.' }
    $components.Insert($at + 1, $Component)
    Save-Components
}

Write-Step 'FiveRS installed.'
Write-Host 'Start the server and type wasm_stats in its console: it prints "wasm_stats: runtimes=0 stores=0 modules=0".'
Write-Host 'An FXServer update replaces components.json: run the installer again after it, with a FiveRS release made for the new build.'
