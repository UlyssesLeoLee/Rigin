#!/usr/bin/env pwsh
<#
PoC 退出准则执行器（`docs/04-poc-plan/05-exit-criteria.md` `UAI-POC-EXIT-001~008`）。

与既有两个执行器的分工（**三个不同集合、三个报告目录、三个 KPI**，互不污染）：

| 脚本 | 覆盖集合 | 测试二进制 | 报告目录 | KPI |
|---|---|---|---|---|
| `run_st_acceptance.ps1` | 验收标准 `AC-01~08` | `uai-tests/tests/st_acceptance.rs` | `reports/st/` | `acceptance_pass_rate` |
| `run_st_uc_scenarios.ps1` | 业务场景 `UC-01~09` | `uai-tests/tests/st_business_scenarios.rs` | `reports/st-uc/` | `scenario_pass_rate` |
| **本脚本** | 退出准则 `EXIT-001~008` | `uai-tests/tests/exit_criteria.rs` | `reports/exit/` | `exit_criteria_pass_rate` |

**为什么必须分目录**：`reports/st/` 里的 `acceptance_pass_rate`（`UAI-ST-001` §12.7.5
的度量采集口径）只统计 `AC-01~08`，`reports/st-uc/` 里的 `scenario_pass_rate` 只统计
`UC-01~09` ⇒ 把 `EXIT-*` 分片混进任一目录都会**污染**既有 KPI。三个目录、三份报告、
三个聚合产物，互不干扰。

**为什么是 PowerShell 而不是 Python**：本机**无 Python**（实测 `python` / `py`
均 NOT FOUND），且仓库内所有 `scripts/*.py` 在本机**不可复跑**（已登记于审计文档）。
本脚本用纯 PowerShell 内建实现，**零依赖**、可在本机复跑；**也可在 ubuntu-latest
runner 上直接跑**（GitHub 的 ubuntu-latest runner 预装 `pwsh`），无需任何额外安装。

职责：
1. 执行退出准则用例（`cargo test -p uai-tests --test exit_criteria`）；
2. 聚合各准则写出的 JSON 分片（`reports/exit/EXIT-0NN.json`，`NN` = `01`..`08`）；
3. 产出 `reports/exit/exit-report.json` ＋ `reports/exit/exit-report.md`，
   含 `exit_criteria_pass_rate`（partial **不计入**通过 —— 未闭合就是未闭合）与
   `exit_criteria_closure_rate`（`pass` **且**人工残留为空 ⇒ 全闭合）；
4. 用例执行失败，或任一准则 `verdict == "fail"` ⇒ 退出码非 0。

**与另两个执行器的关键差异**：本脚本**不**先 `cargo build -p uai-cli` ——
退出准则用例走**进程内**路径（直接调用 `uai-core` 的 API），**不调产品 CLI**
（`rig` / `correct` / `corrections` / `batch-submit`）⇒ `cargo test -p uai-tests
--test exit_criteria` 不会因为"找不到另一个包的二进制"而失败，构建它纯属浪费。

用法:
  pwsh -File scripts/run_exit_criteria.ps1
  pwsh -File scripts/run_exit_criteria.ps1 -RepoRoot D:\rigin-wt\r13 -TargetDir E:\DevCache\cargo\target-rigin-q5
  # 只聚合已有分片（不跑用例）:
  pwsh -File scripts/run_exit_criteria.ps1 -RepoRoot . -AggregateOnly
  # CI (ubuntu-latest，pwsh 在 runner 上预装):
  pwsh -File scripts/run_exit_criteria.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0
#>

param(
    # 仓库根（默认取本脚本所在目录的上一级）
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    # 私有 target 目录（避免与他人 lane 抢同一把锁）。
    # **不设默认值** —— 缺省取系统临时目录下的 `rigin-exit-target`，
    # 以免在非 Windows 平台上生成形如 `E:\DevCache\...` 的畸形目录名。
    [string]$TargetDir = '',
    # cargo 可执行文件（默认取 **rustup proxy** —— 它按仓库根
    # rust-toolchain.toml 解析 toolchain，与 CI 的 1.98.0 一致）
    [string]$Cargo = '',
    # 只跑指定准则（默认全部 EXIT-001~008）。每个值是 libtest 的**单个**过滤串
    # （子串匹配）；给多个时**逐个串行执行**（libtest 只接受一个位置过滤参数）。
    [string[]]$Only = @(),
    # 编译并行度（`-j`）。本机内存吃紧 ⇒ 缺省 1；CI 可传 0（= **不传** `-j`，用满核
    # —— cargo **拒绝** `-j 0`，报 `jobs may not be 0`）。
    [int]$Jobs = 1,
    # 只聚合已有分片，**不**执行准则用例（供 CI 先跑 cargo test 再聚合的用法）
    [switch]$AggregateOnly
)

$ErrorActionPreference = 'Continue'

# 准则集合**固定为 8 条**（`docs/04-poc-plan/05-exit-criteria.md`
# `UAI-POC-EXIT-001~008`）⇒ 缺失的分片补 `fail`，聚合结果的 `criteria` 恒为 8 条。
$CriteriaIds = @(
    'EXIT-001', 'EXIT-002', 'EXIT-003', 'EXIT-004',
    'EXIT-005', 'EXIT-006', 'EXIT-007', 'EXIT-008'
)

# 把 JSON 里可能为 null / 单值 / 数组的字段统一成**字符串数组**
# （`notes` / `manual_residue` 缺失时返回空数组 ⇒ 报告 JSON 里不出现 `null`）。
function ConvertTo-StringArray {
    param([Parameter(ValueFromPipeline = $true)]$Value)
    if ($null -eq $Value) { return }
    if ($Value -is [string]) { return , $Value }
    foreach ($v in @($Value)) {
        if ($null -ne $v) { Write-Output $v }
    }
}

if ([string]::IsNullOrWhiteSpace($Cargo)) {
    # 优先用 **rustup proxy**（`<CARGO_HOME>/bin/cargo(.exe)`）—— proxy 按
    # `rust-toolchain.toml` 解析版本（本机实测 = cargo 1.98.0），与 CI 的
    # `dtolnay/rust-toolchain@1.98.0` 一致；**不要**退到某个 toolchain 目录里的
    # cargo.exe（那会绕过 1.98 pin）。
    # 路径用 `Join-Path` 拼接（不写死分隔符）⇒ ubuntu-latest 上同样可用。
    $proxy = $null
    if (-not [string]::IsNullOrWhiteSpace($env:CARGO_HOME)) {
        $binDir = Join-Path $env:CARGO_HOME 'bin'
        foreach ($exe in @('cargo.exe', 'cargo')) {
            $candidate = Join-Path $binDir $exe
            if (Test-Path $candidate) { $proxy = $candidate; break }
        }
    }
    if ($proxy) {
        $Cargo = $proxy
    }
    else {
        # 回退：PATH 上的 cargo（在本机它本身就是 rustup proxy）
        $cmd = Get-Command cargo -ErrorAction SilentlyContinue
        if ($cmd) {
            $Cargo = $cmd.Source
        }
        else {
            Write-Host 'cargo 未找到（<CARGO_HOME>/bin 下无 cargo，且 PATH 上没有 cargo）' -ForegroundColor Red
            exit 2
        }
    }
}

if (-not (Test-Path $Cargo)) {
    Write-Host "cargo 未找到: $Cargo" -ForegroundColor Red
    exit 2
}

if ([string]::IsNullOrWhiteSpace($TargetDir)) {
    $TargetDir = Join-Path ([System.IO.Path]::GetTempPath()) 'rigin-exit-target'
}

$env:CARGO_TARGET_DIR = $TargetDir
$env:RUSTFLAGS = '-D warnings'
$env:RUST_BACKTRACE = '1'
# ⚠️ **`$RepoRoot` 必须绝对化** —— CI 传 `-RepoRoot .`（**相对**）⇒ 报告目录环境变量
# 会变成**相对路径**；而 `cargo test` 把测试进程的 CWD 设为**包根**（`uai-tests/`）、
# 聚合脚本的 CWD 是**仓库根** ⇒ 分片落进 `uai-tests/reports/...`、聚合在仓库根
# **找不到** ⇒ 8 条退出准则 全被判 fail（2026-12-25 第 36 轮 CI 红灯的根因，见审计
# §7.37.16）。绝对化后两侧拿到**同一个绝对路径**。
if (-not (Test-Path -LiteralPath $RepoRoot)) {
    Write-Host "仓库根不存在: $RepoRoot" -ForegroundColor Red
    exit 2
}
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path
# 报告目录（与 `reports/st/`、`reports/st-uc/` 分离，避免污染既有 KPI）；
# 可由外部覆盖（CI 里可指向 artifact 目录）。
if ([string]::IsNullOrWhiteSpace($env:UAI_EXIT_REPORT_DIR)) {
    $env:UAI_EXIT_REPORT_DIR = Join-Path $RepoRoot 'reports/exit'
}
$reportDir = $env:UAI_EXIT_REPORT_DIR

Push-Location $RepoRoot
try {
    Write-Host "REPO=$RepoRoot"
    Write-Host "CARGO=$Cargo  TARGET_DIR=$TargetDir  REPORT_DIR=$reportDir  JOBS=$Jobs"

    # 报告目录**先建好** —— 分片由 Rust 用例写出，用例只写文件、不建目录。
    New-Item -ItemType Directory -Force -Path $reportDir | Out-Null

    $testExit = 0

    # ⚠️ **cargo 拒绝 `-j 0`**（报 `error: jobs may not be 0`，exit 101）⇒
    # `Jobs <= 0` 一律解释为「**不传** `-j`」＝ 用满核（cargo 的默认行为）。
    # CI 传 `-Jobs 0` 就是走这条路径（2026-12-25 第 36 轮首次暴露，见审计 §7.37.12）。
    $jobArgs = @()
    if ($Jobs -gt 0) { $jobArgs = @('-j', "$Jobs") }

    if (-not $AggregateOnly) {
        # ---- 0. 清掉上一次的旧分片 ----
        # ⚠️ **门禁不得把上一次的旧结果当成这一次的结果** —— 若本次用例在写分片前
        # 就 panic，残留分片会让聚合读到**过期**结论 ⇒ **假绿**
        # （2026-12-25 第 36 轮本地复现时踩到：分片被写进了 ``uai-tests/reports/exit/``，
        #  聚合却读到仓库根的**旧**分片 ⇒ 报出 0.5 / 0.5 的**假绿**，见审计 §7.37.16）。
        if (Test-Path -LiteralPath $reportDir) {
            Get-ChildItem -LiteralPath $reportDir -Filter 'EXIT-*.json' -File -ErrorAction SilentlyContinue |
                ForEach-Object { Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue }
        }
        # ---- 1. 执行退出准则用例 ----
        # ⚠️ 与 `run_st_acceptance.ps1` / `run_st_uc_scenarios.ps1` 的**关键差异**：
        # 本脚本**不**先 `cargo build -p uai-cli` —— 退出准则用例走**进程内**路径
        # （直接调 `uai-core` 的 API），**不调产品 CLI**（`rig` / `correct` /
        # `corrections` / `batch-submit`）⇒ `cargo test -p uai-tests --test
        # exit_criteria` 不会因为缺另一个包的二进制而失败，构建它纯属浪费。
        $cargoArgs = @('test', '-p', 'uai-tests', '--test', 'exit_criteria') + $jobArgs + @('--', '--nocapture', '--test-threads=1')
        Write-Host ''
        Write-Host '===== POC EXIT CRITERIA (EXIT-001~008) ====='
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        if ($Only.Count -gt 0) {
            # libtest 的过滤参数是**位置参数**且只接受一个 ⇒ 多准则时逐个执行。
            foreach ($filter in $Only) {
                Write-Host "--- criterion filter: $filter ---"
                & $Cargo @cargoArgs $filter
                if ($LASTEXITCODE -ne 0) { $testExit = $LASTEXITCODE }
            }
        }
        else {
            & $Cargo @cargoArgs
            $testExit = $LASTEXITCODE
        }
        $sw.Stop()
        Write-Host ("EXIT=$testExit  SECONDS=" + [math]::Round($sw.Elapsed.TotalSeconds, 1))
    }
    else {
        Write-Host ''
        Write-Host '===== POC EXIT CRITERIA（跳过：-AggregateOnly）====='
    }

    # ---- 2. 聚合分片 ----
    $results = @()
    if (-not (Test-Path $reportDir)) {
        Write-Host "无报告目录（用例未写出分片）: $reportDir" -ForegroundColor Yellow
    }
    else {
        # ⚠️ **聚合必须幂等**（照搬 `run_st_acceptance.ps1` 第 30 轮踩过的坑）：
        # ① 上一轮**自己产出的聚合文件** `exit-report.json` 落在同一目录，而
        #    Windows 上 `Get-ChildItem -Filter` **大小写不敏感** ⇒ `exit-report.json`
        #    会被 `EXIT-*.json` 匹配上 ⇒ 被当成第 9 条准则 ⇒ `exit_criteria_total`
        #    由 8 变 9、`exit_criteria_pass_rate` 被**静默污染**。
        # ② 只按文件名排除不够（任何同名/同前缀的产物都会重演）⇒ 追加
        #    **内容校验**：必须有非空 `criterion_id` ＋ 合法 `verdict`。
        Get-ChildItem -Path $reportDir -Filter 'EXIT-*.json' -File |
            Where-Object {
                $_.Name -notlike 'exit-report*' -and
                $_.Name -notlike '*-metrics.json'
            } |
            ForEach-Object {
                try {
                    $rec = Get-Content -LiteralPath $_.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
                    $hasId = $rec.PSObject.Properties.Name -contains 'criterion_id'
                    $hasVerdict = $rec.PSObject.Properties.Name -contains 'verdict'
                    if ($hasId -and $hasVerdict -and
                        -not [string]::IsNullOrWhiteSpace($rec.criterion_id) -and
                        $rec.verdict -in @('pass', 'partial', 'fail')) {
                        if ($CriteriaIds -notcontains $rec.criterion_id) {
                            Write-Host "跳过未知准则分片: $($_.Name) (criterion_id=$($rec.criterion_id))" -ForegroundColor Yellow
                        }
                        else {
                            $results += [pscustomobject]@{ Source = $_.Name; Record = $rec }
                        }
                    }
                    else {
                        Write-Host "跳过非准则分片: $($_.Name)" -ForegroundColor Yellow
                    }
                }
                catch {
                    Write-Host "分片解析失败: $($_.FullName)" -ForegroundColor Yellow
                }
            }
    }

    # 按 `criterion_id` 建索引。
    # ⚠️ **第 38 轮统一口径（审计 §7.39）**：本脚手本原为「重复分片 ⇒ **告警但仍绿**」，
    # 而第 37 轮给 ST / UC 两个脚本加的「按清单补齐」让**重复分片检测失效**
    # ⇒ 三个执行器的口径一度**不一致**（本脚手本有告警，ST / UC 完全静默）。
    # ⇒ 统一为「**告警 ＋ 门禁红**」：分片是「一条准则一份」的事实来源，
    #    出现两份 ⇒ 要么是残留、要么是写分片的代码有 bug ⇒ 聚合器**不得**静默择一
    #    （那会让 KPI 取决于文件名排序）。
    $byId = @{}
    foreach ($r in $results) {
        $cid = $r.Record.criterion_id
        if ($byId.ContainsKey($cid)) {
            Write-Host "重复准则分片: $cid（已有 $($byId[$cid].Source)，又见 $($r.Source)）" -ForegroundColor Red
            Write-Host '⇒ 同一准则出现多份分片 ⇒ 聚合器**不得**静默择一（那会让 KPI 取决于文件名排序）' -ForegroundColor Red
            exit 1
        }
        else {
            $byId[$cid] = $r
        }
    }

    # ---- 3. 组装 8 条准则记录（缺失分片 ⇒ fail） ----
    $criteria = @()
    foreach ($cid in $CriteriaIds) {
        if ($byId.ContainsKey($cid)) {
            $rec = $byId[$cid].Record
            $requirement = $rec.requirement
            if ([string]::IsNullOrWhiteSpace($requirement)) {
                # 兜底：分片没写 `requirement` 时按 `EXIT-0NN` ⇒ `UAI-POC-EXIT-0NN`
                $requirement = 'UAI-POC-EXIT-' + $cid.Substring(5)
            }
            $elapsed = $rec.elapsed_ms
            if ($null -eq $elapsed) { $elapsed = 0 }
            # `evidence` 是**准则特有**的机器可读证据（可选对象）⇒ 原样透传
            $evidence = [ordered]@{}
            if ($rec.evidence -is [System.Management.Automation.PSCustomObject]) {
                foreach ($p in $rec.evidence.PSObject.Properties) { $evidence[$p.Name] = $p.Value }
            }
            $criteria += [ordered]@{
                criterion_id = $cid
                requirement = $requirement
                verdict = $rec.verdict
                elapsed_ms = $elapsed
                notes = @(ConvertTo-StringArray -Value $rec.notes)
                manual_residue = @(ConvertTo-StringArray -Value $rec.manual_residue)
                evidence = $evidence
            }
        }
        else {
            # 分片缺失 ⇒ 判 fail（用例可能在写分片前 panic）
            $criteria += [ordered]@{
                criterion_id = $cid
                requirement = 'UAI-POC-EXIT-' + $cid.Substring(5)
                verdict = 'fail'
                elapsed_ms = 0
                notes = @('报告分片缺失：用例可能在写分片前 panic')
                manual_residue = @()
                evidence = [ordered]@{}
            }
            Write-Host "缺失准则分片: $cid ⇒ 记为 fail" -ForegroundColor Yellow
        }
    }

    # ---- 4. 汇总与 KPI ----
    $total = $criteria.Count
    $passed = @($criteria | Where-Object { $_.verdict -eq 'pass' }).Count
    $partial = @($criteria | Where-Object { $_.verdict -eq 'partial' }).Count
    $failed = @($criteria | Where-Object { $_.verdict -eq 'fail' }).Count
    $withResidue = @($criteria | Where-Object { @($_.manual_residue).Count -gt 0 }).Count
    # `exit_criteria_pass_rate` = passed / total（partial **不计入**通过）
    $rate = if ($total -gt 0) { [math]::Round($passed / $total, 4) } else { 0.0 }
    # `exit_criteria_closure_rate` = （verdict = pass **且** 人工残留为空）/ total
    # （"机器可判定部分 ＋ 无人工残留"的全闭合率）
    $closed = @($criteria | Where-Object { $_.verdict -eq 'pass' -and @($_.manual_residue).Count -eq 0 }).Count
    $closure = if ($total -gt 0) { [math]::Round($closed / $total, 4) } else { 0.0 }

    # 幂等性自检：准则数必须等于**互异** `criterion_id` 数（且恒为 8）
    $distinctIds = @($criteria | ForEach-Object { $_.criterion_id } | Sort-Object -Unique)
    if ($distinctIds.Count -ne $total -or $total -ne $CriteriaIds.Count) {
        Write-Host "准则数($total)与互异 criterion_id 数($($distinctIds.Count))不一致 —— 存在重复分片" -ForegroundColor Red
        exit 1
    }

    # 分位算法照抄 `run_st_uc_scenarios.ps1`（`ceil(n*q) - 1`，末位夹紧）
    $latencies = @($criteria | Where-Object { $null -ne $_.elapsed_ms } | ForEach-Object { [double]$_.elapsed_ms } | Sort-Object)
    $p50 = if ($latencies.Count -gt 0) { $latencies[[math]::Floor($latencies.Count * 0.5)] } else { 0.0 }
    $p95 = if ($latencies.Count -gt 0) { $latencies[[math]::Min($latencies.Count - 1, [math]::Ceiling($latencies.Count * 0.95) - 1)] } else { 0.0 }
    $p99 = if ($latencies.Count -gt 0) { $latencies[[math]::Min($latencies.Count - 1, [math]::Ceiling($latencies.Count * 0.99) - 1)] } else { 0.0 }

    $summary = [ordered]@{
        generated_by = 'scripts/run_exit_criteria.ps1'
        repo = $RepoRoot
        exit_criteria_total = $total
        exit_criteria_passed = $passed
        exit_criteria_partial = $partial
        exit_criteria_failed = $failed
        exit_criteria_with_manual_residue = $withResidue
        exit_criteria_pass_rate = $rate
        exit_criteria_closure_rate = $closure
        latency_p50_ms = [math]::Round($p50, 2)
        latency_p95_ms = [math]::Round($p95, 2)
        latency_p99_ms = [math]::Round($p99, 2)
        criteria = @($criteria)
    }

    $jsonPath = Join-Path $reportDir 'exit-report.json'
    $mdPath = Join-Path $reportDir 'exit-report.md'
    [System.IO.File]::WriteAllText(
        $jsonPath,
        ($summary | ConvertTo-Json -Depth 8),
        [System.Text.UTF8Encoding]::new($false))

    $md = @()
    $md += '# PoC 退出准则报告（`UAI-POC-EXIT-001~008`）'
    $md += ''
    $md += "- 准则总数: **$total**（pass **$passed** ／ partial **$partial** ／ fail **$failed** ／ 含人工残留 **$withResidue**）"
    # ⚠️ 反引号在 PowerShell 的双引号字符串里是**转义字符** ⇒ Markdown 代码跨度
    # 须用**双反引号**转义（否则首字母会被吃掉）。
    $md += "- ``exit_criteria_pass_rate``: **$rate**（partial **不计入**通过 —— 未闭合就是未闭合）"
    $md += "- ``exit_criteria_closure_rate``: **$closure**（verdict = pass **且** 人工残留为空 ⇒ 全闭合）"
    $md += "- 延迟: p50 = **$([math]::Round($p50, 2)) ms** ／ p95 = **$([math]::Round($p95, 2)) ms** ／ p99 = **$([math]::Round($p99, 2)) ms**"
    $md += ''
    $md += '| 准则 | 判定 | 人工残留数 | 耗时 (ms) | 说明 |'
    $md += '|---|---|---|---|---|'
    foreach ($r in $criteria) {
        # 说明里若出现 `|` 会截断 Markdown 表格 ⇒ 转义
        $notes = ((@($r.notes) -join '；') -replace '\|', '\|')
        $md += "| $($r.criterion_id) | $($r.verdict) | $(@($r.manual_residue).Count) | $($r.elapsed_ms) | $notes |"
    }
    $md += ''

    # 换行用 `[Environment]::NewLine` ⇒ Windows 得 CRLF、Linux 得 LF，
    # 与运行平台一致（不写死 `\r\n`）。
    $nl = [Environment]::NewLine
    [System.IO.File]::WriteAllText(
        $mdPath,
        (($md -join $nl) + $nl),
        [System.Text.UTF8Encoding]::new($false))

    Write-Host ''
    Write-Host '===== POC EXIT CRITERIA REPORT ====='
    Write-Host "criteria: $total  pass: $passed  partial: $partial  fail: $failed  with_manual_residue: $withResidue"
    Write-Host "exit_criteria_pass_rate: $rate"
    Write-Host "exit_criteria_closure_rate: $closure"
    Write-Host "latency_ms: p50=$([math]::Round($p50, 2))  p95=$([math]::Round($p95, 2))  p99=$([math]::Round($p99, 2))"
    Write-Host "report: $jsonPath"
    Write-Host "report: $mdPath"

    # ---- 5. KPI 契约校验（第 39 轮新增，审计 §7.40）----
    # ⚠️ **由明细独立重算** KPI（含 `exit_criteria_closure_rate` ＝ pass 且人工残留为空）
    # 并与报告逐项比对 ⇒ 杜绝「汇总与明细脱钩」。
    $kpiChecker = Join-Path $PSScriptRoot 'check_kpi_contract.ps1'
    & $kpiChecker -ReportPath $jsonPath -Kind 'exit'
    if ($LASTEXITCODE -ne 0) {
        Write-Host 'KPI 契约校验失败 ⇒ 报告的汇总字段与明细不一致' -ForegroundColor Red
        exit 1
    }

    if ($testExit -ne 0) {
        Write-Host "退出准则用例执行失败 (exit=$testExit)" -ForegroundColor Red
        exit $testExit
    }
    if ($failed -gt 0) {
        Write-Host "存在失败准则: $failed" -ForegroundColor Red
        exit 1
    }
    exit 0
}
finally {
    Pop-Location
}
