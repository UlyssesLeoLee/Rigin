# 校验 workspace 版本号与**成员间 path 依赖**的 `version` 字面量**同步**。
#
# 为什么需要这道门禁（2026-12-25 第 37 轮取证）：
# `AGENTS.md` §1 要求「升 workspace 版本时必须同步成员间 path 依赖的 `version` 字面量」，
# 但**手工升版脚本曾漏改一处**（v0.3.9 的升版提交 `82d8d06` 只改了 `uai-tests` 的
# `uai-core` 一行，漏了同文件的 `uai-mock-providers` 一行 ⇒ 该字面量停留在 `0.3.8`）。
#
# ⚠️ **为什么它不会立刻炸**：path 依赖的 `version` 是 **caret 需求**
# （`^0.3.8` ＝ `>=0.3.8, <0.4.0`）⇒ 本地 `uai-mock-providers` 升到 `0.3.10` 后
# **仍然满足** `^0.3.8` ⇒ cargo 解析成功、`Cargo.lock` 不变 ⇒ **缺陷是静默的**。
# ⇒ 只能靠**机械校验**兜住，人工检查不可靠。
#
# 用法:
#   pwsh -File scripts/check_version_sync.ps1
#   pwsh -File scripts/check_version_sync.ps1 -RepoRoot D:\rigin-wt\r13
#
# 退出码：0 = 全部同步；1 = 存在不一致（逐条打印实际值）。

param(
    # 仓库根（默认取本脚本所在目录的上一级）
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot)
)

$ErrorActionPreference = 'Continue'

if (-not (Test-Path -LiteralPath $RepoRoot)) {
    Write-Host "仓库根不存在: $RepoRoot" -ForegroundColor Red
    exit 2
}
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path

$rootManifest = Join-Path $RepoRoot 'Cargo.toml'
if (-not (Test-Path -LiteralPath $rootManifest)) {
    Write-Host "根 Cargo.toml 不存在: $rootManifest" -ForegroundColor Red
    exit 2
}

# ---- 1. 读根 `[workspace.package] version` ----
$rootText = [System.IO.File]::ReadAllText($rootManifest)
$m = [regex]::Match($rootText, '(?ms)^\[workspace\.package\](.*?)^\[')
if (-not $m.Success) {
    Write-Host '根 Cargo.toml 里找不到 [workspace.package] 段' -ForegroundColor Red
    exit 2
}
$wsVer = [regex]::Match($m.Groups[1].Value, 'version\s*=\s*"([^"]+)"').Groups[1].Value
if ([string]::IsNullOrWhiteSpace($wsVer)) {
    Write-Host '根 Cargo.toml 的 [workspace.package] 里没有 version' -ForegroundColor Red
    exit 2
}

Write-Host "REPO=$RepoRoot"
Write-Host "WORKSPACE_VERSION=$wsVer"

# ---- 2. 扫**成员** Cargo.toml 里的 path 依赖字面量 ----
# 只看**带 `path` 的**依赖（成员间依赖）⇒ 第三方依赖的版本号不在本门禁范围内。
$memberManifests = Get-ChildItem -LiteralPath $RepoRoot -Filter 'Cargo.toml' -Recurse -File |
    Where-Object {
        $_.FullName -ne $rootManifest -and
        $_.FullName -notmatch '[\\/]target[\\/]' -and
        $_.FullName -notmatch '[\\/]models[\\/]'
    } |
    Sort-Object FullName

$checked = 0
$bad = @()

foreach ($mf in $memberManifests) {
    $text = [System.IO.File]::ReadAllText($mf.FullName)
    # 形如 `name = { path = "...", version = "x.y.z" }`（path 与 version 同时出现）
    foreach ($mm in [regex]::Matches($text, '(?m)^\s*([A-Za-z0-9_-]+)\s*=\s*\{([^}]*)\}')) {
        $body = $mm.Groups[2].Value
        if ($body -notmatch 'path\s*=') { continue }
        $vm = [regex]::Match($body, 'version\s*=\s*"([^"]+)"')
        if (-not $vm.Success) { continue }
        $depName = $mm.Groups[1].Value
        $depVer = $vm.Groups[1].Value
        $checked++
        $rel = $mf.FullName.Substring($RepoRoot.Length + 1)
        if ($depVer -ne $wsVer) {
            $bad += [pscustomobject]@{ File = $rel; Dep = $depName; Found = $depVer; Want = $wsVer }
        }
    }
}

Write-Host "MEMBER_PATH_DEPS_CHECKED=$checked"

if ($bad.Count -gt 0) {
    Write-Host ''
    Write-Host '❌ 成员间 path 依赖的 version 字面量与 workspace 版本**不一致**：' -ForegroundColor Red
    foreach ($b in $bad) {
        Write-Host ("   {0,-34} {1,-24} 实际 {2}  应为 {3}" -f $b.File, $b.Dep, $b.Found, $b.Want) -ForegroundColor Red
    }
    Write-Host ''
    Write-Host '⚠️ 升 workspace 版本时**必须**同步这些字面量（`AGENTS.md` §1）；' -ForegroundColor Yellow
    Write-Host '   注意 caret 需求（`^x.y.z`）会让不一致**静默通过** cargo 解析 ⇒ 只能靠本门禁兜住。' -ForegroundColor Yellow
    exit 1
}

Write-Host '✅ 成员间 path 依赖的 version 字面量与 workspace 版本**全部同步**'
exit 0
