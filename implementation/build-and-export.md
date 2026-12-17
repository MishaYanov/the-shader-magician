# Build and export The Shader Magician

[Implementation](README.md) · [M0 build record](progress/M0.md#work-log) · [Verification](verification.md) · [Release checklist](engine/m8-release.md)

Use **[Editor export](#editor-export)** for a quick local build with a compatible installed Player. Use **[source build](#source-build)** to reproduce an engine revision, diagnose packaging or prepare a candidate. Both routes use the saved [project manifest](../project.json). Keep the editable project separate from every output.

The current project opens Main with a camera. Credits is empty. The [baseline run](progress/M0.md#work-log) exercises this package. [Assignment A](engine/a-gameplay-integration.md) will establish how project-owned gameplay reaches all hosts. Update the commands here when that route is proven.

## Editor export

1. Open the game's `project.json` with **File → Open Project…**. Resolve `startup_scene_id` against the manifest's scene list. Open that scene for comparison because Play starts in the open scene while the Player starts at the configured entrance.
2. Run Play, check the expected scene, then Stop. Apply or dismiss outstanding edits, use **Save All** and resolve any save failures. Check the saved project with the [repository validator](../AGENTS.md#agent-workspace).
3. Create a fresh output parent outside the game, for example `D:\Game Builds\valley-001`. Select **Export Game…** and choose that parent. The Editor creates a child named `The Shader Magician`. An existing child blocks export.
4. Select **Run Exported Game**. Close it, exit the Editor and launch the exported `game.exe` directly. Record the Editor and bundled Player build identities. Keep the whole output folder together.
5. For an archive check, open PowerShell 7, set `$work` to the output parent, `$projectName` to `'The Shader Magician'` and `$package` to `Join-Path $work $projectName`. Continue at [package verification](#package-verification).

The packaged Windows Editor supplies a Player. Its capabilities depend on that distribution. Confirm it matches the assignment's required engine build before using the result for acceptance.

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

Use one fresh directory on D for this run. The Cargo target, logs, temporary files, stage, export and archive stay together. The compiler uses the engine checkout it was built from and invokes Cargo again during export. Keep that checkout and its lockfile unchanged. A populated Cargo cache supports offline operation, including the nested build.

```powershell
$work = Join-Path $engine ('target\magician-' + [guid]::NewGuid().ToString('N'))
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
Set-Location -LiteralPath $engine
cargo build --locked --release -p compiler -p engine-headless -p game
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

`--export` reads the saved manifest again, stages a fresh copy, builds the locked release `game` package and installs `game.exe`. Keep source content unchanged between steps. The separate parent avoids a collision with the data stage.

```powershell
& $compiler --export $manifest $exportParent
if ($LASTEXITCODE) { throw 'Export failed. Inspect the compiler output.' }
foreach ($item in 'project.json', 'assets', 'game.exe') {
    if (!(Test-Path -LiteralPath (Join-Path $package $item))) { throw "Missing $item" }
}
$exportRun = Get-MagicianStartupSummary (Join-Path $package 'project.json')
if ($sourceRun.state_hash -cne $exportRun.state_hash -or
    $sourceRun.fixed_steps -ne $exportRun.fixed_steps) { throw 'Export differs from source.' }
```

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
