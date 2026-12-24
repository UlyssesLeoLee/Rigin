# 为每个拆分目录生成 README.md 索引（**Python-free** 实现）。
#
# 存在理由（2026-12-23 第 31 轮）：
# `scripts/generate_index.py` 是仓内的索引生成器，但**本机无 Python**
# （实测 `python` / `py` / `python3` 均 NOT FOUND）⇒ `docs/**/README.md` 索引
# **不可复跑** ⇒ 拆分产物变动后索引不会自动跟随。
# 本脚本是 `generate_index.py` 的**等价移植**，用 PowerShell 实现
# （`AGENTS.md` §2.4：新写自动化脚本一律用 PowerShell 或 Rust）。
#
# 与 Python 版的对应关系（**逐条等价**）：
# | `generate_index.py` | 本脚本 |
# |---|---|
# | `SOURCES`（含 `version` / `purpose` / `summary`） | `Get-IndexSpecs`（**只读文本解析**） |
# | `SLUGS`（slug 字典） | `Get-SlugTable`（**从 `split_docs.py` 读** —— 单一真源） |
# | `make_filename()` | `Get-SectionFileName` |
# | `section_ref()` | `Get-SectionRef` |
# | `generate_index()` | `New-IndexContent` |
#
# ⚠️ **数据表不双写**：
# ① `version` / `purpose` / `summary` **只存在于 `generate_index.py`** ⇒ 本脚本从该文件
#    **当文本解析**，不复制一份；
# ② slug ↔ 文件名的映射**只存在于 `split_docs.py`** ⇒ 本脚本从该文件读，
#    **不使用 `generate_index.py` 里那份重复的 `SLUGS`**（后者是历史遗留的复制品）。
# ⇒ 两边不可能漂移；且本脚本**不执行** Python，只读 `.py` 里的数据表。
#
# 链接口径（2026-12-23 第 31 轮修正）：
# 「返回原文」链接 = `../` + 源文件相对「`out_dir` **父目录**」的路径。
# 原实现直接用 `../{src}`（`src` 相对 docs 根），对**嵌套子目录** 的 `out_dir`
# （`02-basic-design/20-technology-selection`）会生成**失效链接**
# ⇒ 该目录的 README 曾被**手工**修正而生成器未同步 ⇒ 索引不可复现。
# 本口径与已入库索引**逐条一致**。
#
# 等价性证据（**逐字节**）：在本仓执行本脚本后，`git status` 必须**无任何**
# `docs/**/README.md` 改动 —— 即重新生成的索引与已入库的索引**逐字节一致**。
# 用 `-Check` 可只校验不落盘（CI 可用作漂移检测）。
#
# 用法:
#   pwsh -NoProfile -File scripts/generate_index.ps1                  # 重新生成
#   pwsh -NoProfile -File scripts/generate_index.ps1 -Check           # 只校验漂移
#   pwsh -NoProfile -File scripts/generate_index.ps1 -DocsRoot D:\x\docs
#
# 输出编码：UTF-8 **无 BOM**；行尾 = **平台原生**（`[Environment]::NewLine`），
# 与 Python `Path.write_text()` 的默认换行翻译语义一致。

param(
    # docs 根目录（默认取本脚本所在目录的上一级 / docs）
    [string]$DocsRoot = (Join-Path (Split-Path -Parent $PSScriptRoot) 'docs'),
    # 索引数据源（只读其 SOURCES 的 version/purpose/summary；不执行）
    [string]$PyIndexSource = (Join-Path $PSScriptRoot 'generate_index.py'),
    # slug 真源（只读其 SOURCES 的 slugs；不执行）
    [string]$PySplitSource = (Join-Path $PSScriptRoot 'split_docs.py'),
    # 只校验不落盘：若有差异则 exit 1 并列出差异文件
    [switch]$Check
)

$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------------------
# 数据表解析
# ---------------------------------------------------------------------------

function Get-IndexSpecs {
    param([string]$PyPath)

    if (-not (Test-Path -LiteralPath $PyPath)) {
        throw "找不到索引数据源脚本（只读其 SOURCES 数据表）: $PyPath"
    }
    $py = [System.IO.File]::ReadAllText($PyPath)

    $blockPattern = '(?s)"src":\s*"(?<src>[^"]*)",\s*' +
        '"out_dir":\s*"(?<out_dir>[^"]*)",\s*' +
        '"doc_title":\s*"(?<doc_title>[^"]*)",\s*' +
        '"doc_id":\s*"(?<doc_id>[^"]*)",\s*' +
        '"version":\s*"(?<version>[^"]*)",\s*' +
        '"purpose":\s*"(?<purpose>[^"]*)",\s*' +
        '"summary":\s*\{(?<summary>[^\}]*)\}'

    $specs = @()
    foreach ($m in [regex]::Matches($py, $blockPattern)) {
        $summary = [ordered]@{}
        foreach ($s in [regex]::Matches($m.Groups['summary'].Value, '"(?<k>[^"]*)":\s*"(?<v>[^"]*)"')) {
            $summary[$s.Groups['k'].Value] = $s.Groups['v'].Value
        }
        $specs += [pscustomobject]@{
            Src      = $m.Groups['src'].Value
            OutDir   = $m.Groups['out_dir'].Value
            DocTitle = $m.Groups['doc_title'].Value
            DocId    = $m.Groups['doc_id'].Value
            Version  = $m.Groups['version'].Value
            Purpose  = $m.Groups['purpose'].Value
            Summary  = $summary
        }
    }
    if ($specs.Count -eq 0) {
        throw "未能从 $PyPath 解析出 SOURCES 数据表（格式已变？）"
    }
    return $specs
}

function Get-SlugTable {
    param([string]$PyPath)

    if (-not (Test-Path -LiteralPath $PyPath)) {
        throw "找不到 slug 真源脚本（只读其 SOURCES 数据表）: $PyPath"
    }
    $py = [System.IO.File]::ReadAllText($PyPath)

    $blockPattern = '(?s)"src":\s*"(?<src>[^"]*)",\s*' +
        '"out_dir":\s*"(?<out_dir>[^"]*)",\s*' +
        '"doc_title":\s*"(?<doc_title>[^"]*)",\s*' +
        '"doc_id":\s*"(?<doc_id>[^"]*)",\s*' +
        '"slugs":\s*\{(?<slugs>[^\}]*)\}'

    $table = [ordered]@{}
    foreach ($m in [regex]::Matches($py, $blockPattern)) {
        $slugs = [ordered]@{}
        foreach ($s in [regex]::Matches($m.Groups['slugs'].Value, '"(?<k>[^"]*)":\s*"(?<v>[^"]*)"')) {
            $slugs[$s.Groups['k'].Value] = $s.Groups['v'].Value
        }
        $table[$m.Groups['out_dir'].Value] = $slugs
    }
    if ($table.Count -eq 0) {
        throw "未能从 $PyPath 解析出 SOURCES 数据表（格式已变？）"
    }
    return $table
}

function Get-SectionFileName {
    param([string]$Key, [string]$Slug)

    if ($Key.StartsWith('附录')) {
        $stripped = [regex]::Replace($Slug, '^appendix-[a-z]-', '')
        return "appendix-$($Key.Substring($Key.Length - 1).ToLower())-$stripped.md"
    }
    if ($Key.StartsWith('Part')) {
        $stripped = [regex]::Replace($Slug, '^part-[abc]-', '')
        return "part-$($Key.Substring($Key.Length - 1).ToLower())-$stripped.md"
    }
    if ($Key -eq '自审') {
        return 'zz-self-review.md'
    }
    if ($Key.Contains('.')) {
        return "$Key-$Slug.md"
    }
    $n = 0
    if (-not [int]::TryParse($Key, [ref]$n)) {
        throw "无法解析为整数的 section key: '$Key'"
    }
    return "$($n.ToString('00'))-$Slug.md"
}

function Get-SectionRef {
    param([string]$Key)

    if ($Key.StartsWith('附录')) { return "附录 $($Key.Substring($Key.Length - 1))" }
    if ($Key.StartsWith('Part')) { return "Part $($Key.Substring($Key.Length - 1))" }
    if ($Key -eq '自审') { return '自审' }
    if ($Key.Contains('.')) { return "§$Key" }
    $n = 0
    if ([int]::TryParse($Key, [ref]$n)) { return "§$n" }
    return "§$Key"
}

# ---------------------------------------------------------------------------
# 索引渲染（与 generate_index.py 逐条对应）
# ---------------------------------------------------------------------------

function New-IndexContent {
    param(
        [pscustomobject]$Spec,
        [System.Collections.Specialized.OrderedDictionary]$Slugs,
        [string]$Root
    )

    $outDir = $Spec.OutDir
    $src = $Spec.Src
    $primaryDocName = ($src -split '/')[-1]

    # ---- 回链路径：`../` + 源文件相对「out_dir 父目录」的路径 ----
    $parentRel = ''
    if ($outDir.Contains('/')) {
        $parentRel = $outDir.Substring(0, $outDir.LastIndexOf('/'))
    }
    $baseDir = if ($parentRel) { Join-Path $Root $parentRel } else { $Root }
    $srcLink = ([System.IO.Path]::GetRelativePath($baseDir, (Join-Path $Root $src))).Replace('\', '/')

    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add(('# {0} — 拆分索引' -f $Spec.DocTitle))
    $lines.Add('')
    $lines.Add(('> 📄 **文档 ID**: `{0}` &nbsp;|&nbsp; **版本**: {1}' -f $Spec.DocId, $Spec.Version))
    $lines.Add(('> 📁 **完整原文**: [`docs/{0}`](../{1})（保留，作为单文件总览/PDF 来源）' -f $src, $srcLink))
    $lines.Add(('> 📂 **本目录**: `{0}/` — 按 §N / Part 拆分为独立 md 文件' -f $outDir))
    $lines.Add('')
    $lines.Add(('**文档目的**: {0}' -f $Spec.Purpose))
    $lines.Add('')

    # ---- 自由区保留（2026-12-23 第 31 轮）----
    # 已入库的 README 里存在**手工补记**（例：`06-mock-testing/README.md` 的
    # 「⚠️ 实现状态提示」审计块），它**不在生成模板内** ⇒ 直接重生成会把它抹掉。
    # 规则：保留「**文档目的**」行与**第一个 `## ` 标题**之间的既有内容
    # （空则无内容）；其余部分（补充文档表 / 章节索引 / 使用说明）由模板托管。
    $outPathObj = Join-Path $Root $outDir
    $freeRegion = ''
    $readmePath = Join-Path $outPathObj 'README.md'
    if (Test-Path -LiteralPath $readmePath) {
        $existingText = [System.IO.File]::ReadAllText($readmePath).Replace("`r`n", "`n")
        $m = [regex]::Match($existingText, '(?s)\*\*文档目的\*\*:[^\n]*\n(.*?)\n## ')
        if ($m.Success) {
            $freeRegion = $m.Groups[1].Value.Trim()
        }
    }
    if ($freeRegion) {
        $lines.Add($freeRegion)
        $lines.Add('')
    }

    # ---- 本目录的补充 UAI 文档（除主文档外）----
    $suppDocs = @()
    if (Test-Path -LiteralPath $outPathObj) {
        foreach ($f in (Get-ChildItem -LiteralPath $outPathObj -Filter 'UAI-*.md' -File | Sort-Object Name)) {
            if ($f.Name -ne $primaryDocName) {
                # ⚠️ **大小按 LF 归一后的字节数计**（2026-12-23 第 31 轮）。
                # 原始字节数是**平台相关**的：Windows 工作树（autocrlf=true）里是
                # CRLF、Linux 检出里是 LF ⇒ 同一个文件在两个平台给出两个数
                # ⇒ 索引无法跨平台校验（`generate_index.ps1 -Check` 在 Linux CI
                # 必然报漂移）。归一到 LF 口径后与平台无关。
                $raw = [System.IO.File]::ReadAllBytes($f.FullName)
                $crCount = 0
                foreach ($byte in $raw) { if ($byte -eq 13) { $crCount++ } }
                $lfSize = $raw.Length - $crCount
                $suppDocs += [pscustomobject]@{ Name = $f.Name; SizeKb = [math]::Round($lfSize / 1024, 1) }
            }
        }
    }
    if ($suppDocs.Count -gt 0) {
        $lines.Add('## 本目录的补充 UAI 文档')
        $lines.Add('')
        $lines.Add('| 文档 | 大小 | 说明 |')
        $lines.Add('|---|---|---|')
        foreach ($d in $suppDocs) {
            $lines.Add(('| [`{0}`]({0}) | {1:0.0} KB | 补充文档 |' -f $d.Name, $d.SizeKb))
        }
        $lines.Add('')
    }

    # ---- 章节索引 ----
    $lines.Add('## 章节索引')
    $lines.Add('')
    $lines.Add('| 章节引用 | 文件 | 摘要 |')
    $lines.Add('|---|---|---|')
    foreach ($key in $Slugs.Keys) {
        $slug = $Slugs[$key]
        $fname = Get-SectionFileName -Key $key -Slug $slug
        $ref = Get-SectionRef -Key $key
        $desc = if ($Spec.Summary.Contains($key)) { $Spec.Summary[$key] } else { '—' }
        $lines.Add(('| {0} | [`{1}`]({1}) | {2} |' -f $ref, $fname, $desc))
    }

    $lines.Add('')
    $lines.Add('## 使用说明')
    $lines.Add('')
    $lines.Add('- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。')
    $lines.Add(('- 若需查阅完整上下文，请打开 [`../{0}`](../{0}) 原文。' -f $srcLink))
    $lines.Add('- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。')
    $lines.Add('')

    return ($lines -join "`n")
}

# ---------------------------------------------------------------------------
# 主流程
# ---------------------------------------------------------------------------

$specs = Get-IndexSpecs -PyPath $PyIndexSource
$slugTable = Get-SlugTable -PyPath $PySplitSource

Write-Host "DOCS_ROOT=$DocsRoot"
Write-Host ("数据源: {0}（version/purpose/summary）＋ {1}（slug 真源）" -f (Split-Path -Leaf $PyIndexSource), (Split-Path -Leaf $PySplitSource))
if ($Check) { Write-Host '模式: **Check**（只校验漂移，不落盘）' }
Write-Host ''

$nl = [Environment]::NewLine
$written = @()
foreach ($spec in $specs) {
    if (-not $slugTable.Contains($spec.OutDir)) {
        throw "slug 真源中没有 out_dir = $($spec.OutDir)"
    }
    $content = New-IndexContent -Spec $spec -Slugs $slugTable[$spec.OutDir] -Root $DocsRoot
    $target = Join-Path (Join-Path $DocsRoot $spec.OutDir) 'README.md'
    $bytes = [System.Text.UTF8Encoding]::new($false).GetBytes($content.Replace("`n", $nl))

    $status = 'OK'
    $existing = $null
    if (Test-Path -LiteralPath $target) {
        $existing = [System.IO.File]::ReadAllBytes($target)
    }
    if ($null -eq $existing) {
        $status = 'NEW'
    }
    elseif ($existing.Length -ne $bytes.Length) {
        $status = 'DIFF'
    }
    else {
        $same = $true
        for ($k = 0; $k -lt $bytes.Length; $k++) {
            if ($existing[$k] -ne $bytes[$k]) { $same = $false; break }
        }
        if (-not $same) { $status = 'DIFF' }
    }

    if ($status -eq 'DIFF' -or $status -eq 'NEW') {
        $written += [pscustomobject]@{ Path = $target; Status = $status }
        if (-not $Check) {
            [System.IO.File]::WriteAllBytes($target, $bytes)
        }
    }
    Write-Host ("  {0,-4} {1}/README.md" -f $status, $spec.OutDir)
}

Write-Host ''
if ($written.Count -eq 0) {
    Write-Host '索引与数据表**逐字节一致** —— 无漂移。' -ForegroundColor Green
    exit 0
}

Write-Host "发现 $($written.Count) 个漂移文件：" -ForegroundColor Yellow
foreach ($w in $written) {
    Write-Host ("  [{0}] {1}" -f $w.Status, $w.Path)
}
if ($Check) {
    Write-Host 'Check 模式：存在漂移（exit 1）。可去掉 -Check 重新生成。' -ForegroundColor Red
    exit 1
}
Write-Host '已按数据表重新生成。' -ForegroundColor Yellow
exit 0
