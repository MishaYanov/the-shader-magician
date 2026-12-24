# Build and export The Shader Magician

[Implementation](README.md) · [M0 build record](progress/M0.md#work-log) · [Verification](verification.md) · [Release checklist](engine/m8-release.md)

Use the Editor for authoring and the [game build](#source-build) for the playable package. The game owns its native entry point, menu, input, Grimoire, camera feedback and graphics settings. The engine supplies reusable crates and a scene compiler. The local paths in the [game manifest](../native/Cargo.toml) assume the game and Coding directories are siblings. Build tools need the engine checkout. The distributed folder needs compatible Windows x64 hardware and a Vulkan 1.3 driver.

## Editor export

Open the root project.json with an Editor supporting 1,024 gameplay object keys and commands. Preserve older recovery drafts separately. Check the Valley in Play, then stop and save the intended changes. A stock Editor export is useful for checking scene data. Its stock Player does not implement this game's title screen or HUD. Never replace a bundled Player. Run the game packaging tool below on the saved project.

## Source build

Run the PowerShell 7 blocks in order in a fresh session. The example paths are local defaults. Use a Windows x64 checkout with the MSVC Rust toolchain, Cargo, Microsoft C++ Build Tools, Windows SDK, Vulkan SDK with `glslc.exe`, Git and Python 3.10+. Native Player checks need a Vulkan-capable GPU and driver. Headless checks run without a window.

### 1. Identify the inputs

Record both revisions, local changes, asset versions and available space. If the gameplay route later requires additional tools or host features, follow the approved [execution decision](progress/decisions.md#d02) and record the exact flags used. Save authored edits before continuing.

```powershell
$ErrorActionPreference = 'Stop'
$engine = 'D:\Coding\Game Engine'
$gameRoot = 'D:\The Shader Magician'
$manifest = Join-Path $gameRoot 'project.json'
Get-PSDrive D
git -C $gameRoot status --short --branch
git -C $gameRoot rev-parse HEAD
git -C $engine status --short --branch
git -C $engine rev-parse HEAD
Push-Location -LiteralPath $gameRoot
try {
    python -B .agents/hooks/project_hooks.py check
    if ($LASTEXITCODE) { throw 'Game validation failed.' }
} finally {
    Pop-Location
}
```

### 2. Build the compiler, runner and Player

Use one fresh directory on D for this run. The Cargo target, logs, temporary files, stage, export and archive stay together. The stage command compiles the project gameplay scripts. Keep that checkout and its lockfile unchanged. A populated Cargo cache supports offline operation, including the nested build.

```powershell
$work = Join-Path $gameRoot ('target\magician-' + [guid]::NewGuid().ToString('N'))
if (Test-Path -LiteralPath $work) { throw 'Choose a new work directory.' }
$env:CARGO_TARGET_DIR = Join-Path $work 'cargo'
$env:ENGINE_LOG_DIR = Join-Path $work 'logs'
$env:TEMP = Join-Path $work 'temp'
$env:TMP = $env:TEMP
$stageParent = Join-Path $work 'stage'
$exportParent = Join-Path $work 'export'
New-Item -ItemType Directory -Path $work, $env:TEMP, $env:ENGINE_LOG_DIR, $stageParent, $exportParent | Out-Null
# For a fully cached build, uncomment the following line.
# $env:CARGO_NET_OFFLINE = 'true'
Set-Location -LiteralPath $gameRoot
cargo build --release --locked --manifest-path native/Cargo.toml
if ($LASTEXITCODE) { throw 'Game host build failed.' }
cargo build --release --locked --manifest-path (Join-Path $engine 'Cargo.toml') -p compiler -p engine-headless
if ($LASTEXITCODE) { throw 'Engine build failed.' }
$bin = Join-Path $env:CARGO_TARGET_DIR 'release'
$compiler = Join-Path $bin 'compiler.exe'
$runner = Join-Path $bin 'engine-headless.exe'
$projectName = (Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json).name
$stage = Join-Path $stageParent $projectName
$package = Join-Path $exportParent $projectName
Write-Output $work
```

### 3. Stage data and compare startup

The compiler creates a project-named child in an existing absolute parent. `--stage` validates the project and copies runtime data. A data stage has no Player. Compare the source and stage using the same runner, platform and tick count.

```powershell
& $compiler --stage $manifest $stageParent
if ($LASTEXITCODE) { throw 'Staging failed.' }
function Get-MagicianStartupSummary([string]$ProjectFile) {
    $result = & $runner --project $ProjectFile --steps 120
    if ($LASTEXITCODE) { throw "Headless run failed for $ProjectFile" }
    $summary = ($result -join [Environment]::NewLine) | ConvertFrom-Json
    if (!$summary.state_hash -or $summary.tick_calls -ne 120) { throw 'Incomplete summary.' }
    return $summary
}
$sourceRun = Get-MagicianStartupSummary $manifest
$stageRun = Get-MagicianStartupSummary (Join-Path $stage 'project.json')
$sourceRun, $stageRun | Select-Object tick_calls, fixed_steps, state_hash
if ($sourceRun.state_hash -cne $stageRun.state_hash -or
    $sourceRun.fixed_steps -ne $stageRun.fixed_steps) { throw 'Stage differs from source.' }
```

For the camera-only project, 120 tick calls can legitimately produce zero fixed steps. A matching hash checks the state exposed by this runner. Rendering, sound and opaque gameplay state need separate evidence. Once gameplay exists, add the milestone's recorded replay using `--replay` in place of `--steps` and compare the same named observations.

### 4. Export the executable

The game packager stages assets with the stock compiler, adds assets/journey.json and copies the game-owned executable to game.exe. By default every test export has an isolated save. Add --release only for compatible distribution builds that should retain progress.

```powershell
python -B tools/export_forestwalk.py $compiler $exportParent --project $manifest
if ($LASTEXITCODE) { throw 'Export failed. Inspect the compiler output.' }
foreach ($item in 'project.json', 'assets', 'game.exe') {
    if (!(Test-Path -LiteralPath (Join-Path $package $item))) { throw "Missing $item" }
}
$exportRun = Get-MagicianStartupSummary (Join-Path $package 'project.json')
if ($sourceRun.state_hash -cne $exportRun.state_hash -or
    $sourceRun.fixed_steps -ne $exportRun.fixed_steps) { throw 'Export differs from source.' }
```

### Select chapters for a test build

Use a fresh output parent for each export. Run the normal export command without a filter for the campaign. These examples preview the campaign and build only Hollow Mountains.

```powershell
python -B tools/export_forestwalk.py $compiler $exportParent --dry-run
python -B tools/export_forestwalk.py $compiler $exportParent --levels mountains --start mountains
```

Choose one or more of `valley`, `forest`, `mountains`, `chapel`, `caverns`, `lake` and `city` after `--levels`. Use `--levels city --start city` for the Eternal City alone or `--levels lake city --start lake` for the approach from Mirror Lake. Start defaults to the earliest included map. Each test package keeps its title screens and the selected retry scenes, filters assets and LOD chains, and receives a fresh save ID. The source project stays intact. A missing next chapter ends the playable route. Use adjacent chapters to test road transitions. The stable `--release` profile requires all chapters and a Valley start.

## Package verification

Compress the project folder, extract to a fresh sibling directory and compare every file by relative path and SHA-256. Save the archive digest with the candidate record. If packaging drops a file, resolve the discrepancy before testing the archive.

```powershell
$archive = Join-Path $work 'The Shader Magician.zip'
$testRoot = Join-Path $work 'unpacked'
Compress-Archive -LiteralPath $package -DestinationPath $archive
(Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash
Expand-Archive -LiteralPath $archive -DestinationPath $testRoot
$playerRoot = Join-Path $testRoot $projectName
$player = Join-Path $playerRoot 'game.exe'
function Get-MagicianPackageFiles([string]$Root) {
    Get-ChildItem -LiteralPath $Root -Recurse -File -Force | ForEach-Object {
        $relative = [IO.Path]::GetRelativePath($Root, $_.FullName)
        $hash = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
        "$hash $relative"
    }
}
$original = @(Get-MagicianPackageFiles $package)
$unpacked = @(Get-MagicianPackageFiles $playerRoot)
if (!$original.Count -or (Compare-Object $original $unpacked -CaseSensitive)) {
    throw 'Archive contents differ from the export.'
}
```

Launch the extracted Player from its own folder. The startup smoke test renders a hidden frame and exits. Expect a zero exit code and `GAME_STARTUP_SMOKE_OK mode=player`. Pass no source project path.

```powershell
Push-Location -LiteralPath $playerRoot
try {
    & $player --smoke-test
    if ($LASTEXITCODE) { throw 'Packaged Player startup failed.' }
} finally {
    Pop-Location
}
```

With at least two eligible full scenes, repeat the launch using `& $player --smoke-test --smoke-scene-cycles 2` inside the same block. The Player selects an alternate scene, warms up twice and measures two switches. In the initial project this exercises Main and Credits. It does not add a playable route to Credits.

For a candidate, run the extracted folder on a separate compatible machine or isolated profile without the source tree, compiler or Editor. Launch normally, check the [integrated route](verification.md#first-integrated-route) for the current milestone, quit and reopen. Record skipped hosts. Keep save profiles separate from personal progress. Use [J](engine/j-host-parity.md) for cross-host comparisons and [M8](engine/m8-release.md) for redistribution rights, attribution, performance and the release decision.

## Recover a failed build

| Symptom | Next check |
| --- | --- |
| Destination rejected | Confirm the parent is absolute and exists. Pick a new parent if the project child exists, including an incomplete export. Preserve the previous result. |
| Missing asset or invalid role | Use the failing scene and ID to repair the source binding in the Editor. Save and stage afresh. |
| Unsupported gameplay module | Check [I01](progress/known-issues.md#i01) and the host build. Confirm the module or script implementation reaches all required hosts. |
| Cargo or shader compilation fails | Check the first compiler error, available disk, toolchain, lockfile, cached dependencies in offline mode and Vulkan SDK discovery. Use the recorded engine revision. |
| Same hash but wrong scene or blank view | Check the startup ID, saved camera, exported assets and native Player logs. Compare with the same scene in Play. An idle scene can match an idle stage. |
| Archive differs or smoke fails | Check the extracted tree and graphics driver. Compare the uncompressed export with the extracted copy. Keep the exact failing build identity and first error in the handoff. |

## Close the run

Record revisions, commands, flags, archive checksum, measured results and remaining gaps in the [milestone handoff](progress/README.md#handoff-entry). Retain only requested artifacts and sanitized evidence. Close the dedicated shell to release temporary environment overrides. Check the absolute run path before removing temporary outputs. Preserve unrelated builds and the editable game. Publishing is separate from building.
