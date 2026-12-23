#!/usr/bin/env pwsh
<#
生成「反例资产（Bottleneck≠Joint）」夹具 —— `docs/07-ut-test-design/09-data.md` §9：

| 类别 | 存储 |
|---|---|
| 反例资产 (Bottleneck≠Joint) | `tests/fixtures/counterexamples/` |

FIX-005：铰接双段结构（**真实关节对照组**，`UAI-MOCK-001` Part B.4）。

对照资产 FIX-004（哑铃形单一刚体，高 Bottleneck 但物理不可动）已存在
`tests/fixtures/edge_cases/dumbbell.obj`（CASE-021 夹具，二者共用同一文件：
哑铃既是边界用例资产，也是本反例对的反例侧）。

## FIX-005 的几何（90° 弯头 / 斜接）

```
        主干段（沿 +z）              活动段（沿 +x）
              │                            ┌──────────►
              │                       ╭────┘
         ╭────┴────╮                ╭────╯
        ╱          ╲   接合环 J     ╱   接合环 K（yz 平面）
       │   主干     ╲ ───────────►  │
        ╲           ╱              ╱
         ╰─────────╯             ╱
```

- **主干段**：沿 +z 的等径管（半径 0.25），z ∈ [-1.50, 0.00]；
- **接合环 J**：xy 平面（z = 0）的圆，与主干末环**同一批顶点**；
- **接合环 K**：yz 平面（x = 0）的圆（半径 0.15）—— 与 J **同索引同向**对应（θ → θ），
  两环之间由一圈**斜接带**连接 ⇒ 该处形成真实的 90° 折角；
- **活动段**：沿 +x 的销轴（半径 0.15），x ∈ [0.30, 1.20]。

**为什么环的角要错半格（θ_i = 2π(i+0.5)/SEG）**：斜接带把 xy 平面的圆
翻转到 yz 平面的圆，若两环的对应点恰好落在翻转轴上（θ = 90° / 270°），
那两点的带面会退化成零面积三角形。错开半格后没有任何顶点落在轴上，
所有面都保持正面积。

设计约束：
- **确定性**：不使用随机数；所有几何由解析式生成，重复运行逐字节相同。
- **零依赖**：仅 PowerShell 内建。
- **绕序一致**：各段的面绕序都使外法向朝外 —— 绕序不一致会把
  平滑处读成 180° 折角（`GraphNode::crease_angle` 的已知局限）。
- 三角面（OBJ `f` 行 3 顶点，1-indexed），与 `uai-core/src/mesh.rs` 的
  `Mesh::parse_obj` 口径一致。

用法：
    pwsh -NoProfile -File scripts/gen_counterexample_fixtures.ps1
#>

$ErrorActionPreference = 'Stop'

$Seg = 16          # 周向分段
$Radius = 0.25     # 主干段管半径
$PinRadius = 0.15  # 销轴半径（**比主干细** ⇒ 接合处是真正的"铰"而不是等径折管）
$TrunkZ = @(-1.50, -1.20, -0.90, -0.60, -0.30, 0.00)   # 主干环的 z（含接合环 J）
$MoveX = @(0.30, 0.60, 0.90, 1.20)                    # 活动段环的 x（K = x 0 处的接合环）

$script:Verts = [System.Collections.Generic.List[object]]::new()
$script:Faces = [System.Collections.Generic.List[object]]::new()

function Add-Vert {
    param([double]$X, [double]$Y, [double]$Z)
    $script:Verts.Add(@($X, $Y, $Z))
    return $script:Verts.Count
}

function Add-Face {
    param([int]$A, [int]$B, [int]$C)
    $script:Faces.Add(@($A, $B, $C))
}

function Add-Quad {
    param([int]$A, [int]$B, [int]$C, [int]$D)
    Add-Face $A $B $C
    Add-Face $A $C $D
}

function Format-Number {
    param([double]$Value)
    return $Value.ToString('F6', [System.Globalization.CultureInfo]::InvariantCulture)
}

function Build-HingedTwoSegment {
    # 环上第 i 个顶点的角度：**错开半格**，避免顶点落在斜接翻转轴上
    $angles = 0..($Seg - 1) | ForEach-Object { 2.0 * [Math]::PI * ($_ + 0.5) / $Seg }

    # ---- 主干段：沿 +z 的等径管，接合环 J 在 z = 0 ----
    $trunkRings = [System.Collections.Generic.List[object]]::new()
    foreach ($z in $TrunkZ) {
        $ring = [System.Collections.Generic.List[int]]::new()
        foreach ($a in $angles) {
            $ring.Add((Add-Vert ($Radius * [Math]::Cos($a)) ($Radius * [Math]::Sin($a)) $z))
        }
        $trunkRings.Add($ring)
    }
    for ($k = 0; $k -lt $trunkRings.Count - 1; $k++) {
        $lower = $trunkRings[$k]
        $upper = $trunkRings[$k + 1]
        for ($i = 0; $i -lt $Seg; $i++) {
            $j = ($i + 1) % $Seg
            Add-Quad $lower[$i] $lower[$j] $upper[$j] $upper[$i]
        }
    }

    # ---- 接合环 J（xy 平面，z = 0）与销轴环 K（yz 平面，x = 0）----
    # 两环的对应关系：**同索引同向**（θ → θ）。
    # 若改成"最近点"对应（θ → π/2 − θ），索引方向会翻转，斜接带与
    # 主干段 / 活动段的绕序就无法同时自洽 —— 结果是相邻两面法向相反，
    # 折角被读成 180°（`GraphNode::crease_angle` 的已知局限：绕序不一致
    # 会被误读为折角）。同向对应保证三个段落的绕序**全部自洽**。
    #
    # 销轴半径 < 主干半径 ⇒ 翻转轴附近两环不塌缩（等径时 θ=90° 处重合，
    # 斜接带会退化成零面积薄片）。
    $junction = $trunkRings[$trunkRings.Count - 1]
    $pin = [System.Collections.Generic.List[int]]::new()
    foreach ($a in $angles) {
        $pin.Add((Add-Vert 0.0 ($PinRadius * [Math]::Cos($a)) ($PinRadius * [Math]::Sin($a))))
    }

    # 斜接带绕序 (J_i, J_{i+1}, K_{i+1}, K_i)：
    # - 在 J 侧与主干段共享边的走向相反（J_{i+1} → J_i vs J_i → J_{i+1}）；
    # - 在 K 侧与活动段共享边的走向相反（K_{i+1} → K_i vs K_i → K_{i+1}）；
    # ⇒ 三个段落的外法向一致朝外。
    for ($i = 0; $i -lt $Seg; $i++) {
        $j = ($i + 1) % $Seg
        Add-Quad $junction[$i] $junction[$j] $pin[$j] $pin[$i]
    }

    # ---- 活动段：沿 +x 的等径管（销轴半径），起点即销轴环 K ----
    # 销轴环沿 +x 看是**逆时针**绕行 ⇒ 绕序 (A_i, A_{i+1}, B_{i+1}, B_i) 时外法向朝外
    $prev = $pin
    foreach ($x in $MoveX) {
        $cur = [System.Collections.Generic.List[int]]::new()
        foreach ($a in $angles) {
            $cur.Add((Add-Vert $x ($PinRadius * [Math]::Cos($a)) ($PinRadius * [Math]::Sin($a))))
        }
        for ($i = 0; $i -lt $Seg; $i++) {
            $j = ($i + 1) % $Seg
            Add-Quad $prev[$i] $prev[$j] $cur[$j] $cur[$i]
        }
        $prev = $cur
    }
}

Build-HingedTwoSegment

$header = @(
    'counterexamples/FIX-005_hinged_two_segment.obj',
    'FIX-005 铰接双段结构（真实关节对照组）：主干段沿 +z（半径 0.25，z ∈ [-1.50, 0.00]）',
    '活动段沿 +x（销轴半径 0.15，x ∈ [0.30, 1.20]），与主干段成 90° 夹角',
    '两段由接合环 J（xy 平面 z=0，半径 0.25）与销轴环 K（yz 平面 x=0，半径 0.15）之间的斜接带连接',
    '⇒ 接合处存在真实 90° 折角，且销轴比主干细 ⇒ 接合处同时是"窄颈"（高瓶颈证据）',
    '期望：接合环节点的最大二面角（折角）显著高于 60° 门槛 ⇒ 关节性证据非零；',
    '      与 FIX-004（哑铃形单一刚体，实测最大折角 49.6° < 60°）构成 UAI-POC-EXIT-002 对照对'
)

$lines = [System.Collections.Generic.List[string]]::new()
foreach ($h in $header) { $lines.Add("# $h") }
$lines.Add("# $($script:Verts.Count) vertices, $($script:Faces.Count) triangles")
$lines.Add('')
foreach ($v in $script:Verts) {
    $lines.Add("v $(Format-Number $v[0]) $(Format-Number $v[1]) $(Format-Number $v[2])")
}
$lines.Add('')
foreach ($f in $script:Faces) {
    $lines.Add("f $($f[0]) $($f[1]) $($f[2])")
}
$lines.Add('')

$root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $root 'tests/fixtures/counterexamples'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$outPath = Join-Path $outDir 'FIX-005_hinged_two_segment.obj'
[System.IO.File]::WriteAllText($outPath, ($lines -join "`r`n"), [System.Text.UTF8Encoding]::new($false))
Write-Output "$outPath : $($script:Verts.Count) vertices, $($script:Faces.Count) triangles"
