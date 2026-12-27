#!/usr/bin/env pwsh
<#
ST 验收执行器（`UAI-ST-001` §13 CI/CD 集成）。

规格原文（`docs/09-st-test-design/13-cicd.md`）给出的 CI 形态是
`./scripts/st_runner.py --scenarios AC-01..AC-08,UC-01..UC-09`，
产出 `reports/st/`。

**为什么是 PowerShell 而不是 Python**：本机**无 Python**（实测 `python` / `py`
均 NOT FOUND），且仓库内所有 `scripts/*.py` 在本机**不可复跑**
（已登记于审计文档）。本脚本用纯 PowerShell 内建实现，
**零依赖**、可在本机复跑。

**职责**（与规格的 `st_runner` 一一对应）：
1. 执行 ST 场景（`cargo test -p uai-tests --test st_acceptance`）——
   场景本体在 `uai-tests/tests/st_acceptance.rs`（§10.2 允许的
   「`cargo test --test system`」入口形态）；
2. 聚合各场景写出的 JSON 分片（`reports/st/<场景编号>.json`）；
3. 产出 `reports/st/st-report.json` ＋ `reports/st/st-report.md`，
   含 `acceptance_pass_rate`（§12.7.5 的度量采集口径）；
4. 场景执行失败 ⇒ 退出码非 0（§13：PR 推送时 ST fast **阻止 merge**）。

用法:
  pwsh -File scripts/run_st_acceptance.ps1
  pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot D:\rigin-wt\r7 -TargetDir E:\DevCache\cargo\target-rigin-q5
  # CI（ubuntu-latest，pwsh 在 runner 上预装）:
  pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0
#>

param(
    # 仓库根（默认取本脚本所在目录的上一级）
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    # 私有 target 目录（避免与他人 lane 抢同一把锁）。
    # **不设默认值** —— 缺省取系统临时目录下的 `rigin-st-target`，
    # 以免在非 Windows 平台上生成形如 `E:\DevCache\...` 的畸形目录名。
    [string]$TargetDir = '',
    # cargo 可执行文件（默认取 PATH 上的 rustup proxy —— 它按仓库根
    # rust-toolchain.toml 解析 toolchain，与 CI 的 1.98.0 一致）
    [string]$Cargo = '',
    # 只跑指定场景（默认全部 AC-01~08）。每个值是 libtest 的**单个**
    # 过滤串（子串匹配）；给多个时**逐个串行执行**（libtest 只接受
    # 一个位置过滤参数，`a|b` 不是正则）。
    [string[]]$Only = @(),
    # 编译并行度（`-j`）。本机内存吃紧 ⇒ 缺省 1；CI 可传 0（= **不传** `-j`，用满核
    # —— cargo **拒绝** `-j 0`，报 `jobs may not be 0`）。
    [int]$Jobs = 1,
    # 只聚合已有分片，**不**执行场景（供 CI 先跑 cargo test 再聚合的用法）
    [switch]$AggregateOnly
)

$ErrorActionPreference = 'Continue'

# 场景集合**固定为 8 条**（`docs/09-st-test-design/07-acceptance.md` 的 `AC-01~08`，
# 分片 `scenario_id` = `ST-AC-01` ~ `ST-AC-08`）⇒ **缺失的分片补 `fail`**，
# 聚合结果的 `scenario_total` **恒为 8**（与 `run_exit_criteria.ps1` 的 `CriteriaIds` 同构）。
$ScenarioIds = @(
    'ST-AC-01', 'ST-AC-02', 'ST-AC-03', 'ST-AC-04',
    'ST-AC-05', 'ST-AC-06', 'ST-AC-07', 'ST-AC-08'
)

if ([string]::IsNullOrWhiteSpace($Cargo)) {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) {
        $Cargo = $cmd.Source
    }
    else {
        # 与 `run_ci_gates.ps1` 同口径：优先用 **rustup proxy**
        # （`<CARGO_HOME>/bin/cargo.exe`）—— proxy 按 `rust-toolchain.toml`
        # 解析版本（本机实测 = cargo 1.98.0）；**不要**退到某个 toolchain 目录里的
        # cargo.exe（那会绕过 1.98 pin）。
        $proxy = Join-Path $env:CARGO_HOME 'bin\cargo.exe'
        if (-not [string]::IsNullOrWhiteSpace($env:CARGO_HOME) -and (Test-Path $proxy)) {
            $Cargo = $proxy
        }
        else {
            Write-Host 'cargo 未找到（PATH 上没有 cargo，且 $CARGO_HOME\bin\cargo.exe 不存在）' -ForegroundColor Red
            exit 2
        }
    }
}

if (-not (Test-Path $Cargo)) {
    Write-Host "cargo 未找到: $Cargo" -ForegroundColor Red
    exit 2
}

if ([string]::IsNullOrWhiteSpace($TargetDir)) {
    $TargetDir = Join-Path ([System.IO.Path]::GetTempPath()) 'rigin-st-target'
}

$env:CARGO_TARGET_DIR = $TargetDir
$env:RUSTFLAGS = '-D warnings'
$env:RUST_BACKTRACE = '1'
# ⚠️ **`$RepoRoot` 必须绝对化** —— CI 传 `-RepoRoot .`（**相对**）⇒ 报告目录环境变量
# 会变成**相对路径**；而 `cargo test` 把测试进程的 CWD 设为**包根**（`uai-tests/`）、
# 聚合脚本的 CWD 是**仓库根** ⇒ 分片落进 `uai-tests/reports/...`、聚合在仓库根
# **找不到** ⇒ 8 条验收场景 全被判 fail（2026-12-25 第 36 轮 CI 红灯的根因，见审计
# §7.37.16）。绝对化后两侧拿到**同一个绝对路径**。
if (-not (Test-Path -LiteralPath $RepoRoot)) {
    Write-Host "仓库根不存在: $RepoRoot" -ForegroundColor Red
    exit 2
}
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path
# 报告目录（§13 的 `reports/st/`）；可由外部覆盖（CI 里指向 artifact 目录）
if ([string]::IsNullOrWhiteSpace($env:UAI_ST_REPORT_DIR)) {
    $env:UAI_ST_REPORT_DIR = Join-Path $RepoRoot 'reports/st'
}

Push-Location $RepoRoot
try {
    Write-Host "REPO=$RepoRoot"
    Write-Host "CARGO=$Cargo  TARGET_DIR=$TargetDir  REPORT_DIR=$env:UAI_ST_REPORT_DIR  JOBS=$Jobs"
    # `rustc` 未必在 PATH 上（cargo 是 rustup proxy，自己解析 toolchain），
    # 故**不**裸调 `rustc --version`（在 CI 上会直接报错）。
    $rustcCmd = Get-Command rustc -ErrorAction SilentlyContinue
    if ($rustcCmd) {
        Write-Host ("rustc: " + (& $rustcCmd.Source --version))
    }
    else {
        Write-Host 'rustc: (不在 PATH 上；toolchain 由 cargo proxy 按 rust-toolchain.toml 解析)'
    }

    $testExit = 0

    # ⚠️ **cargo 拒绝 `-j 0`**（报 `error: jobs may not be 0`，exit 101）⇒
    # `Jobs <= 0` 一律解释为「**不传** `-j`」＝ 用满核（cargo 的默认行为）。
    # CI 传 `-Jobs 0` 就是走这条路径；此前三个脚本都把 `-j 0` 直接交给 cargo
    # ⇒ CI 的 `system-test` job 必红（2026-12-25 第 36 轮首次暴露，见审计 §7.37.12）。
    $jobArgs = @()
    if ($Jobs -gt 0) { $jobArgs = @('-j', "$Jobs") }

    if (-not $AggregateOnly) {
        # ---- 0. 清掉上一次的旧分片 ----
        # ⚠️ **门禁不得把上一次的旧结果当成这一次的结果** —— 若本次用例在写分片前
        # 就 panic，残留分片会让聚合读到**过期**结论 ⇒ **假绿**
        # （2026-12-25 第 36 轮本地复现时踩到：分片被写进了 ``uai-tests/reports/st/``，
        #  聚合却读到仓库根的**旧**分片 ⇒ 报出 0.5 / 0.5 的**假绿**，见审计 §7.37.16）。
        if (Test-Path -LiteralPath $env:UAI_ST_REPORT_DIR) {
            Get-ChildItem -LiteralPath $env:UAI_ST_REPORT_DIR -Filter 'ST-*.json' -File -ErrorAction SilentlyContinue |
                ForEach-Object { Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue }
        }
        # ---- 0. 先构建 uai-cli ----
        # ST-AC-05 会**真的调用** `uai-cli` 二进制（`corrections` 子命令），
        # 而 `cargo test -p uai-tests --test st_acceptance` **不会**构建
        # 另一个包的二进制 ⇒ 必须显式构建，否则 ST 用例找不到二进制。
        Write-Host ''
        Write-Host '===== BUILD uai-cli ====='
        & $Cargo build -p uai-cli @jobArgs
        if ($LASTEXITCODE -ne 0) {
            Write-Host "构建 uai-cli 失败 (exit=$LASTEXITCODE)" -ForegroundColor Red
            exit $LASTEXITCODE
        }

        # ---- 1. 执行 ST 场景 ----
        # libtest 的过滤参数是**位置参数**且只接受一个 ⇒ 多场景时逐个执行。
        $cargoArgs = @('test', '-p', 'uai-tests', '--test', 'st_acceptance') + $jobArgs + @('--', '--nocapture', '--test-threads=1')
        Write-Host ''
        Write-Host '===== ST SCENARIOS ====='
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        if ($Only.Count -gt 0) {
            foreach ($scenario in $Only) {
                Write-Host "--- scenario filter: $scenario ---"
                & $Cargo @cargoArgs $scenario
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
        Write-Host '===== ST SCENARIOS（跳过：-AggregateOnly）====='
    }

    # ---- 2. 聚合分片 ----
    $reportDir = $env:UAI_ST_REPORT_DIR
    if (-not (Test-Path $reportDir)) {
        Write-Host "无报告目录（场景未写出分片）: $reportDir" -ForegroundColor Yellow
        $results = @()
        $resultSources = @()
    }
    else {
        $results = @()
        # 与 `$results` **索引对齐**的分片文件名（供重复分片自检定位）
        $resultSources = @()
        # ⚠️ **聚合必须幂等**（2026-12-23 第 30 轮修正）：
        # ① 上一轮**自己产出的聚合文件** `st-report.json` 就落在同一目录里，而
        #    Windows 上 `Get-ChildItem -Filter 'ST-*.json'` **大小写不敏感**
        #    ⇒ `st-report.json` 会被匹配上 ⇒ 被当成第 9 个「场景」⇒
        #    `scenario_total` = 9、`acceptance_pass_rate` 由 5/8 = **0.625**
        #    变成 5/9 = **0.5556** —— **KPI 指标被静默污染**。
        # ② 只按文件名排除不够（任何同名/同前缀的产物都会重演）⇒ 追加
        #    **内容校验**：必须有非空 `scenario_id` ＋ 合法 `verdict`。
        Get-ChildItem -Path $reportDir -Filter 'ST-*.json' -File |
            Where-Object {
                $_.Name -notlike '*-metrics.json' -and
                $_.Name -notlike 'st-report*'
            } |
            ForEach-Object {
                try {
                    $rec = Get-Content -LiteralPath $_.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
                    $hasId = $rec.PSObject.Properties.Name -contains 'scenario_id'
                    $hasVerdict = $rec.PSObject.Properties.Name -contains 'verdict'
                    if ($hasId -and $hasVerdict -and
                        -not [string]::IsNullOrWhiteSpace($rec.scenario_id) -and
                        $rec.verdict -in @('pass', 'partial', 'fail')) {
                        # ⚠️ **预期 id 清单外的分片**（2026-12-25 第 37 轮补入，与
                        # `run_exit_criteria.ps1` 的「跳过未知准则分片」**同构**）——
                        # 补齐逻辑按清单构造报告 ⇒ 清单外的分片**不会**进入报告 ⇒
                        # 必须**显式告警**，否则「多出来的场景」会被**静默丢弃**。
                        if ($ScenarioIds -notcontains $rec.scenario_id) {
                            Write-Host "跳过未知场景分片: $($_.Name) (scenario_id=$($rec.scenario_id))" -ForegroundColor Yellow
                        }
                        else {
                            $results += $rec
                            $resultSources += $_.Name
                        }
                    }
                    else {
                        Write-Host "跳过非场景分片: $($_.Name)" -ForegroundColor Yellow
                    }
                }
                catch {
                    Write-Host "分片解析失败: $($_.FullName)" -ForegroundColor Yellow
                }
            }
        # ⚠️ **排序必须成对**（记录 ＋ 来源文件名）—— 第 38 轮自审发现：
        #    只排 `$results` 而不排 `$resultSources` ⇒ 两个数组**索引错位**
        #    ⇒ 重复分片时**报给操作者的文件名会指错**（检测结论仍正确，但定位信息错误）。
        #    ⇒ 这里把「记录 ＋ 文件名」打成对再排序，保持「索引对齐」不变式。
        if ($results.Count -gt 0) {
            $paired = @()
            for ($i = 0; $i -lt $results.Count; $i++) {
                $paired += [pscustomobject]@{ rec = $results[$i]; source = $resultSources[$i] }
            }
            $paired = @($paired | Sort-Object { $_.rec.scenario_id })
            $results = @($paired | ForEach-Object { $_.rec })
            $resultSources = @($paired | ForEach-Object { $_.source })
        }
    }

    # ---- 2.45 重复分片自检（**必须在补齐之前**）----
    # ⚠️ **第 38 轮自纠（审计 §7.39）**：第 37 轮的「按预期 id 清单补齐」使
    # **重复分片检测失效** —— 补齐按清单构造报告 ⇒ 补齐后 `$results` 恒为「一 id 一条」
    # ⇒ 放在补齐**之后**的互异性检查**永远**不可能触发 ⇒ 重复分片被**静默择一**。
    # **实测（机器判定 `M_DUP_REGRESSION_CONFIRMED`）**：在重复分片判定为 `pass` 时，
    # 第 37 轮版脚本 **exit 0（绿）** 且 `acceptance_pass_rate` 由 **0.625** 静默抬高到
    # **0.75**；第 36 轮末的旧脚本 **exit 1（红）** ⇒ **这是第 37 轮引入的回归**。
    # ⇒ 修复：把互异性检查移到**原始**分片集合上（补齐之前）。
    $dupMap = @{}
    for ($i = 0; $i -lt $results.Count; $i++) {
        $sid = $results[$i].scenario_id
        if (-not $dupMap.ContainsKey($sid)) { $dupMap[$sid] = @() }
        $dupMap[$sid] += $resultSources[$i]
    }
    $dups = @($dupMap.GetEnumerator() | Where-Object { $_.Value.Count -gt 1 })
    if ($dups.Count -gt 0) {
        foreach ($d in $dups) {
            Write-Host ("重复场景分片: {0}（{1} 份: {2}）" -f $d.Key, $d.Value.Count, ($d.Value -join ', ')) -ForegroundColor Red
        }
        Write-Host '⇒ 同一场景出现多份分片：要么是残留，要么是写分片的代码有 bug ⇒ 聚合器**不得**静默择一（那会让 KPI 取决于文件名排序）' -ForegroundColor Red
        exit 1
    }

    # ---- 2.5 缺失分片补 `fail`（**报告恒 8 条**）----
    # ⚠️ **「0 条场景」会让 `$failed` = 0** ⇒ `if ($failed -gt 0)` **不触发**
    # ⇒ **空报告也 exit 0**（2026-12-25 v0.3.8 的 CI 实录：ST 与 UC 两步在**空报告**下
    #   **绿灯** —— 只有退出准则那步红，因为它把缺失分片补成了 fail）。
    # ⇒ 这里与 `run_exit_criteria.ps1` **同构**：按预期 id 清单补齐，缺失即 `fail`
    # ⇒ 报告条数恒为 8、缺失必红 ⇒ **空报告无法再伪装成绿灯**。
    $byId = @{}
    foreach ($r in $results) {
        if (-not $byId.ContainsKey($r.scenario_id)) { $byId[$r.scenario_id] = $r }
    }
    $padded = @()
    foreach ($sid in $ScenarioIds) {
        if ($byId.ContainsKey($sid)) {
            $padded += $byId[$sid]
        }
        else {
            Write-Host "缺失场景分片: $sid ⇒ 记为 fail" -ForegroundColor Yellow
            $padded += [pscustomobject]@{
                scenario_id = $sid
                verdict = 'fail'
                elapsed_ms = 0
                notes = @('报告分片缺失：用例可能在写分片前 panic')
            }
        }
    }
    $results = $padded

    # ---- 3. 汇总（§12.7.5 `acceptance_pass_rate`） ----
    $total = $results.Count
    $passed = @($results | Where-Object { $_.verdict -eq 'pass' }).Count
    $partial = @($results | Where-Object { $_.verdict -eq 'partial' }).Count
    $failed = @($results | Where-Object { $_.verdict -eq 'fail' }).Count
    $rate = if ($total -gt 0) { [math]::Round($passed / $total, 4) } else { 0.0 }

    # 幂等性自检：场景数必须等于**互异** `scenario_id` 数（否则有重复分片）
    $distinctIds = @($results | ForEach-Object { $_.scenario_id } | Sort-Object -Unique)
    if ($distinctIds.Count -ne $total) {
        Write-Host "场景数($total)与互异 scenario_id 数($($distinctIds.Count))不一致 —— 存在重复分片" -ForegroundColor Red
        exit 1
    }

    $latencies = @($results | Where-Object { $null -ne $_.elapsed_ms } | ForEach-Object { [double]$_.elapsed_ms } | Sort-Object)
    $p50 = if ($latencies.Count -gt 0) { $latencies[[math]::Floor($latencies.Count * 0.5)] } else { 0.0 }
    $p95 = if ($latencies.Count -gt 0) { $latencies[[math]::Min($latencies.Count - 1, [math]::Ceiling($latencies.Count * 0.95) - 1)] } else { 0.0 }
    # §7.5 的度量采集口径要求 `latency_p50/p95/p99` **三个**分位（此前只算到 p95）。
    $p99 = if ($latencies.Count -gt 0) { $latencies[[math]::Min($latencies.Count - 1, [math]::Ceiling($latencies.Count * 0.99) - 1)] } else { 0.0 }

    # ---- 2.6 吞吐度量（§12.7.5 `throughput`）----
    # ⚠️ **第 39 轮断链修复（审计 §7.40）**：`uai-tests/tests/st_acceptance.rs` 的 ST-AC-04
    # 会写出 `ST-AC-04-metrics.json`（含 `throughput_assets_per_sec`），其源码注释明写
    # 「**吞吐度量（§12.7.5 `throughput`）—— 供聚合脚本取用**」—— 但 §2 的分片扫描**必须**
    # 排除 `*-metrics.json`（否则它会被当成第 9 个「场景」⇒ `scenario_total` 由 8 变 9
    # ⇒ KPI 被静默污染，见第 30 轮修正）⇒ 原实现下该指标**从未进入报告**
    # ⇒ `UAI-ST-001` §12.7.5 的 `throughput` 指标**断了链**（用例算了、没人取）。
    # ⇒ 修法：**按名**读取该度量文件（**不放宽**分片过滤规则）。
    $metricsPath = Join-Path $reportDir 'ST-AC-04-metrics.json'
    $throughputAssetsPerSec = $null
    if (Test-Path -LiteralPath $metricsPath) {
        try {
            $metricsDoc = Get-Content -LiteralPath $metricsPath -Raw -Encoding UTF8 | ConvertFrom-Json
            if ($metricsDoc.PSObject.Properties.Name -contains 'throughput_assets_per_sec') {
                $throughputAssetsPerSec = $metricsDoc.throughput_assets_per_sec
            }
            else {
                Write-Host "度量文件缺少 throughput_assets_per_sec: $metricsPath" -ForegroundColor Yellow
            }
        }
        catch {
            Write-Host "度量文件解析失败: $metricsPath" -ForegroundColor Yellow
        }
    }
    else {
        Write-Host "无吞吐度量文件（ST-AC-04 未写出）: $metricsPath" -ForegroundColor Yellow
    }

    $summary = [ordered]@{
        generated_by = 'scripts/run_st_acceptance.ps1'
        repo = $RepoRoot
        scenario_total = $total
        scenario_passed = $passed
        scenario_partial = $partial
        scenario_failed = $failed
        acceptance_pass_rate = $rate
        latency_p50_ms = [math]::Round($p50, 2)
        latency_p95_ms = [math]::Round($p95, 2)
        latency_p99_ms = [math]::Round($p99, 2)
        throughput_assets_per_sec = $throughputAssetsPerSec
        scenarios = @($results | ForEach-Object {
                [ordered]@{
                    scenario_id = $_.scenario_id
                    verdict = $_.verdict
                    elapsed_ms = $_.elapsed_ms
                    notes = @($_.notes)
                }
            })
    }

    $jsonPath = Join-Path $reportDir 'st-report.json'
    $mdPath = Join-Path $reportDir 'st-report.md'
    New-Item -ItemType Directory -Force -Path $reportDir | Out-Null
    [System.IO.File]::WriteAllText(
        $jsonPath,
        ($summary | ConvertTo-Json -Depth 8),
        [System.Text.UTF8Encoding]::new($false))

    $md = @()
    $md += '# ST 验收报告（`UAI-ST-001` §7 AC-01~08）'
    $md += ''
    $md += "- 场景总数: **$total**（pass **$passed** ／ partial **$partial** ／ fail **$failed**）"
    # ⚠️ 反引号在 PowerShell 的双引号字符串里是**转义字符**：`` `a `` 会变成 BEL（U+0007）
    # ⇒ 原写法 ``"- `acceptance_pass_rate`: ..."`` 把首字母 `a` 吃掉了，报告里渲染成
    # "cceptance_pass_rate"。Markdown 代码跨度须用**双反引号**转义。
    $md += "- ``acceptance_pass_rate``: **$rate**（partial **不计入**通过 —— 未闭合就是未闭合）"
    $md += "- 延迟: p50 = **$([math]::Round($p50, 2)) ms** ／ p95 = **$([math]::Round($p95, 2)) ms** ／ p99 = **$([math]::Round($p99, 2)) ms**"
    if ($null -ne $throughputAssetsPerSec) {
        $md += "- 吞吐（§12.7.5 ``throughput``）: **$([math]::Round($throughputAssetsPerSec, 4))** 资产/秒（来源 ``ST-AC-04-metrics.json``）"
    }
    else {
        $md += "- 吞吐（§12.7.5 ``throughput``）: **未采集**（``ST-AC-04-metrics.json`` 缺失或无该字段）"
    }
    $md += ''
    $md += '| 场景 | 判定 | 耗时 (ms) | 说明 |'
    $md += '|---|---|---|---|'
    foreach ($r in $summary.scenarios) {
        $notes = ($r.notes -join '；')
        $md += "| $($r.scenario_id) | $($r.verdict) | $($r.elapsed_ms) | $notes |"
    }
    $md += ''
    [System.IO.File]::WriteAllText(
        $mdPath,
        (($md -join "`r`n") + "`r`n"),
        [System.Text.UTF8Encoding]::new($false))

    Write-Host ''
    Write-Host '===== ST REPORT ====='
    Write-Host "scenarios: $total  pass: $passed  partial: $partial  fail: $failed"
    Write-Host "acceptance_pass_rate: $rate"
    Write-Host "latency_ms: p50=$([math]::Round($p50, 2))  p95=$([math]::Round($p95, 2))  p99=$([math]::Round($p99, 2))"
    Write-Host "report: $jsonPath"
    Write-Host "report: $mdPath"

    # ---- 4. KPI 契约校验（第 39 轮新增，审计 §7.40）----
    # ⚠️ **由明细独立重算** KPI 并与报告逐项比对 ⇒ 杜绝「汇总与明细脱钩」
    # （与 BACKLOG 账单自检同构的失败模式）。校验器是**独立实现**：重新读盘、只从明细数组
    # 重算 ⇒ 与执行器的计算路径**互不依赖**。
    $kpiChecker = Join-Path $PSScriptRoot 'check_kpi_contract.ps1'
    & $kpiChecker -ReportPath $jsonPath -Kind 'st' -MetricsPath $metricsPath
    if ($LASTEXITCODE -ne 0) {
        Write-Host 'KPI 契约校验失败 ⇒ 报告的汇总字段与明细不一致' -ForegroundColor Red
        exit 1
    }

    if ($testExit -ne 0) {
        Write-Host "ST 场景执行失败 (exit=$testExit)" -ForegroundColor Red
        exit $testExit
    }
    if ($failed -gt 0) {
        Write-Host "存在失败场景: $failed" -ForegroundColor Red
        exit 1
    }
    exit 0
}
finally {
    Pop-Location
}
