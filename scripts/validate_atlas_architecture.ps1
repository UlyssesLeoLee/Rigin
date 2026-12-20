<#
.SYNOPSIS
  Independent validator for the GemArc 5D atlas v10.0 FactGraph model.

.DESCRIPTION
  Deliberately written separately from scripts/gen_atlas_architecture.py so that the
  checks do not share an implementation with the generator. Reads the two JSON
  artifacts, then verifies every structural and evidence invariant against HEAD
  (git cat-file / git show), not against the working tree.

  Exit code 0 = all checks passed; 1 = at least one check failed.
#>

param(
    # Skips check 13 (regeneration determinism). Used by mutation runs, where the
    # artifact is deliberately corrupted and must NOT be silently regenerated.
    [switch]$SkipDeterminism
)

$ErrorActionPreference = 'Stop'

$Repo = Split-Path -Parent $PSScriptRoot
$ModelDir = Join-Path $Repo 'docs\14-gemarc-5d-atlas-v10.0\models'
$ArchPath = Join-Path $ModelDir 'architecture.json'
$EvPath = Join-Path $ModelDir 'evidence.json'

$failures = @()
function Fail([string]$check, [string]$detail) {
    $script:failures += [pscustomobject]@{ Check = $check; Detail = $detail }
}
function Ok([string]$check, [string]$detail) {
    Write-Host ("PASS  {0}  {1}" -f $check, $detail)
}

$arch = Get-Content $ArchPath -Raw -Encoding UTF8 | ConvertFrom-Json
$ev = Get-Content $EvPath -Raw -Encoding UTF8 | ConvertFrom-Json

$headSha = (git -C $Repo rev-parse HEAD).Trim()

# 1. revision 一致
if ($arch.revision -ne $headSha) { Fail 'revision' "architecture.revision=$($arch.revision) != HEAD=$headSha" }
elseif ($ev.revision -ne $headSha) { Fail 'revision' "evidence.revision=$($ev.revision) != HEAD=$headSha" }
else { Ok 'revision' $headSha }

# 2. ID 唯一性
$nodeIds = $arch.nodes | ForEach-Object { $_.id }
$edgeIds = $arch.edges | ForEach-Object { $_.id }
$evIds = $ev.records | ForEach-Object { $_.id }
foreach ($pair in @(@('node', $nodeIds), @('edge', $edgeIds), @('evidence', $evIds))) {
    $dup = $pair[1] | Group-Object | Where-Object { $_.Count -gt 1 }
    if ($dup) { Fail "unique-$($pair[0])-id" ($dup.Name -join ',') }
    else { Ok "unique-$($pair[0])-id" "$($pair[1].Count) ids" }
}

# 3. 边端点存在
$nodeSet = [System.Collections.Generic.HashSet[string]]::new([string[]]$nodeIds)
$badEndpoints = @()
foreach ($e in $arch.edges) {
    if (-not $nodeSet.Contains([string]$e.sourceId)) { $badEndpoints += "$($e.id):source=$($e.sourceId)" }
    if (-not $nodeSet.Contains([string]$e.targetId)) { $badEndpoints += "$($e.id):target=$($e.targetId)" }
}
if ($badEndpoints.Count) { Fail 'edge-endpoints' ($badEndpoints -join '; ') }
else { Ok 'edge-endpoints' "$($arch.edges.Count) edges" }

# 4. 无自环
$selfLoops = $arch.edges | Where-Object { $_.sourceId -eq $_.targetId }
if ($selfLoops) { Fail 'no-self-loop' (($selfLoops | ForEach-Object { $_.id }) -join ',') }
else { Ok 'no-self-loop' '0' }

# 5. parentId 存在
$badParents = $arch.nodes | Where-Object { $_.parentId -and -not $nodeSet.Contains([string]$_.parentId) }
if ($badParents) { Fail 'parent-id' (($badParents | ForEach-Object { $_.id }) -join ',') }
else { Ok 'parent-id' "$($arch.nodes.Where({ $_.parentId }).Count) parents resolved" }

# 6. evidenceIds 可解析
$evSet = [System.Collections.Generic.HashSet[string]]::new([string[]]$evIds)
$badEv = @()
foreach ($n in $arch.nodes) { foreach ($i in $n.evidenceIds) { if (-not $evSet.Contains([string]$i)) { $badEv += "$($n.id)->$i" } } }
foreach ($e in $arch.edges) { foreach ($i in $e.evidenceIds) { if (-not $evSet.Contains([string]$i)) { $badEv += "$($e.id)->$i" } } }
if ($badEv.Count) { Fail 'evidence-refs' ($badEv -join '; ') }
else { Ok 'evidence-refs' 'all node/edge evidenceIds resolve' }

# 7. Implemented 必须有 path+行范围+revision
$evById = @{}
foreach ($r in $ev.records) { $evById[$r.id] = $r }
$badImpl = @()
foreach ($item in ($arch.nodes + $arch.edges)) {
    if ($item.verification -ne 'Implemented') { continue }
    if (-not $item.evidenceIds -or $item.evidenceIds.Count -eq 0) { $badImpl += "$($item.id):no-evidence"; continue }
    foreach ($i in $item.evidenceIds) {
        $r = $evById[$i]
        if (-not $r.path) { $badImpl += "$($item.id):$($i):no-path" }
        if ($null -eq $r.startLine -or $null -eq $r.endLine) { $badImpl += "$($item.id):$($i):no-lines" }
        elseif ($r.startLine -lt 1 -or $r.endLine -lt $r.startLine) { $badImpl += "$($item.id):$($i):bad-range" }
        if ($r.revision -ne $headSha) { $badImpl += "$($item.id):$($i):revision=$($r.revision)" }
    }
}
if ($badImpl.Count) { Fail 'implemented-evidence' ($badImpl -join '; ') }
else { Ok 'implemented-evidence' 'every Implemented item has path+range+HEAD revision' }

# 8. 证据 path 在 HEAD 存在，且行范围不越界
$badPath = @()
$pathCache = @{}
foreach ($r in $ev.records) {
    if (-not $pathCache.ContainsKey($r.path)) {
        $content = (git -C $Repo show "HEAD:$($r.path)" 2>$null) -join "`n"
        if ($LASTEXITCODE -ne 0) { $pathCache[$r.path] = -1 }
        else { $pathCache[$r.path] = ($content -split "`n").Count }
    }
    $len = $pathCache[$r.path]
    if ($len -lt 0) { $badPath += "$($r.id):missing-at-HEAD:$($r.path)"; continue }
    if ($r.endLine -gt $len) { $badPath += "$($r.id):endLine=$($r.endLine) > fileLines=$len" }
}
if ($badPath.Count) { Fail 'evidence-path' ($badPath -join '; ') }
else { Ok 'evidence-path' "$($ev.records.Count) records, all paths exist at HEAD with in-range lines" }

# 9. domainId 一律 Unknown（规格禁推测）
$nonUnknown = $arch.nodes | Where-Object { $_.domainId -ne 'Unknown' }
if ($nonUnknown) { Fail 'domain-unknown' (($nonUnknown | ForEach-Object { $_.id }) -join ',') }
else { Ok 'domain-unknown' "$($arch.nodes.Count) nodes" }

# 10. qualifiedName 非空时必须可验证（pub mod 链）
$pubModCache = @{}
function Get-PubMods([string]$path) {
    if (-not $pubModCache.ContainsKey($path)) {
        $c = (git -C $Repo show "HEAD:$path" 2>$null) -join "`n"
        if ($LASTEXITCODE -ne 0) { $pubModCache[$path] = @() }
        else { $pubModCache[$path] = ([regex]::Matches($c, '(?m)^\s*pub\s+mod\s+([a-z_][a-z0-9_]*)\s*;') | ForEach-Object { $_.Groups[1].Value }) }
    }
    return $pubModCache[$path]
}
$badQn = @()
foreach ($n in $arch.nodes) {
    if (-not $n.qualifiedName) { continue }
    $parts = $n.qualifiedName -split '::'
    $crateDir = ($parts[0] -replace '_', '-')
    $rootMods = Get-PubMods "$crateDir/src/lib.rs"
    if ($parts.Count -lt 2) {
        # crate 自身：package / bin 名由 Cargo.toml 声明
        $manifest = (git -C $Repo show "HEAD:$crateDir/Cargo.toml") -join "`n"
        if ($manifest -notmatch [regex]::Escape(($parts[0] -replace '_', '-')) -and $manifest -notmatch [regex]::Escape($parts[0])) {
            $badQn += "$($n.id):crate-name-not-in-manifest"
        }
        continue
    }
    if ($rootMods -notcontains $parts[1]) { $badQn += "$($n.id):$($parts[1])-not-pub-mod-in-lib.rs"; continue }
    for ($d = 2; $d -lt $parts.Count; $d++) {
        $prefix = ($parts[1..($d - 1)] -join '/')
        $mods = Get-PubMods "$crateDir/src/$prefix/mod.rs"
        if ($mods -notcontains $parts[$d]) { $badQn += "$($n.id):$($parts[$d])-not-pub-mod-in-$prefix/mod.rs" }
    }
}
if ($badQn.Count) { Fail 'qualified-name' ($badQn -join '; ') }
else { Ok 'qualified-name' "$($arch.nodes.Where({ $_.qualifiedName }).Count) non-empty qualifiedName verified" }

# 11. 节点数与 HEAD 源文件数交叉核对
$rsFiles = git -C $Repo ls-tree -r --name-only HEAD -- uai-core uai-cli uai-mock-providers uai-tests |
    Where-Object { $_ -match '\.rs$' }
$rootFiles = @('uai-core/src/lib.rs', 'uai-cli/src/main.rs', 'uai-mock-providers/src/lib.rs')
$expectedModules = $rsFiles.Count - $rootFiles.Count
$actualModules = $arch.nodes.Where({ $_.properties.entity -ne 'crate' }).Count
if ($expectedModules -ne $actualModules) {
    Fail 'module-count' "HEAD .rs=$($rsFiles.Count) roots=$($rootFiles.Count) expected=$expectedModules actual=$actualModules"
} else {
    Ok 'module-count' "$actualModules module nodes == HEAD .rs files minus $($rootFiles.Count) crate roots"
}

# 12. 无凭据样式字符串
$raw = (Get-Content $ArchPath -Raw -Encoding UTF8) + (Get-Content $EvPath -Raw -Encoding UTF8)
$secretHits = [regex]::Matches($raw, '(?i)(api[_-]?key|secret|password|token)\s*[:=]\s*["''][^"'']{8,}')
if ($secretHits.Count) { Fail 'no-secrets' "$($secretHits.Count) suspicious assignments" }
else { Ok 'no-secrets' '0 suspicious key/secret/token assignments' }

# 13. 生成器确定性（重跑后字节一致）
if ($SkipDeterminism) {
    Write-Host 'SKIP  deterministic  (mutation run)'
} else {
    $before = (Get-FileHash $ArchPath -Algorithm SHA256).Hash + (Get-FileHash $EvPath -Algorithm SHA256).Hash
    python (Join-Path $Repo 'scripts\gen_atlas_architecture.py') | Out-Null
    $after = (Get-FileHash $ArchPath -Algorithm SHA256).Hash + (Get-FileHash $EvPath -Algorithm SHA256).Hash
    if ($before -ne $after) { Fail 'deterministic' "sha changed: $before -> $after" }
    else { Ok 'deterministic' "architecture+evidence SHA256 unchanged on regeneration" }
}

Write-Host ''
if ($failures.Count) {
    Write-Host "FAILED checks: $($failures.Count)"
    $failures | ForEach-Object { Write-Host ("  - {0}: {1}" -f $_.Check, $_.Detail) }
    exit 1
}
Write-Host 'ALL CHECKS PASSED'
exit 0
