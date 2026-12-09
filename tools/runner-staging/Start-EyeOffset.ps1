# Starts the staged experimental runner with the camera moved sideways by -Offset metres
# (LARP_EYE_OFFSET_M), frame generation off and captures saved to captures\<offset>\.
# Run it from the staging folder that New-EyeOffsetStaging.ps1 made. Run Capture-Now.cmd
# while the game shows the parked test scene to save the next frame.
param([double]$Offset = 0.032, [switch]$SeriesS)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$bin = Join-Path $here 'bin'
$gameDir = (Get-Content (Join-Path $here 'game-dir.txt') -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at $title" }

$opt = @{ frame_rate = '60'; stream_budget = 'default' }
$ini = Join-Path $here 'options.ini'
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($opt.ContainsKey($k)) { $opt[$k] = $v }
    }
}

$tag = $Offset.ToString('+0.000;-0.000', [Globalization.CultureInfo]::InvariantCulture)
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
$env:LARP_FRAME_RATE = $opt['frame_rate']
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_PROMPTS = 'auto'
$env:LARP_TRAINER = '1'
$env:LARP_FRAME_GENERATION = 'off'
$env:LARP_EYE_OFFSET_M = $Offset.ToString([Globalization.CultureInfo]::InvariantCulture)
$env:LARP_CAPTURE = Join-Path $here "captures\$tag"
New-Item -ItemType Directory -Force $env:LARP_CAPTURE, (Join-Path $here 'logs') | Out-Null
'captures\' + $tag | Set-Content (Join-Path $here 'captures\current.txt')

$log = Join-Path $here "logs\play-$tag.log"
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += @('--', '-skipToIIS')
Write-Host "VR EXPERIMENT: eye offset $tag m, frame generation off"
Write-Host "captures: $env:LARP_CAPTURE   log: $log"
$p = Start-Process -FilePath (Join-Path $bin 'larp.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Select-String -Path $log -Pattern 'VR EXPERIMENT' | ForEach-Object { $_.Line }
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
