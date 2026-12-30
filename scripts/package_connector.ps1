# Builds dist\connector (a folder any AI app can run) and dist\poe2-connector.mcpb (for Claude Desktop).
param([string]$PobRepo = (Join-Path $PSScriptRoot '..\..\PathOfBuilding-PoE2'))
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$pobRepo = (Resolve-Path $PobRepo).Path
$dist = Join-Path $root 'dist'
$out = Join-Path $dist 'connector'
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }

# Windows PowerShell turns redirected progress messages into errors, so check the exit code instead
$ErrorActionPreference = 'Continue'
cargo build --release -p poe2-connector --manifest-path (Join-Path $root 'Cargo.toml')
if ($LASTEXITCODE) { throw 'build failed' }
$ErrorActionPreference = 'Stop'

if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory $out | Out-Null
Copy-Item (Join-Path $target 'release\poe2-connector.exe') $out

# Only code and data: the engine draws nothing, and the images are 85% of the size.
# robocopy exit codes below 8 mean success.
$filter = '*.lua', '*.json', '*.xml'
robocopy (Join-Path $pobRepo 'src') (Join-Path $out 'pob') $filter /S /XD Export 0_1 0_2 0_3 Builds /XF Settings.xml /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw 'copying Path of Building failed' }
robocopy (Join-Path $pobRepo 'runtime\lua') (Join-Path $out 'pob\lua') $filter /S /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw 'copying the Lua libraries failed' }
Copy-Item (Join-Path $pobRepo 'LICENSE.md') (Join-Path $out 'LICENSE-PathOfBuilding.md')
Copy-Item (Join-Path $root 'crates\pob-engine\LICENSE') (Join-Path $out 'LICENSE-PoB-Redux.txt')

$manifest = [ordered]@{
    manifest_version = '0.3'
    name             = 'poe2-connector'
    display_name     = 'Path of Exile 2 builds'
    version          = '1.0.1'
    description      = 'Your Path of Building characters and Path of Exile 2 game data, calculated by Path of Building.'
    long_description = "Look up gems, items, modifiers, monsters and passives, open your saved builds and try changes on a copy.`n`nThis product isn't affiliated with or endorsed by Grinding Gear Games in any way."
    author           = @{ name = 'Wayfarer' }
    license          = 'MIT'
    server           = [ordered]@{
        type        = 'binary'
        entry_point = 'poe2-connector.exe'
        mcp_config  = [ordered]@{
            command = '${__dirname}/poe2-connector.exe'
            args    = @()
            env     = @{ POE2_ALLOW_SAVE = '${user_config.allow_save}' }
        }
    }
    tools_generated  = $true
    user_config      = @{
        allow_save = [ordered]@{
            type        = 'boolean'
            title       = 'Let Claude save new builds'
            description = 'Adds changed builds as new files. Your existing builds are never overwritten.'
            default     = $false
            required    = $false
        }
    }
    compatibility    = @{ platforms = @('win32') }
}
[IO.File]::WriteAllText((Join-Path $out 'manifest.json'), ($manifest | ConvertTo-Json -Depth 8))

$ErrorActionPreference = 'Continue'
npx --yes '@anthropic-ai/mcpb' pack $out (Join-Path $dist 'poe2-connector.mcpb')
if ($LASTEXITCODE) { throw 'packing failed' }
