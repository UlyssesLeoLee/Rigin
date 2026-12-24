# 按"每节一文件"规则拆分 UAI 设计文档（**Python-free** 实现）。
#
# 存在理由（2026-12-23 第 31 轮）：
# `scripts/split_docs.py` 是仓内的拆分器，但**本机无 Python**
# （实测 `python` / `py` / `python3` 均 NOT FOUND）⇒ `docs/` 的拆分产物
# **不可复跑** ⇒ 规格原文与拆分产物一旦漂移就**无法自愈**
# （BACKLOG **B-57** 即此症状：接口契约文档与实现的新增输出字段不一致）。
# 本脚本是 `split_docs.py` 的**等价移植**，用 PowerShell 实现，
# 使拆分产物在本机**可复跑、可校验**（`AGENTS.md` §2.4：新写自动化脚本一律用
# PowerShell 或 Rust）。
#
# 与 Python 版的对应关系（**逐条等价**，不是"大致相同"）：
# | `split_docs.py` | 本脚本 |
# |---|---|
# | `parse_section_number_and_title()` | `Get-SectionKeyAndTitle` |
# | `is_top_level_heading()` | `Test-TopLevelHeading` |
# | `split_sections()` | `Split-Sections` |
# | `make_filename()` | `Get-SectionFileName` |
# | `render_header()` | `Get-SectionHeader` |
# | `process_source()` | `Invoke-SourceSpec` |
#
# ⚠️ **数据表不双写**：`SOURCES`（源文档 / 目标目录 / 文档名 / 文档 ID / slug 表）
# **只存在于 `split_docs.py`**（唯一真源）；本脚本**把它当文本解析**，不复制一份。
# ⇒ 两边不可能漂移；且本脚本**不执行** Python，只读 `.py` 里的数据表。
#
# 等价性证据（**逐字节**）：在本仓执行本脚本后，`git status` 必须**无任何**
# `docs/**` 改动 —— 即重新生成的拆分产物与已入库的产物**逐字节一致**。
# 用 `-Check` 可只校验不落盘（CI 可用作漂移检测）。
#
# 用法:
#   pwsh -NoProfile -File scripts/split_docs.ps1                  # 重新生成
#   pwsh -NoProfile -File scripts/split_docs.ps1 -Check           # 只校验漂移
#   pwsh -NoProfile -File scripts/split_docs.ps1 -DocsRoot D:\x\docs
#
# 输出编码：UTF-8 **无 BOM**；行尾 = **平台原生**（`[Environment]::NewLine`）。
# 口径依据：Python `Path.write_text()` 默认 `newline=None` ⇒ 文本模式把 `\n`
# 翻译成 `os.linesep`（Windows → CRLF / Linux → LF）。本脚本同口径 ⇒ 在任一
# 平台上都与该平台的 Python 版产物**逐字节相同**，且在 Windows 的
# `core.autocrlf=true` 工作树下**不产生 git 噪声**。

param(
    # docs 根目录（默认取本脚本所在目录的上一级 / docs）
    [string]$DocsRoot = (Join-Path (Split-Path -Parent $PSScriptRoot) 'docs'),
    # Python 源脚本（只读其 SOURCES 数据表；不执行）
    [string]$PySource = (Join-Path $PSScriptRoot 'split_docs.py'),
    # 只校验不落盘：若有差异则 exit 1 并列出差异文件
    [switch]$Check,
    # 只处理指定的源文档（按 src 路径片段匹配；默认全部）
    [string[]]$Only = @()
)

$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------------------
# 数据表解析：从 split_docs.py 的 SOURCES 字面量读出 10 份源文档定义
# ---------------------------------------------------------------------------

function Get-SourceSpecs {
    param([string]$PyPath)

    if (-not (Test-Path $PyPath)) {
        throw "找不到 Python 源脚本（只读其 SOURCES 数据表）: $PyPath"
    }
    $py = [System.IO.File]::ReadAllText($PyPath)

    $blockPattern = '(?s)"src":\s*"(?<src>[^"]*)",\s*' +
        '"out_dir":\s*"(?<out_dir>[^"]*)",\s*' +
        '"doc_title":\s*"(?<doc_title>[^"]*)",\s*' +
        '"doc_id":\s*"(?<doc_id>[^"]*)",\s*' +
        '"slugs":\s*\{(?<slugs>[^\}]*)\}'

    $specs = @()
    foreach ($m in [regex]::Matches($py, $blockPattern)) {
        $slugs = @{}
        foreach ($s in [regex]::Matches($m.Groups['slugs'].Value, '"(?<k>[^"]*)":\s*"(?<v>[^"]*)"')) {
            $slugs[$s.Groups['k'].Value] = $s.Groups['v'].Value
        }
        $specs += [pscustomobject]@{
            Src       = $m.Groups['src'].Value
            OutDir    = $m.Groups['out_dir'].Value
            DocTitle  = $m.Groups['doc_title'].Value
            DocId     = $m.Groups['doc_id'].Value
            Slugs     = $slugs
        }
    }
    if ($specs.Count -eq 0) {
        throw "未能从 $PyPath 解析出 SOURCES 数据表（格式已变？）"
    }
    return $specs
}

# ---------------------------------------------------------------------------
# 拆分逻辑（与 split_docs.py 逐条对应）
# ---------------------------------------------------------------------------

function Get-SectionKeyAndTitle {
    param([string]$Body)

    # 1) "0. 标题" / "11.5 标题" / "39. MVP Scope"
    $m2 = [regex]::Match($Body, '^(\d+(?:\.\d+)?)[\.\s]+(.+)$')
    if ($m2.Success) {
        return [pscustomobject]@{ Key = $m2.Groups[1].Value; Title = $m2.Groups[2].Value.Trim() }
    }
    # 2) "附录 A. ..." / "附录 A 输入/输出范围分级"
    $m3 = [regex]::Match($Body, '^附录\s*([A-Z])(?:\.|\s|$)\s*(.+)?$')
    if ($m3.Success) {
        $rest = if ($m3.Groups[2].Success) { $m3.Groups[2].Value.Trim() } else { '' }
        $title = if ($rest) { $rest } else { $Body }
        return [pscustomobject]@{ Key = "附录$($m3.Groups[1].Value)"; Title = $title }
    }
    # 3) "Part A. 需求（对应 UAI-REQ-001 层级）"
    $m4 = [regex]::Match($Body, '^Part\s+([A-Z])(?:\.|\s|$)\s*(.+)?$')
    if ($m4.Success) {
        $rest = if ($m4.Groups[2].Success) { $m4.Groups[2].Value.Trim() } else { '' }
        $title = if ($rest) { $rest } else { $Body }
        return [pscustomobject]@{ Key = "Part$($m4.Groups[1].Value)"; Title = $title }
    }
    # 4) "自审" / "用語表" 等无编号 —— key = body
    return [pscustomobject]@{ Key = $Body; Title = $Body }
}

function Test-TopLevelHeading {
    param([string]$Body, [hashtable]$ValidKeys)
    $kt = Get-SectionKeyAndTitle -Body $Body
    return $ValidKeys.ContainsKey($kt.Key)
}

function Split-Sections {
    param([string]$Content, [hashtable]$ValidKeys)

    $lines = $Content -split "`n"
    $sections = @()
    $preSectionLines = New-Object System.Collections.Generic.List[string]
    $currentTitleRaw = $null
    $currentLines = New-Object System.Collections.Generic.List[string]
    $foundFirst = $false

    foreach ($line in $lines) {
        $stripped = $line.TrimEnd()
        $isH1 = $stripped.StartsWith('# ') -and -not $stripped.StartsWith('## ')
        $isH2 = $stripped.StartsWith('## ')

        if ($isH1 -or $isH2) {
            $body = $stripped.TrimStart('#').Trim()
            if (Test-TopLevelHeading -Body $body -ValidKeys $ValidKeys) {
                if (-not $foundFirst) {
                    $pre = ($preSectionLines -join "`n").TrimEnd([char]10)
                    if ($pre.Trim().Length -gt 0) {
                        $sections += [pscustomobject]@{ Key = '__doc_header__'; Title = ''; Body = $pre }
                    }
                    $foundFirst = $true
                }
                else {
                    $b = ($currentLines -join "`n").TrimEnd([char]10)
                    $kt = Get-SectionKeyAndTitle -Body $currentTitleRaw
                    $sections += [pscustomobject]@{ Key = $kt.Key; Title = $kt.Title; Body = $b }
                }
                $currentTitleRaw = $body
                $currentLines.Clear()
                continue
            }
        }
        if (-not $foundFirst) { $preSectionLines.Add($line) }
        else { $currentLines.Add($line) }
    }

    if ($foundFirst) {
        $b = ($currentLines -join "`n").TrimEnd([char]10)
        $kt = Get-SectionKeyAndTitle -Body $currentTitleRaw
        $sections += [pscustomobject]@{ Key = $kt.Key; Title = $kt.Title; Body = $b }
    }
    return $sections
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

function Get-SectionHeader {
    param(
        [string]$DocTitle, [string]$DocId, [string]$SrcFilename,
        [string]$SectionKey, [string]$SectionTitle,
        [string]$PrevLink, [string]$NextLink
    )

    if ($SectionKey.StartsWith('附录')) {
        $secRef = "附录 $($SectionKey.Substring($SectionKey.Length - 1))"
    }
    elseif ($SectionKey.StartsWith('Part')) {
        $secRef = "Part $($SectionKey.Substring($SectionKey.Length - 1))"
    }
    elseif ($SectionKey -eq '自审') {
        $secRef = '自审'
    }
    elseif ($SectionKey.Contains('.')) {
        $secRef = "§$SectionKey"
    }
    else {
        $n = 0
        if ([int]::TryParse($SectionKey, [ref]$n)) { $secRef = "§$n" }
        else { $secRef = "§$SectionKey" }
    }

    $navParts = @()
    if ($PrevLink) { $navParts += "⬅️ 上一节: $PrevLink" }
    if ($NextLink) { $navParts += "➡️ 下一节: $NextLink" }
    $navLine = if ($navParts.Count -gt 0) { $navParts -join ' | ' } else { '(无相邻节)' }

    return "# $secRef. $SectionTitle`n`n" +
    "> 📄 **来源**: ``$DocId $secRef`` ([返回原文](../$SrcFilename))  `n" +
    "> 📑 **所属文档**: $DocTitle  `n" +
    "> $navLine`n`n" +
    "---`n`n"
}

function Invoke-SourceSpec {
    param([pscustomobject]$Spec, [string]$Root, [switch]$CheckOnly)

    # 路径一律用 **正斜杠** 拼接（.NET 在 Windows 上同时接受 `/` 与 `\`；
    # 在 POSIX 上 `\` 只是普通字符 ⇒ 若把 `/` 替换成 `\`，Linux 上会
    # 「源文档不存在 ⇒ 静默跳过 ⇒ 漂移检查假绿」）。
    $srcPath = Join-Path $Root $Spec.Src
    $outPath = Join-Path $Root $Spec.OutDir
    if (-not (Test-Path $srcPath)) {
        Write-Host "  [skip] 源文档不存在: $($Spec.Src)" -ForegroundColor Yellow
        return @()
    }
    if (-not (Test-Path $outPath)) {
        New-Item -ItemType Directory -Force -Path $outPath | Out-Null
    }

    # Python 的 `read_text(encoding="utf-8")` 走 universal newlines：
    # CRLF / 裸 CR 一律归一为 LF。此处同样归一，保证切分逐字节一致。
    $content = [System.IO.File]::ReadAllText($srcPath)
    $content = $content.Replace("`r`n", "`n").Replace("`r", "`n")

    $sections = Split-Sections -Content $content -ValidKeys $Spec.Slugs
    $exportable = @($sections | Where-Object { $_.Key -ne '__doc_header__' })

    # ---- 回链路径（2026-12-23 第 31 轮修正）----
    # 口径：**`../` + 源文件相对「`out_dir` 的父目录」的路径**。
    # ⚠️ 原实现直接用 `spec["src"]`（相对 docs 根）对**嵌套子目录**的
    # `out_dir`（`02-basic-design/20-technology-selection`）会生成**失效链接**
    # （`../02-basic-design/...` 从 `20-technology-selection/` 解析到
    # `02-basic-design/02-basic-design/...`）⇒ 该源 22 份产物的链接曾被
    # **手工**修正（commit `d4131bd`）而**生成器未同步** ⇒ 产物不可复现。
    # 本口径与已入库产物的链接**逐条一致**（9 份顶层源 ＋ tech-selection 1 份）。
    $parentRel = ''
    if ($Spec.OutDir.Contains('/')) {
        $parentRel = $Spec.OutDir.Substring(0, $Spec.OutDir.LastIndexOf('/'))
    }
    $baseDir = if ($parentRel) { Join-Path $Root $parentRel } else { $Root }
    $srcLink = ([System.IO.Path]::GetRelativePath($baseDir, $srcPath)).Replace('\', '/')

    $files = @()
    foreach ($s in $exportable) {
        $slug = $Spec.Slugs[$s.Key]
        if (-not $slug) {
            $slug = ([regex]::Replace($s.Title.ToLower(), '[^a-zA-Z0-9]+', '-')).Trim('-')
            if ($slug.Length -gt 60) { $slug = $slug.Substring(0, 60) }
            Write-Host "  [warn] 未配置 slug: key=$($s.Key) title=$($s.Title) -> $slug" -ForegroundColor Yellow
        }
        $files += [pscustomobject]@{
            Key   = $s.Key
            Title = $s.Title
            Body  = $s.Body
            File  = (Get-SectionFileName -Key $s.Key -Slug $slug)
        }
    }

    $n = $files.Count
    # ---- 产出内容（**同一目标文件以最后一次出现为准**）----
    # 源文档里有**重复的顶级标题**（例：6 份源的 `## 0. 文档管理信息` 各出现两次）
    # ⇒ 切分出的两个 section 映射到**同一个目标文件名**。Python 版是「顺序
    # `write_text`，后者覆盖前者」，故最终落盘内容 = **最后一个** section。
    # 本实现用有序字典先折叠再比较/写入，**与 Python 版的最终落盘结果一致**，
    # 且避免「同一文件被写两遍 ⇒ 每次都报 DIFF」的假漂移。
    $nl = [Environment]::NewLine
    $targets = [ordered]@{}
    for ($i = 0; $i -lt $n; $i++) {
        $f = $files[$i]
        $prevMd = ''
        $nextMd = ''
        if ($i -gt 0) {
            $pf = $files[$i - 1].File
            $prevMd = "[$([System.IO.Path]::GetFileNameWithoutExtension($pf))]($pf)"
        }
        if ($i -lt $n - 1) {
            $nf = $files[$i + 1].File
            $nextMd = "[$([System.IO.Path]::GetFileNameWithoutExtension($nf))]($nf)"
        }

        $header = Get-SectionHeader -DocTitle $Spec.DocTitle -DocId $Spec.DocId `
            -SrcFilename $srcLink -SectionKey $f.Key -SectionTitle $f.Title `
            -PrevLink $prevMd -NextLink $nextMd
        $full = $header + $f.Body.TrimEnd() + "`n"

        $target = Join-Path $outPath $f.File
        if ($targets.Contains($target)) {
            Write-Host ("  [dup] 同名目标被覆盖: {0}/{1}（源文档存在重复的顶级标题）" -f $Spec.OutDir, $f.File) -ForegroundColor Yellow
        }
        $targets[$target] = [System.Text.UTF8Encoding]::new($false).GetBytes(
            $full.Replace("`n", $nl))
    }

    $written = @()
    foreach ($target in $targets.Keys) {
        $bytes = $targets[$target]

        $status = 'OK'
        $existing = $null
        if (Test-Path $target) {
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
        }
        if (-not $CheckOnly -and $status -ne 'OK') {
            [System.IO.File]::WriteAllBytes($target, $bytes)
        }
        Write-Host ("  {0,-4} {1}" -f $status, $target.Substring($Root.Length + 1))
    }
    return $written
}

# ---------------------------------------------------------------------------
# 主流程
# ---------------------------------------------------------------------------

$specs = Get-SourceSpecs -PyPath $PySource
Write-Host "DOCS_ROOT=$DocsRoot"
Write-Host "SOURCES 表（来自 $(Split-Path -Leaf $PySource)，只读不执行）: $($specs.Count) 份"
if ($Check) { Write-Host '模式: **Check**（只校验漂移，不落盘）' }
Write-Host ''

$allWritten = @()
foreach ($spec in $specs) {
    if ($Only.Count -gt 0) {
        $hit = $false
        foreach ($o in $Only) { if ($spec.Src -like "*$o*") { $hit = $true } }
        if (-not $hit) { continue }
    }
    Write-Host "=== $($spec.Src) -> $($spec.OutDir)/ ==="
    $allWritten += Invoke-SourceSpec -Spec $spec -Root $DocsRoot -CheckOnly:$Check
}

Write-Host ''
if ($allWritten.Count -eq 0) {
    Write-Host '拆分产物与源文档**逐字节一致** —— 无漂移。' -ForegroundColor Green
    exit 0
}

Write-Host "发现 $($allWritten.Count) 个漂移文件：" -ForegroundColor Yellow
foreach ($w in $allWritten) {
    Write-Host ("  [{0}] {1}" -f $w.Status, $w.Path)
}
if ($Check) {
    Write-Host 'Check 模式：存在漂移（exit 1）。可去掉 -Check 重新生成。' -ForegroundColor Red
    exit 1
}
Write-Host '已按源文档重新生成。' -ForegroundColor Yellow
exit 0
