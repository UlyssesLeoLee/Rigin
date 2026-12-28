#!/usr/bin/env pwsh
<#
.SYNOPSIS
    KPI 契约校验器（第 39 轮新增）：校验执行器产出的报告，并**由明细独立重算** KPI。

.DESCRIPTION
    ⚠️ **为什么需要它**（审计 §7.40）：
    报告里同时写着「汇总字段」（`scenario_passed` / `acceptance_pass_rate` …）与
    「明细数组」（`scenarios[]` / `criteria[]`）。二者一旦脱钩，KPI 就是**自说自话**
    —— 这与本仓 BACKLOG 账单自检要防的「汇总与明细脱钩」是**同一类失败模式**。

    本脚本**不复用**执行器的计算路径：它重新读盘、重新解析 JSON、**只从明细数组**
    重算**全部汇总数值字段**（KPI ＋ 人工残留计数 ＋ 延迟分位 ＋ ST 吞吐），再与报告里的
    汇总字段**逐项比对**；任何不一致 ⇒ 逐条打印 ⇒ **exit 1**。

    **判定口径（与 `UAI-ST-001` §12.7.5 一致）**：
    - `*_passed` ＝ 明细中 `verdict == 'pass'` 的条数（**partial 不计入通过**）
    - `*_total` ＝ 明细数组的条数
    - `*_pass_rate` ＝ `round(passed / total, 4)`
    - `exit_criteria_closure_rate` ＝ `round(closed / total, 4)`，
      其中 `closed` ＝ `verdict == 'pass'` **且** `manual_residue` 为空的条数
    - `exit_criteria_with_manual_residue` ＝ 明细中 `manual_residue` 非空的条数（**仅 EXIT**）
    - `latency_p50/p95/p99_ms` ＝ 由明细 `elapsed_ms` 按**与执行器逐字相同的算法**重算
      （`p50` = `sorted[Floor(n*0.5)]`；`p95`/`p99` = `sorted[Min(n-1, Ceiling(n*q)-1)]`；保留 2 位小数）

    **零依赖、跨平台**（只用 PowerShell 内建 cmdlet）。

.PARAMETER ReportPath
    报告 JSON 的路径。

.PARAMETER Kind
    报告种类：`st`（`acceptance_pass_rate`）／ `uc`（`scenario_pass_rate`）／
    `exit`（`exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate`）。

.PARAMETER MetricsPath
    可选。ST 报告对应的吞吐度量文件（`ST-AC-04-metrics.json`）——
    若存在，则报告里的 `throughput_assets_per_sec` 必须与它**逐值相等**；
    若不存在，则报告里该字段必须为 `null`（**不得编造**）。

.EXAMPLE
    pwsh -NoProfile -File scripts/check_kpi_contract.ps1 -ReportPath reports/st/st-report.json -Kind st -MetricsPath reports/st/ST-AC-04-metrics.json
#>
param(
    [Parameter(Mandatory = $true)][string]$ReportPath,
    [Parameter(Mandatory = $true)][ValidateSet('st', 'uc', 'exit')][string]$Kind,
    [string]$MetricsPath = ''
)

$ErrorActionPreference = 'Stop'

$contracts = @{
    st = @{
        ItemsField   = 'scenarios'
        IdField      = 'scenario_id'
        TotalField   = 'scenario_total'
        PassedField  = 'scenario_passed'
        PartialField = 'scenario_partial'
        FailedField  = 'scenario_failed'
        RateField    = 'acceptance_pass_rate'
        ClosureField = ''
        ResidueField = ''
    }
    uc = @{
        ItemsField   = 'scenarios'
        IdField      = 'scenario_id'
        TotalField   = 'scenario_total'
        PassedField  = 'scenario_passed'
        PartialField = 'scenario_partial'
        FailedField  = 'scenario_failed'
        RateField    = 'scenario_pass_rate'
        ClosureField = ''
        ResidueField = ''
    }
    exit = @{
        ItemsField   = 'criteria'
        IdField      = 'criterion_id'
        TotalField   = 'exit_criteria_total'
        PassedField  = 'exit_criteria_passed'
        PartialField = 'exit_criteria_partial'
        FailedField  = 'exit_criteria_failed'
        RateField    = 'exit_criteria_pass_rate'
        ClosureField = 'exit_criteria_closure_rate'
        ResidueField = 'exit_criteria_with_manual_residue'
    }
}

$c = $contracts[$Kind]
$errors = New-Object System.Collections.Generic.List[string]

function Add-Err([string]$m) { $errors.Add($m) }

function Same-Number($a, $b) {
    if ($null -eq $a -or $null -eq $b) { return $false }
    try {
        return ([math]::Round([double]$a, 6) -eq [math]::Round([double]$b, 6))
    }
    catch { return $false }
}

Write-Host "===== KPI 契约校验（kind=$Kind）====="
Write-Host "REPORT=$ReportPath"

if (-not (Test-Path -LiteralPath $ReportPath)) {
    Write-Host "❌ 报告文件不存在: $ReportPath" -ForegroundColor Red
    exit 1
}

try {
    $rpt = Get-Content -LiteralPath $ReportPath -Raw -Encoding UTF8 | ConvertFrom-Json
}
catch {
    Write-Host "❌ 报告不是合法 JSON: $ReportPath（$($_.Exception.Message)）" -ForegroundColor Red
    exit 1
}

# ---- 1. 必备字段存在 ----
$required = @('generated_by', 'repo', $c.TotalField, $c.PassedField, $c.PartialField,
    $c.FailedField, $c.RateField, 'latency_p50_ms', 'latency_p95_ms', 'latency_p99_ms', $c.ItemsField)
if ($c.ClosureField) { $required += $c.ClosureField }
if ($c.ResidueField) { $required += $c.ResidueField }
if ($Kind -eq 'st') { $required += 'throughput_assets_per_sec' }
$present = @($rpt.PSObject.Properties.Name)
foreach ($f in $required) {
    if ($present -notcontains $f) { Add-Err "报告缺少必备字段: $f" }
}
if ($errors.Count -gt 0) {
    foreach ($e in $errors) { Write-Host "❌ $e" -ForegroundColor Red }
    Write-Host "KPI_CONTRACT_FAIL kind=$Kind errors=$($errors.Count)" -ForegroundColor Red
    exit 1
}

# ---- 2. **由明细独立重算** ----
$items = @($rpt.($c.ItemsField))
$total = $items.Count
$passed = @($items | Where-Object { $_.verdict -eq 'pass' }).Count
$partial = @($items | Where-Object { $_.verdict -eq 'partial' }).Count
$failed = @($items | Where-Object { $_.verdict -eq 'fail' }).Count
$rate = if ($total -gt 0) { [math]::Round($passed / $total, 4) } else { 0.0 }

# 明细 id 必须互异（重复 ⇒ 事实来源不唯一）
$ids = @($items | ForEach-Object { $_.($c.IdField) })
foreach ($g in @($ids | Group-Object | Where-Object { $_.Count -gt 1 })) {
    Add-Err ("明细 id 重复: {0}（{1} 次）" -f $g.Name, $g.Count)
}
# 明细 id 不得为空
foreach ($i in $items) {
    if ([string]::IsNullOrWhiteSpace([string]$i.($c.IdField))) {
        Add-Err ("明细存在空 id（verdict=" + $i.verdict + "）")
    }
}
# 判定值必须合法
foreach ($i in $items) {
    if ($i.verdict -notin @('pass', 'partial', 'fail')) {
        Add-Err ("明细判定值非法: {0} => {1}" -f $i.($c.IdField), $i.verdict)
    }
}

# ---- 3. 与报告里的汇总字段逐项比对 ----
if ([int]$rpt.($c.TotalField) -ne $total) {
    Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}" -f $c.TotalField, $rpt.($c.TotalField), $total)
}
if ([int]$rpt.($c.PassedField) -ne $passed) {
    Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}（partial 不得计入通过）" -f $c.PassedField, $rpt.($c.PassedField), $passed)
}
if ([int]$rpt.($c.PartialField) -ne $partial) {
    Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}" -f $c.PartialField, $rpt.($c.PartialField), $partial)
}
if ([int]$rpt.($c.FailedField) -ne $failed) {
    Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}" -f $c.FailedField, $rpt.($c.FailedField), $failed)
}
if (-not (Same-Number $rpt.($c.RateField) $rate)) {
    Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}" -f $c.RateField, $rpt.($c.RateField), $rate)
}

# ---- 4. closure_rate（仅 EXIT）：`verdict == pass` 且 `manual_residue` 为空 ----
if ($c.ClosureField) {
    $closed = @($items | Where-Object { $_.verdict -eq 'pass' -and @($_.manual_residue).Count -eq 0 }).Count
    $closure = if ($total -gt 0) { [math]::Round($closed / $total, 4) } else { 0.0 }
    if (-not (Same-Number $rpt.($c.ClosureField) $closure)) {
        Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}（闭合 ＝ verdict=pass 且人工残留为空）" -f $c.ClosureField, $rpt.($c.ClosureField), $closure)
    }
}

# ---- 4b. 人工残留计数（仅 EXIT）：必须等于明细中 `manual_residue` 非空的条数 ----
# ⚠️ **第 40 轮补齐（审计 §7.41）**：第 39 轮版**完全不校验**该字段 ⇒
# 实测把 `exit_criteria_with_manual_residue` 改成 99 仍是 **exit 0（假绿）**。
if ($c.ResidueField) {
    $withResidue = @($items | Where-Object { @($_.manual_residue).Count -gt 0 }).Count
    if ([int]$rpt.($c.ResidueField) -ne $withResidue) {
        Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}（manual_residue 非空的条数）" -f $c.ResidueField, $rpt.($c.ResidueField), $withResidue)
    }
}

# ---- 4c. 延迟分位（三个 kind 都有）：必须等于由明细 `elapsed_ms` 重算的值 ----
# ⚠️ **第 40 轮补齐（审计 §7.41）**：第 39 轮版**只查这三个字段存在** ⇒
# 实测把 `latency_p95_ms` 改成 999999.99 仍是 **exit 0（假绿）**。
# 算法**必须与三个执行器逐字一致**（`run_st_acceptance.ps1` / `run_st_uc_scenarios.ps1` /
# `run_exit_criteria.ps1` 三处的 `p50` / `p95` / `p99` 计算）：
#   sorted = 明细 `elapsed_ms`（非 null）升序；p50 = sorted[Floor(n*0.5)]；
#   p95/p99 = sorted[Min(n-1, Ceiling(n*q)-1)]；写报告时 `Round(..., 2)`。
$lat = @($items | Where-Object { $null -ne $_.elapsed_ms } | ForEach-Object { [double]$_.elapsed_ms } | Sort-Object)
$reP50 = if ($lat.Count -gt 0) { $lat[[math]::Floor($lat.Count * 0.5)] } else { 0.0 }
$reP95 = if ($lat.Count -gt 0) { $lat[[math]::Min($lat.Count - 1, [math]::Ceiling($lat.Count * 0.95) - 1)] } else { 0.0 }
$reP99 = if ($lat.Count -gt 0) { $lat[[math]::Min($lat.Count - 1, [math]::Ceiling($lat.Count * 0.99) - 1)] } else { 0.0 }
foreach ($pair in @(
        @('latency_p50_ms', $reP50),
        @('latency_p95_ms', $reP95),
        @('latency_p99_ms', $reP99))) {
    $field = $pair[0]
    $expect = [math]::Round([double]$pair[1], 2)
    if (-not (Same-Number $rpt.$field $expect)) {
        Add-Err ("{0} 不一致：报告 {1} vs 明细重算 {2}（分位算法同执行器：p50=Floor(n*0.5)；p95/p99=Min(n-1,Ceiling(n*q)-1)；保留 2 位）" -f $field, $rpt.$field, $expect)
    }
}
# ---- 5. 吞吐度量（仅 ST）：必须与度量文件逐值相等，或在度量文件缺失时为 null ----
if ($Kind -eq 'st') {
    $tp = $rpt.throughput_assets_per_sec
    if ($MetricsPath -and (Test-Path -LiteralPath $MetricsPath)) {
        try {
            $m = Get-Content -LiteralPath $MetricsPath -Raw -Encoding UTF8 | ConvertFrom-Json
            if (@($m.PSObject.Properties.Name) -notcontains 'throughput_assets_per_sec') {
                Add-Err "度量文件缺少 throughput_assets_per_sec: $MetricsPath"
            }
            elseif (-not (Same-Number $tp $m.throughput_assets_per_sec)) {
                Add-Err ("throughput_assets_per_sec 不一致：报告 {0} vs 度量文件 {1}" -f $tp, $m.throughput_assets_per_sec)
            }
        }
        catch {
            Add-Err ("度量文件解析失败: {0}（{1}）" -f $MetricsPath, $_.Exception.Message)
        }
    }
    elseif ($null -ne $tp) {
        Add-Err ("度量文件缺失（{0}）⇒ throughput_assets_per_sec 应为 null，实为 {1}" -f $MetricsPath, $tp)
    }
}

Write-Host ("明细重算: total={0} passed={1} partial={2} failed={3} rate={4}" -f $total, $passed, $partial, $failed, $rate)

if ($errors.Count -gt 0) {
    foreach ($e in $errors) { Write-Host "❌ $e" -ForegroundColor Red }
    Write-Host "KPI_CONTRACT_FAIL kind=$Kind errors=$($errors.Count)" -ForegroundColor Red
    exit 1
}

Write-Host "✅ KPI 契约与明细**逐项一致**（$($c.RateField) = $rate）" -ForegroundColor Green
Write-Host "KPI_CONTRACT_OK kind=$Kind"
exit 0
