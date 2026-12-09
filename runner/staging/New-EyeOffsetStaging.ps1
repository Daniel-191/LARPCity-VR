# Makes a separate staging copy of the LarpCity runner for the eye-offset experiment.
# The installed runner is only read: its bin\, mods\, cache\, data\, game-dir.txt and options.ini are
# copied, and the experimental larp.exe goes into the copy. Remove the staging folder to undo.
#
#   .\New-EyeOffsetStaging.ps1 -LarpExe <runner fork>\target\release\larp.exe -Staging D:\larp-vr-staging
param(
    [Parameter(Mandatory)] [string]$LarpExe,
    [Parameter(Mandatory)] [string]$Staging,
    [string]$Runner = (Join-Path $env:LOCALAPPDATA 'CNF-Larp-Community'),
    [switch]$SkipCache
)
$ErrorActionPreference = 'Stop'
if (-not (Test-Path (Join-Path $Runner 'bin\larp.exe'))) { throw "no runner at $Runner" }
if (-not (Test-Path $LarpExe)) { throw "no experimental build at $LarpExe" }
$runnerFull = (Resolve-Path $Runner).Path.TrimEnd('\')
$stagingFull = [IO.Path]::GetFullPath($Staging).TrimEnd('\')
if ($stagingFull -eq $runnerFull -or $stagingFull.StartsWith("$runnerFull\")) { throw 'the staging folder must be outside the runner folder' }
New-Item -ItemType Directory -Force $stagingFull | Out-Null

# robocopy exit codes below 8 mean success.
function Copy-Tree($from, $to, [string[]]$exclude = @()) {
    $xf = if ($exclude) { @('/XF') + $exclude } else { @() }
    robocopy $from $to /E /NFL /NDL /NJH /NJS /NP @xf | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "copy of $from failed ($LASTEXITCODE)" }
}
Copy-Tree (Join-Path $Runner 'bin') (Join-Path $stagingFull 'bin') @('larp.exe', 'vise.log', '*.log')
Copy-Tree (Join-Path $Runner 'mods') (Join-Path $stagingFull 'mods')
Copy-Tree (Join-Path $Runner 'data') (Join-Path $stagingFull 'data')
if (-not $SkipCache) { Copy-Tree (Join-Path $Runner 'cache') (Join-Path $stagingFull 'cache') }
foreach ($f in 'game-dir.txt', 'options.ini', 'BUILD.txt') {
    if (Test-Path (Join-Path $Runner $f)) { Copy-Item (Join-Path $Runner $f) $stagingFull -Force }
}
Copy-Item $LarpExe (Join-Path $stagingFull 'bin\larp.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'Start-EyeOffset.ps1') $stagingFull -Force
Copy-Item (Join-Path $PSScriptRoot 'Capture-Now.cmd') $stagingFull -Force
New-Item -ItemType Directory -Force (Join-Path $stagingFull 'captures'), (Join-Path $stagingFull 'logs') | Out-Null
Write-Host "Staging ready at $stagingFull. The installed runner was not changed."
exit 0  # robocopy leaves 1 ("files copied") in $LASTEXITCODE
