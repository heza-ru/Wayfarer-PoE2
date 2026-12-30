# Builds the installer for the desktop app. Run package_connector.ps1 first; the app includes the connector.
param([string]$PobRepo = (Join-Path $PSScriptRoot '..\..\PathOfBuilding-PoE2'))
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$pobRepo = (Resolve-Path $PobRepo).Path
$pob = Join-Path $root 'dist\pob'
foreach ($needed in 'dist\art', 'dist\connector\poe2-connector.exe', 'dist\poe2-connector.mcpb') {
    if (-not (Test-Path (Join-Path $root $needed))) { throw "$needed is missing" }
}

# The tree's pictures come converted from dist\art. robocopy exit codes below 8 mean success.
if (Test-Path $pob) { Remove-Item $pob -Recurse -Force }
$quiet = '/NFL', '/NDL', '/NJH', '/NJS', '/NP'
robocopy (Join-Path $pobRepo 'src') $pob *.lua *.json *.xml /S /XD Export 0_1 0_2 0_3 Builds /XF Settings.xml $quiet | Out-Null
if ($LASTEXITCODE -ge 8) { throw 'copying Path of Building failed' }
robocopy (Join-Path $pobRepo 'src\Assets') (Join-Path $pob 'Assets') *.png $quiet | Out-Null
if ($LASTEXITCODE -ge 8) { throw 'copying the pictures failed' }
robocopy (Join-Path $pobRepo 'runtime\lua') (Join-Path $pob 'lua') *.lua *.json *.xml /S $quiet | Out-Null
if ($LASTEXITCODE -ge 8) { throw 'copying the Lua libraries failed' }

Push-Location (Join-Path $root 'app')
try {
    $ErrorActionPreference = 'Continue'
    npx tauri build
    if ($LASTEXITCODE) { throw 'build failed' }
} finally { Pop-Location }
