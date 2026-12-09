# Hands-off Phase 3 search: sample the camera through the Rift S VR VISE menu, scan larp.exe,
# then turn and tilt the camera from the script and keep only the candidates that follow it.
# Read-only towards the game's memory. Run elevated (Find-Camera.cmd does that), with LarpCity
# in free roam, the car parked, and the mouse left alone.
param([string]$Root = "$env:LOCALAPPDATA\CNF-Larp-Community")

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $here 'target\release\larp-camscan.exe'
$viseLog = Join-Path $Root 'bin\vise.log'
$cmdFile = Join-Path $env:LOCALAPPDATA 'VISE\custom_menu_cmd.json'
$out = Join-Path $here 'camscan-last.txt'
$candidates = Join-Path $here 'camscan-candidates.txt'

function Write-Both([string]$text) {
    Add-Content -LiteralPath $out -Value $text -Encoding UTF8
    Write-Host $text
}

# Selects an item of the Rift S VR menu, exactly as clicking it in the VISE menu would, and
# waits for the sampler to log a new camera sample.
function Invoke-Sample([string]$item) {
    if ($game.HasExited) { throw 'The game exited. Start a fresh scan in the new session.' }
    $before = @(Select-String -Path $viseLog -Pattern '\[Rift S\] #\d+ position=').Count
    $seq = 1
    if (Test-Path $cmdFile) { try { $seq = [int](Get-Content $cmdFile -Raw | ConvertFrom-Json).seq + 1 } catch { } }
    $json = "{`"seq`": $seq, `"menu_id`": `"larpcity_rifts`", `"item_id`": `"$item`", `"type`": `"action`", `"value`": false}"
    [IO.File]::WriteAllText($cmdFile, $json)
    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 250
        $lines = @(Select-String -Path $viseLog -Pattern '\[Rift S\] (#\d+ position=.*|turn: camera yaw changed.*)')
        if (@($lines | Where-Object { $_.Line -match '#\d+ position=' }).Count -gt $before) {
            $lines | Select-Object -Last 2 | ForEach-Object { Write-Both ("  game: " + ($_.Line -replace '^\[INFO\] ', '')) }
            Start-Sleep -Milliseconds 500 # let the camera settle before reading memory
            return
        }
    }
    throw "No camera sample appeared in vise.log. Is LarpCity in free roam with Rift S VR 0.2 loaded?"
}

function Invoke-Scanner([string[]]$arguments) {
    & $exe @arguments --pid $game.Id --vise-log $viseLog --file $candidates 2>&1 | ForEach-Object { Write-Both "  $_" }
    if ($LASTEXITCODE -ne 0) { throw "larp-camscan $($arguments[0]) failed" }
}

[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Set-Content -LiteralPath $out -Encoding UTF8 -Value "Find-Camera run $(Get-Date -Format s)"
try {
    if (-not (Test-Path $exe)) { throw "Build the scanner first: cargo build --release in $here" }
    $games = @(Get-Process -Name larp -ErrorAction SilentlyContinue)
    if ($games.Count -ne 1) { throw "Expected one running larp.exe, found $($games.Count)." }
    $game = $games[0]
    Write-Both "1/5 Sampling the camera where it is now"
    Invoke-Sample 'sample'
    Write-Both "2/5 Scanning all of larp.exe's memory (read-only)"
    Invoke-Scanner @('scan', '--top', '25')
    Write-Both "3/5 Turning the camera 90 degrees and keeping what followed"
    Invoke-Sample 'turn'
    Invoke-Scanner @('follow', '--top', '25')
    Write-Both "4/5 Tilting the camera down and keeping what followed"
    Invoke-Sample 'tilt'
    Invoke-Scanner @('follow', '--top', '25')
    Write-Both "5/5 Turning again and keeping what followed"
    Invoke-Sample 'turn'
    Invoke-Scanner @('follow', '--top', '40')
    Write-Both "Done. Results: $out"
} catch {
    Write-Both "STOPPED: $($_.Exception.Message)"
    exit 1
}
