# 生成 MOD-003（Topology Feature Engine）单元测试夹具（**Python-free** 实现）。
#
# 存在理由（2026-12-24 第 32 轮）：
# `scripts/gen_edge_case_fixtures.py` 是仓内的夹具生成器，但**本机无 Python**
# （实测 `python` / `py` / `python3` 均 NOT FOUND）⇒ `tests/fixtures/edge_cases/`
# 下的 8 份 `.obj` 夹具**不可复跑** ⇒ 夹具一旦损坏/丢失，只能靠手工重建。
# 本脚本是 `gen_edge_case_fixtures.py` 的**等价移植**，用 PowerShell 实现
# （`AGENTS.md` §2.4：新写自动化脚本一律用 PowerShell 或 Rust）。
#
# 对应 `docs/07-ut-test-design/UAI-Unit-Test-Design.md` 的 UAI-UT-CASE-021~030
# 「前置条件」点名的 `edge_cases/*.obj`。
#
# 设计约束（与 Python 版逐条一致）：
# - **确定性**：不使用随机数；所有几何由解析式生成，重复运行逐字节相同。
# - **零依赖**：仅 .NET 标准库（`System.Math`）。
# - 三角面（OBJ `f` 行 3 顶点，1-indexed），与 `uai-core/src/mesh.rs` 的
#   `Mesh::parse_obj` 口径一致。
#
# 等价性证据（**逐字节**）：本脚本生成的 8 份 `.obj` 与**已入库版本**（由 Python
# 版生成）的 SHA256 **逐个相同** ⇒ 移植等价。用 `-Check` 可只校验不落盘
# （CI `windows` job 的漂移门禁）。
#
# ⚠️ **跨平台说明**：几何量含 `sin` / `cos` / `sqrt`，Python 的 `math.*` 与 .NET 的
# `System.Math.*` 在**同一平台**上调用同一套 libm ⇒ 结果逐位相同；**不同平台**之间
# 理论上可能存在最后 1 ULP 的差异（本机无 Linux，未能实测 ⇒ 登记为 ⏳）。
# 故本脚本的校验门禁挂在 CI 的 **`windows`** job 上（与夹具的生成平台一致）。
#
# 用法:
#   pwsh -NoProfile -File scripts/gen_edge_case_fixtures.ps1            # 重新生成
#   pwsh -NoProfile -File scripts/gen_edge_case_fixtures.ps1 -Check     # 只校验
#   pwsh -NoProfile -File scripts/gen_edge_case_fixtures.ps1 -OutDir X  # 指定输出目录
#
# 输出编码：UTF-8 **无 BOM**；行尾 = **平台原生**（`[Environment]::NewLine`），
# 与仓内 `core.autocrlf=true` 的工作树约定一致（入库 blob 仍为 LF）。

param(
    # 输出目录（默认取本脚本所在目录的上一级 / tests/fixtures/edge_cases）
    [string]$OutDir = (Join-Path (Split-Path -Parent $PSScriptRoot) 'tests/fixtures/edge_cases'),
    # 只校验不落盘：若有差异则 exit 1 并列出差异文件
    [switch]$Check
)

$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------------------
# 最小 OBJ 写出器（仅 v / f，1-indexed 三角面）——对应 Python 版的 `class Obj`
# ---------------------------------------------------------------------------

function New-Obj {
    param([string[]]$Header)
    return [pscustomobject]@{
        Header = $Header
        Verts  = (New-Object System.Collections.Generic.List[double[]])
        Faces  = (New-Object System.Collections.Generic.List[int[]])
    }
}

function Add-Vertex {
    param($Obj, [double]$X, [double]$Y, [double]$Z)
    $null = $Obj.Verts.Add([double[]]@($X, $Y, $Z))
    return $Obj.Verts.Count   # 1-indexed
}

function Add-Face {
    param($Obj, [int]$A, [int]$B, [int]$C)
    $null = $Obj.Faces.Add([int[]]@($A, $B, $C))
}

function Add-Quad {
    param($Obj, [int]$A, [int]$B, [int]$C, [int]$D)
    Add-Face $Obj $A $B $C
    Add-Face $Obj $A $C $D
}

function Format-Coord {
    param([double]$X)
    # Python 的 f"{x:.6f}"：定点 6 位小数、**round-half-even**、不变文化（点号小数点）。
    # .NET 的 "F6" 在 .NET Core 3.0+ 起对精确值做正确舍入；显式给出不变文化，
    # 避免本机区域设置把小数点写成逗号。
    return [Math]::Round($X, 6, [MidpointRounding]::ToEven).ToString('F6', [System.Globalization.CultureInfo]::InvariantCulture)
}

function Get-ObjText {
    param($Obj)
    $lines = New-Object System.Collections.Generic.List[string]
    foreach ($h in $Obj.Header) { $lines.Add("# $h") }
    $lines.Add("# $($Obj.Verts.Count) vertices, $($Obj.Faces.Count) triangles")
    $lines.Add('')
    foreach ($v in $Obj.Verts) {
        $lines.Add(('v {0} {1} {2}' -f (Format-Coord $v[0]), (Format-Coord $v[1]), (Format-Coord $v[2])))
    }
    $lines.Add('')
    foreach ($f in $Obj.Faces) { $lines.Add(('f {0} {1} {2}' -f $f[0], $f[1], $f[2])) }
    $lines.Add('')
    return ($lines -join "`n")
}

# ---------------------------------------------------------------------------
# 几何辅助（与 Python 版逐条对应）
# ---------------------------------------------------------------------------

# 在 xy 平面（法向 +z）生成一圈顶点，返回 1-indexed 顶点号
function New-Ring {
    param($Obj, [double]$Cx, [double]$Cy, [double]$Cz, [double]$Radius, [int]$Seg = 16)
    $ids = New-Object System.Collections.Generic.List[int]
    for ($i = 0; $i -lt $Seg; $i++) {
        $a = 2.0 * [Math]::PI * $i / $Seg
        $ids.Add((Add-Vertex $Obj ($Cx + [Math]::Cos($a) * $Radius) ($Cy + [Math]::Sin($a) * $Radius) $Cz))
    }
    return ,$ids.ToArray()
}

# 把两圈顶点缝成四边形带
function Invoke-Stitch {
    param($Obj, [int[]]$Lower, [int[]]$Upper)
    $n = $Lower.Count
    for ($i = 0; $i -lt $n; $i++) {
        $j = ($i + 1) % $n
        Add-Quad $Obj $Lower[$i] $Lower[$j] $Upper[$j] $Upper[$i]
    }
}

# 回转体：每个 z 生成一圈，逐圈缝合。返回各圈顶点号
function Invoke-Lathe {
    param($Obj, [double[]]$Zs, [scriptblock]$RadiusOf, [int]$Seg = 16)
    $rings = @()
    foreach ($z in $Zs) {
        $r = & $RadiusOf $z
        $rings += ,(New-Ring $Obj 0.0 0.0 $z $r $Seg)
    }
    for ($i = 0; $i -lt $rings.Count - 1; $i++) {
        Invoke-Stitch $Obj $rings[$i] $rings[$i + 1]
    }
    return ,$rings
}

# 正二十面体（闭合、无边界）
function Add-Icosahedron {
    param($Obj, [double]$Cx, [double]$Cy, [double]$Cz, [double]$Radius)
    $t = (1.0 + [Math]::Sqrt(5.0)) / 2.0
    $raw = @(
        @(-1.0, $t, 0.0), @(1.0, $t, 0.0), @(-1.0, -$t, 0.0), @(1.0, -$t, 0.0),
        @(0.0, -1.0, $t), @(0.0, 1.0, $t), @(0.0, -1.0, -$t), @(0.0, 1.0, -$t),
        @($t, 0.0, -1.0), @($t, 0.0, 1.0), @(-$t, 0.0, -1.0), @(-$t, 0.0, 1.0)
    )
    $norm = [Math]::Sqrt(1 + $t * $t)
    $ids = @()
    foreach ($r in $raw) {
        $ids += (Add-Vertex $Obj ($Cx + $Radius * $r[0] / $norm) ($Cy + $Radius * $r[1] / $norm) ($Cz + $Radius * $r[2] / $norm))
    }
    $faces = @(
        @(0, 11, 5), @(0, 5, 1), @(0, 1, 7), @(0, 7, 10), @(0, 10, 11),
        @(1, 5, 9), @(5, 11, 4), @(11, 10, 2), @(10, 7, 6), @(7, 1, 8),
        @(3, 9, 4), @(3, 4, 2), @(3, 2, 6), @(3, 6, 8), @(3, 8, 9),
        @(4, 9, 5), @(2, 4, 11), @(6, 2, 10), @(8, 6, 7), @(9, 8, 1)
    )
    foreach ($f in $faces) { Add-Face $Obj $ids[$f[0]] $ids[$f[1]] $ids[$f[2]] }
}

# 轴对齐立方体（闭合）
function Add-Box {
    param($Obj, [double]$Cx, [double]$Cy, [double]$Cz, [double]$Half)
    $v = @()
    foreach ($dz in @(-$Half, $Half)) {
        foreach ($dy in @(-$Half, $Half)) {
            foreach ($dx in @(-$Half, $Half)) {
                $v += (Add-Vertex $Obj ($Cx + $dx) ($Cy + $dy) ($Cz + $dz))
            }
        }
    }
    # v index = 4*(dz?1:0) + 2*(dy?1:0) + (dx?1:0)
    $quads = @(
        @(0, 2, 3, 1),   # z-
        @(4, 5, 7, 6),   # z+
        @(0, 1, 5, 4),   # y-
        @(2, 6, 7, 3),   # y+
        @(0, 4, 6, 2),   # x-
        @(1, 3, 7, 5)    # x+
    )
    foreach ($q in $quads) { Add-Quad $Obj $v[$q[0]] $v[$q[1]] $v[$q[2]] $v[$q[3]] }
}

# ---------------------------------------------------------------------------
# 8 份夹具（与 Python 版逐条对应）
# ---------------------------------------------------------------------------

# CASE-021 / FIX-004：哑铃形单一刚体（两球 + 细颈），高 Bottleneck 但非关节
function New-Dumbbell {
    $obj = New-Obj @(
        'edge_cases/dumbbell.obj',
        'FIX-004 哑铃形单一刚体：两端椭球（径向 0.8 / 轴向 1.2）+ 细颈（半径 0.2）',
        '轴向 = +z；颈区 |z| < 1.0；椭球区 1.0 <= |z| <= 3.4',
        '期望：颈 region 的 bottleneck_score 落在 [0.7, 1.0]（高瓶颈证据，但无布尔关节判定）'
    )
    $radius = {
        param([double]$z)
        $az = [Math]::Abs($z)
        if ($az -lt 1.0) { return 0.2 }
        $t = ($az - 2.2) / 1.2
        $inner = 1.0 - $t * $t
        if ($inner -lt 0.0) { $inner = 0.0 }
        $s = [Math]::Sqrt($inner)
        $v = 0.8 * $s
        if ($v -lt 0.2) { return 0.2 }
        return $v
    }
    $zs = @()
    for ($i = 0; $i -lt 69; $i++) { $zs += (-3.4 + 0.1 * $i) }
    $null = Invoke-Lathe $obj $zs $radius
    return $obj
}

# CASE-022：等厚圆柱（无收缩），期望 bottleneck_score < 0.3
function New-Cylinder {
    $obj = New-Obj @(
        'edge_cases/cylinder_unifrom_thickness.obj',
        '等厚圆柱：半径恒 0.5，z ∈ [0, 3]（沿 z 三等分可切成 3 个 region）',
        '期望：任一 region 的 bottleneck_score < 0.3（无瓶颈证据）'
    )
    $zs = @()
    for ($i = 0; $i -lt 13; $i++) { $zs += (0.25 * $i) }
    $null = Invoke-Lathe $obj $zs { param([double]$z) 0.5 }
    return $obj
}

# CASE-024：两个互不连通的组件
function New-TwoComponents {
    $obj = New-Obj @(
        'edge_cases/two_disconnected_components.obj',
        '两个互不连通的立方体：中心 (-2,0,0) 与 (2,0,0)，半边长 0.5',
        '期望：两个 region 落在不同 connectivity_component_id'
    )
    Add-Box $obj -2.0 0.0 0.0 0.5
    Add-Box $obj 2.0 0.0 0.0 0.5
    return $obj
}

# CASE-025：Y 形分叉（主干 + 两条臂，共用分叉环）
function New-YBranch {
    $obj = New-Obj @(
        'edge_cases/y_branch.obj',
        'Y 形分叉：主干 z ∈ [0, 3]（半径 0.3），两条臂自 z=3 的分叉环沿 ±45° 伸出',
        '两条臂与主干**共享分叉环顶点**（同一批 OBJ 顶点索引），保证网格连通',
        '期望：branch_count = 1（主分叉），loop_count = 0'
    )
    $stemZs = @()
    for ($i = 0; $i -lt 13; $i++) { $stemZs += (0.25 * $i) }
    $rings = Invoke-Lathe $obj $stemZs { param([double]$z) 0.3 }
    $junction = $rings[$rings.Count - 1]

    foreach ($sign in @(1.0, -1.0)) {
        $dx = $sign * [Math]::Sin([Math]::PI / 4.0)
        $dz = [Math]::Cos([Math]::PI / 4.0)
        $prev = $junction
        for ($k = 1; $k -le 6; $k++) {
            $step = 0.35 * $k
            $cur = @()
            for ($i = 0; $i -lt $junction.Count; $i++) {
                $base = $obj.Verts[$junction[$i] - 1]
                $cur += (Add-Vertex $obj ($base[0] + $dx * $step) $base[1] ($base[2] + $dz * $step))
            }
            Invoke-Stitch $obj $prev $cur
            $prev = $cur
        }
    }
    return $obj
}

# CASE-026：闭合环（环面），期望 loop_count >= 1
function New-ClosedLoop {
    $obj = New-Obj @(
        'edge_cases/closed_loop.obj',
        '环面（闭合环）：主半径 1.0、管半径 0.3，位于 xy 平面（轴向 +z）',
        '期望：loop_count >= 1'
    )
    $major = 24; $minor = 12
    $bigR = 1.0; $smallR = 0.3
    $grid = @()
    for ($i = 0; $i -lt $major; $i++) {
        $u = 2.0 * [Math]::PI * $i / $major
        $row = @()
        for ($j = 0; $j -lt $minor; $j++) {
            $v = 2.0 * [Math]::PI * $j / $minor
            $x = ($bigR + $smallR * [Math]::Cos($v)) * [Math]::Cos($u)
            $y = ($bigR + $smallR * [Math]::Cos($v)) * [Math]::Sin($u)
            $z = $smallR * [Math]::Sin($v)
            $row += (Add-Vertex $obj $x $y $z)
        }
        $grid += ,$row
    }
    for ($i = 0; $i -lt $major; $i++) {
        $i2 = ($i + 1) % $major
        for ($j = 0; $j -lt $minor; $j++) {
            $j2 = ($j + 1) % $minor
            Add-Quad $obj $grid[$i][$j] $grid[$i2][$j] $grid[$i2][$j2] $grid[$i][$j2]
        }
    }
    return $obj
}

# CASE-028：有边界的开放网格（xy 平面 4x4 栅格）
function New-OpenMesh {
    $obj = New-Obj @(
        'edge_cases/open_mesh.obj',
        '开放栅格：xy 平面 z=0，[-1,1]^2，4x4 四边形（8x8=64 三角形）',
        '期望：boundary_flag = true（外周存在仅 1 面邻接的边界边）'
    )
    $n = 4
    $grid = @()
    for ($iy = 0; $iy -le $n; $iy++) {
        $row = @()
        for ($ix = 0; $ix -le $n; $ix++) {
            $row += (Add-Vertex $obj (-1.0 + 2.0 * $ix / $n) (-1.0 + 2.0 * $iy / $n) 0.0)
        }
        $grid += ,$row
    }
    for ($iy = 0; $iy -lt $n; $iy++) {
        for ($ix = 0; $ix -lt $n; $ix++) {
            Add-Quad $obj $grid[$iy][$ix] $grid[$iy][$ix + 1] $grid[$iy + 1][$ix + 1] $grid[$iy + 1][$ix]
        }
    }
    return $obj
}

# CASE-029：闭合球体（正二十面体），期望所有 region boundary_flag = false
function New-ClosedSphere {
    $obj = New-Obj @(
        'edge_cases/closed_sphere.obj',
        '闭合球体：正二十面体（12 顶点 / 20 面），半径 1.0',
        '期望：boundary_flag = false（无边界边）'
    )
    Add-Icosahedron $obj 0.0 0.0 0.0 1.0
    return $obj
}

# CASE-030：异常拓扑 —— 闭合球体 + 一个**不被任何面引用**的孤立顶点
function New-BranchDetectionFail {
    $obj = New-Obj @(
        'edge_cases/branch_detection_fail.obj',
        '异常拓扑：正二十面体（半径 1.0）+ 孤立顶点 (5, 5, 5)，该顶点**不被任何面引用**',
        '期望：以孤立顶点构成的 region 无三角形 ⇒ 分支/环路检测失败 ⇒ evidence_incomplete = true；',
        '      其余 region 与邻接图正常'
    )
    Add-Icosahedron $obj 0.0 0.0 0.0 1.0
    $null = Add-Vertex $obj 5.0 5.0 5.0   # 孤立顶点（无面引用）
    return $obj
}

# ---------------------------------------------------------------------------
# 主流程
# ---------------------------------------------------------------------------

$fixtures = [ordered]@{
    'branch_detection_fail.obj'        = { New-BranchDetectionFail }
    'closed_loop.obj'                  = { New-ClosedLoop }
    'closed_sphere.obj'                = { New-ClosedSphere }
    'cylinder_unifrom_thickness.obj'   = { New-Cylinder }
    'dumbbell.obj'                     = { New-Dumbbell }
    'open_mesh.obj'                    = { New-OpenMesh }
    'two_disconnected_components.obj'  = { New-TwoComponents }
    'y_branch.obj'                     = { New-YBranch }
}

Write-Host "OUT_DIR=$OutDir"
if ($Check) { Write-Host '模式: **Check**（只校验漂移，不落盘）' }
Write-Host ''

if (-not (Test-Path -LiteralPath $OutDir)) {
    if ($Check) {
        throw "输出目录不存在: $OutDir"
    }
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
}

$nl = [Environment]::NewLine
$drift = @()
foreach ($name in $fixtures.Keys) {
    $obj = & $fixtures[$name]
    $text = Get-ObjText $obj
    $bytes = [System.Text.UTF8Encoding]::new($false).GetBytes($text.Replace("`n", $nl))
    $target = Join-Path $OutDir $name

    $status = 'OK'
    $existing = $null
    if (Test-Path -LiteralPath $target) {
        $existing = [System.IO.File]::ReadAllBytes($target)
    }
    if ($null -eq $existing) {
        $status = 'NEW'
    }
    else {
        # 工作树可能是 CRLF（autocrlf=true 的检出转换），入库 blob 是 LF
        # ⇒ 比较前把既有内容归一到 LF 口径（与生成端一致）。
        $existingText = [System.Text.Encoding]::UTF8.GetString($existing).Replace("`r`n", "`n")
        $expected = $text.Replace("`r`n", "`n")
        if ($existingText -ne $expected) { $status = 'DIFF' }
    }

    if ($status -ne 'OK') {
        $drift += [pscustomobject]@{ Name = $name; Status = $status }
        if (-not $Check) {
            [System.IO.File]::WriteAllBytes($target, $bytes)
        }
    }
    Write-Host ("  {0,-4} {1,-34} {2} vertices, {3} triangles" -f $status, $name, $obj.Verts.Count, $obj.Faces.Count)
}

Write-Host ''
if ($drift.Count -eq 0) {
    Write-Host '夹具与生成器**逐字节一致** —— 无漂移。' -ForegroundColor Green
    exit 0
}

Write-Host "发现 $($drift.Count) 个漂移文件：" -ForegroundColor Yellow
foreach ($d in $drift) { Write-Host ("  [{0}] {1}" -f $d.Status, $d.Name) }
if ($Check) {
    Write-Host 'Check 模式：存在漂移（exit 1）。可去掉 -Check 重新生成。' -ForegroundColor Red
    exit 1
}
Write-Host '已按生成器重新生成。' -ForegroundColor Yellow
exit 0
