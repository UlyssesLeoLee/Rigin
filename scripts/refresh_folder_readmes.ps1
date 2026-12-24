# 刷新 docs/ 下每个 0X-folder 的 README.md（**Python-free** 实现 ＋ 漂移检测器）。
#
# 存在理由（2026-12-24 第 32 轮）：
# `scripts/refresh_folder_readmes.py` 是仓内的目录 README 刷新器，但**本机无 Python**
# ⇒ 该脚本不可复跑 ⇒ 目录 README 与生成器模板之间**是否有漂移无从判定**。
# 本脚本是它的**等价移植**（数据表仍从 `.py` 读，**不双写**），并按第 32 轮的实测结论
# **只做漂移检测、不做覆盖写入**（理由见下方「为什么只检测不写入」）。
#
# 与 Python 版的对应关系：
# | `refresh_folder_readmes.py` | 本脚本 |
# |---|---|
# | `FOLDER_META`（title/purpose/stage/doc_id） | `Get-FolderMeta`（**从 `.py` 当文本解析**） |
# | `get_primary_doc()` | `Get-PrimaryDoc`（**从 `.py` 当文本解析**） |
# | `list_uai_docs()` / `render_readme()` | `Get-FolderReadmeText` |
# | `main()`（无条件覆盖写盘） | **只检测**：报告「模板输出 vs 已入库 README」的差异 |
#
# ⚠️ **为什么只检测不写入**（第 32 轮实测结论）：
# ① `00-project-mgmt/README.md` 是**手工维护**的（含分组小节、逐文档说明、
#    指向其它目录的链接），模板生成会**整体覆盖并摧毁**这些内容；
# ② `11-migration` / `12-maintenance` 的「上一级」链接被手工改成
#    `[← リポジトリルート](../../README.md)`，而模板写的是 `[← docs/](../README.md)`
#    ⇒ 模板**已陈旧**；
# ③ 模板的「大小」列取**原始字节数**（平台相关）⇒ 已入库值实为 **LF 口径**
#    （实测 `UAI-Migration-Plan.md` ＝ 5 456 B ⇒ 5.3 KB），本脚本按 **LF 归一**计量。
# ⇒ 在「手工内容并入模板」或「模板废弃」二者裁定之前，本脚本**只报差异、不写盘**
#    （`-Force` 可显式覆盖，但需人工确认）。
#
# 用法:
#   pwsh -NoProfile -File scripts/refresh_folder_readmes.ps1 -Check   # 漂移检测（默认）
#   pwsh -NoProfile -File scripts/refresh_folder_readmes.ps1 -Force   # 强制覆盖（危险）
#
# 输出编码：UTF-8 **无 BOM**；行尾 = **平台原生**（`[Environment]::NewLine`）。

param(
    # docs 根目录（默认取本脚本所在目录的上一级 / docs）
    [string]$DocsRoot = (Join-Path (Split-Path -Parent $PSScriptRoot) 'docs'),
    # 数据源（只读其 FOLDER_META / 主文档映射；不执行）
    [string]$PySource = (Join-Path $PSScriptRoot 'refresh_folder_readmes.py'),
    # 只检测不写盘（默认行为）
    [switch]$Check,
    # 强制覆盖已入库 README（**危险**：会摧毁手工维护的内容）
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------------------
# 数据表解析（从 .py 当文本解析，不复制、不执行）
# ---------------------------------------------------------------------------

function Get-FolderMeta {
    param([string]$PyPath)

    if (-not (Test-Path -LiteralPath $PyPath)) {
        throw "找不到数据源脚本（只读其 FOLDER_META）: $PyPath"
    }
    $py = [System.IO.File]::ReadAllText($PyPath)

    $blockPattern = '(?s)"(?<folder>[0-9]{2}-[a-z0-9-]+)":\s*\{(?<body>[^\}]*)\}'
    $meta = [ordered]@{}
    foreach ($m in [regex]::Matches($py, $blockPattern)) {
        $body = $m.Groups['body'].Value
        $e = [ordered]@{}
        foreach ($f in @('title', 'purpose', 'stage', 'doc_id')) {
            $fm = [regex]::Match($body, ('"' + $f + '":\s*"([^"]*)"'))
            if (-not $fm.Success) { throw "FOLDER_META['$($m.Groups['folder'].Value)'] 缺字段 $f" }
            $e[$f] = $fm.Groups[1].Value
        }
        $meta[$m.Groups['folder'].Value] = $e
    }
    if ($meta.Count -eq 0) { throw "未能从 $PyPath 解析出 FOLDER_META（格式已变？）" }
    return $meta
}

function Get-PrimaryDoc {
    param([string]$PyPath)

    if (-not (Test-Path -LiteralPath $PyPath)) {
        throw "找不到数据源脚本（只读其主文档映射）: $PyPath"
    }
    $py = [System.IO.File]::ReadAllText($PyPath)

    $m = [regex]::Match($py, '(?s)def get_primary_doc.*?mapping\s*=\s*\{(?<body>[^}]*)\}')
    if (-not $m.Success) { throw "未能从 $PyPath 解析出 get_primary_doc 的映射表（格式已变？）" }
    $map = [ordered]@{}
    foreach ($e in [regex]::Matches($m.Groups['body'].Value, '"(?<k>[^"]*)":\s*"(?<v>[^"]*)"')) {
        $map[$e.Groups['k'].Value] = $e.Groups['v'].Value
    }
    return $map
}

# ---------------------------------------------------------------------------
# 渲染（与 Python 版 render_readme 逐条对应）
# ---------------------------------------------------------------------------

function Get-LfSizeKb {
    param([string]$Path)
    # 「大小」列按 **LF 归一后的字节数**计（与 `generate_index.ps1` 同口径）：
    # 已入库的目录 README 是 **LF 基准**（实测 `UAI-Migration-Plan.md` 5 456 B ⇒ 5.3 KB），
    # 而原始字节数是平台相关的（Windows CRLF 工作树会大出「每行 1 字节」）。
    $raw = [System.IO.File]::ReadAllBytes($Path)
    $cr = 0
    foreach ($b in $raw) { if ($b -eq 13) { $cr++ } }
    return [Math]::Round(($raw.Length - $cr) / 1024, 1)
}

function Get-FolderReadmeText {
    param([string]$Folder, $Meta, $PrimaryMap, [string]$Root)

    $folderPath = Join-Path $Root $Folder
    $title = $Meta['title']
    $purpose = $Meta['purpose']
    $stage = $Meta['stage']
    $docId = $Meta['doc_id']
    $primary = if ($PrimaryMap.Contains($Folder)) { $PrimaryMap[$Folder] } else { '' }

    # 文档清单：目录下全部 UAI-*.md（主文档 + 补充文档），按名排序
    $docLines = @()
    if (Test-Path -LiteralPath $folderPath) {
        foreach ($d in (Get-ChildItem -LiteralPath $folderPath -Filter 'UAI-*.md' -File | Sort-Object Name)) {
            $marker = if ($d.Name -eq $primary) { '**(主)**' } else { '**(补充)**' }
            $docLines += ('- [`{0}`]({0}) — {1:0.0} KB {2}' -f $d.Name, (Get-LfSizeKb $d.FullName), $marker)
        }
    }
    $docList = if ($docLines.Count -gt 0) { $docLines -join "`n" } else { '_（暂无 UAI 文档）_' }

    # 拆分文件数：形如 `[0-9][0-9]-*.md`
    $splits = @()
    if (Test-Path -LiteralPath $folderPath) {
        $splits = @(Get-ChildItem -LiteralPath $folderPath -File | Where-Object { $_.Name -match '^[0-9][0-9]-.*\.md$' } | Sort-Object Name)
    }
    $nSplits = $splits.Count

    # 子目录（有 README.md 的）
    $subLines = @()
    if (Test-Path -LiteralPath $folderPath) {
        foreach ($sf in (Get-ChildItem -LiteralPath $folderPath -Directory | Sort-Object Name)) {
            if (Test-Path -LiteralPath (Join-Path $sf.FullName 'README.md')) {
                $subLines += ('- [`{0}/`]({0}/) — 见其 [README]({0}/README.md)' -f $sf.Name)
            }
        }
    }
    $subList = $subLines -join "`n"

    $sb = New-Object System.Text.StringBuilder
    $null = $sb.Append("# $title`n`n")
    $null = $sb.Append("> **目录**: `docs/$Folder/` &nbsp;|&nbsp; **阶段**: $stage &nbsp;|&nbsp; **文档 ID**: ``$docId```n`n")
    $null = $sb.Append("## 用途`n`n")
    $null = $sb.Append("$purpose`n`n")
    $null = $sb.Append("## UAI 文档清单`n`n")
    $null = $sb.Append("$docList`n`n")
    if ($subList) {
        $null = $sb.Append("## 子目录`n`n")
        $null = $sb.Append("$subList`n`n")
    }
    if ($nSplits -gt 0) {
        $null = $sb.Append("## 拆分文件 (按 §N)`n`n")
        $null = $sb.Append("共 **$nSplits** 个按章节拆分的 md 文件，按 IPA 阶段章节顺序命名 (e.g. ``00-document-mgmt.md``, ``01-purpose.md``)。本目录下的拆分文件均以 [``$primary``]($primary) 为源文档。`n")
    }
    $null = $sb.Append("`n## 上一级`n`n")
    $null = $sb.Append("[← docs/](../README.md)`n")
    return $sb.ToString()
}

# ---------------------------------------------------------------------------
# 主流程
# ---------------------------------------------------------------------------

$meta = Get-FolderMeta -PyPath $PySource
$primaryMap = Get-PrimaryDoc -PyPath $PySource

Write-Host "DOCS_ROOT=$DocsRoot"
Write-Host ("数据源: {0}（FOLDER_META ＋ 主文档映射，只读不执行）" -f (Split-Path -Leaf $PySource))
Write-Host ''

$nl = [Environment]::NewLine
$drift = @()
$okCount = 0
foreach ($folder in $meta.Keys) {
    $folderPath = Join-Path $DocsRoot $folder
    if (-not (Test-Path -LiteralPath $folderPath)) {
        Write-Host ("  [SKIP] {0}/ (not found)" -f $folder) -ForegroundColor Yellow
        continue
    }
    $text = Get-FolderReadmeText -Folder $folder -Meta $meta[$folder] -PrimaryMap $primaryMap -Root $DocsRoot
    $target = Join-Path $folderPath 'README.md'
    $bytes = [System.Text.UTF8Encoding]::new($false).GetBytes($text.Replace("`n", $nl))

    $status = 'OK'
    $detail = ''
    if (-not (Test-Path -LiteralPath $target)) {
        $status = 'NEW'
    }
    else {
        $existing = [System.IO.File]::ReadAllText($target).Replace("`r`n", "`n")
        $expected = $text.Replace("`r`n", "`n")
        if ($existing -ne $expected) {
            $status = 'DRIFT'
            # 给出首个差异行，便于定位「哪一段是手工维护的」
            $e = $existing -split "`n"
            $x = $expected -split "`n"
            $max = [Math]::Max($e.Count, $x.Count)
            for ($i = 0; $i -lt $max; $i++) {
                $a = if ($i -lt $e.Count) { $e[$i] } else { '<缺行>' }
                $b = if ($i -lt $x.Count) { $x[$i] } else { '<缺行>' }
                if ($a -ne $b) {
                    $detail = ("第 {0} 行：已入库 [{1}] ≠ 模板 [{2}]" -f ($i + 1), $a.Trim(), $b.Trim())
                    break
                }
            }
        }
    }

    if ($status -eq 'OK') {
        $okCount++
    }
    else {
        $drift += [pscustomobject]@{ Folder = $folder; Status = $status; Detail = $detail }
    }

    if ($status -ne 'OK' -and $Force -and $status -ne 'NEW') {
        [System.IO.File]::WriteAllBytes($target, $bytes)
        Write-Host ("  WROTE {0}/README.md（--Force 覆盖）" -f $folder) -ForegroundColor Yellow
    }
    else {
        Write-Host ("  {0,-5} {1}/README.md {2}" -f $status, $folder, $detail)
    }
}

Write-Host ''
Write-Host ("一致 {0} 个目录；有差异 {1} 个目录。" -f $okCount, $drift.Count)
if ($drift.Count -eq 0) {
    Write-Host '目录 README 与生成器模板**逐字节一致** —— 无漂移。' -ForegroundColor Green
    exit 0
}

Write-Host ''
Write-Host '⚠️ 以下目录的 README 与生成器模板**不一致** —— 模板已陈旧 / README 为手工维护：' -ForegroundColor Yellow
foreach ($d in $drift) {
    Write-Host ("  [{0}] {1}/README.md" -f $d.Status, $d.Folder)
    if ($d.Detail) { Write-Host ("        {0}" -f $d.Detail) }
}
Write-Host ''
Write-Host '（**不写盘**：手工维护的内容会被模板覆盖摧毁 ⇒ remediation 见 BACKLOG **B-63**（目录 README 的唯一事实来源待裁定）／**B-61**（`.py` 的 Python-free 化））' -ForegroundColor Red
exit 1
