#!/usr/bin/env python3
"""生成 MOD-003（Topology Feature Engine）单元测试夹具。

对应 `docs/07-ut-test-design/UAI-Unit-Test-Design.md` 的 UAI-UT-CASE-021~030
「前置条件」点名的 `edge_cases/*.obj`。

设计约束：
- **确定性**：不使用随机数；所有几何由解析式生成，重复运行逐字节相同。
- **零依赖**：仅标准库。
- 三角面（OBJ `f` 行 3 顶点，1-indexed），与 `uai-core/src/mesh.rs` 的
  `Mesh::parse_obj` 口径一致。

用法：
    python scripts/gen_edge_case_fixtures.py [--out tests/fixtures/edge_cases]

> 夹具名 `cylinder_unifrom_thickness.obj` 沿用规格原文拼写（`unifrom` 为规格笔误），
> 以保持「前置条件」字面可核对。
"""

from __future__ import annotations

import argparse
import math
from pathlib import Path

SEG = 16  # 回转体周向分段


class Obj:
    """最小 OBJ 写出器（仅 v / f，1-indexed 三角面）。"""

    def __init__(self, header: list[str]) -> None:
        self.header = header
        self.verts: list[tuple[float, float, float]] = []
        self.faces: list[tuple[int, int, int]] = []

    def add_vertex(self, x: float, y: float, z: float) -> int:
        self.verts.append((x, y, z))
        return len(self.verts)  # 1-indexed

    def add_face(self, a: int, b: int, c: int) -> None:
        self.faces.append((a, b, c))

    def add_quad(self, a: int, b: int, c: int, d: int) -> None:
        """四边形 a-b-c-d（逆时针）拆成两个三角形。"""
        self.add_face(a, b, c)
        self.add_face(a, c, d)

    def render(self) -> str:
        lines = [f"# {h}" for h in self.header]
        lines.append(f"# {len(self.verts)} vertices, {len(self.faces)} triangles")
        lines.append("")
        for x, y, z in self.verts:
            lines.append(f"v {x:.6f} {y:.6f} {z:.6f}")
        lines.append("")
        for a, b, c in self.faces:
            lines.append(f"f {a} {b} {c}")
        lines.append("")
        return "\n".join(lines)


def ring(obj: Obj, center: tuple[float, float, float], radius: float, seg: int = SEG) -> list[int]:
    """在 xy 平面（法向 +z）生成一圈顶点，返回 1-indexed 顶点号。"""
    cx, cy, cz = center
    ids = []
    for i in range(seg):
        a = math.tau * i / seg
        ids.append(obj.add_vertex(cx + math.cos(a) * radius, cy + math.sin(a) * radius, cz))
    return ids


def stitch(obj: Obj, lower: list[int], upper: list[int]) -> None:
    """把两圈顶点缝成四边形带。"""
    n = len(lower)
    for i in range(n):
        j = (i + 1) % n
        obj.add_quad(lower[i], lower[j], upper[j], upper[i])


def lathe(obj: Obj, zs: list[float], radius_of, seg: int = SEG) -> list[list[int]]:
    """回转体：每个 z 生成一圈，逐圈缝合。返回各圈顶点号。"""
    rings = [ring(obj, (0.0, 0.0, z), radius_of(z), seg) for z in zs]
    for a, b in zip(rings, rings[1:]):
        stitch(obj, a, b)
    return rings


def icosahedron(obj: Obj, center: tuple[float, float, float], radius: float) -> None:
    """正二十面体（闭合、无边界）。"""
    cx, cy, cz = center
    t = (1.0 + math.sqrt(5.0)) / 2.0
    raw = [
        (-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0),
        (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
        (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1),
    ]
    norm = math.sqrt(1 + t * t)
    ids = []
    for x, y, z in raw:
        ids.append(obj.add_vertex(cx + radius * x / norm, cy + radius * y / norm, cz + radius * z / norm))
    faces = [
        (0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11),
        (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
        (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9),
        (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1),
    ]
    for a, b, c in faces:
        obj.add_face(ids[a], ids[b], ids[c])


def box(obj: Obj, center: tuple[float, float, float], half: float) -> None:
    """轴对齐立方体（闭合）。"""
    cx, cy, cz = center
    v = []
    for dz in (-half, half):
        for dy in (-half, half):
            for dx in (-half, half):
                v.append(obj.add_vertex(cx + dx, cy + dy, cz + dz))
    # v index = 4*(dz?1:0) + 2*(dy?1:0) + (dx?1:0)
    quads = [
        (0, 2, 3, 1),  # z-
        (4, 5, 7, 6),  # z+
        (0, 1, 5, 4),  # y-
        (2, 6, 7, 3),  # y+
        (0, 4, 6, 2),  # x-
        (1, 3, 7, 5),  # x+
    ]
    for a, b, c, d in quads:
        obj.add_quad(v[a], v[b], v[c], v[d])


def dumbbell() -> Obj:
    """CASE-021 / FIX-004：哑铃形单一刚体（两球 + 细颈），高 Bottleneck 但非关节。"""
    obj = Obj([
        "edge_cases/dumbbell.obj",
        "FIX-004 哑铃形单一刚体：两端椭球（径向 0.8 / 轴向 1.2）+ 细颈（半径 0.2）",
        "轴向 = +z；颈区 |z| < 1.0；椭球区 1.0 <= |z| <= 3.4",
        "期望：颈 region 的 bottleneck_score 落在 [0.7, 1.0]（高瓶颈证据，但无布尔关节判定）",
    ])

    def radius(z: float) -> float:
        az = abs(z)
        if az < 1.0:
            return 0.2
        t = (az - 2.2) / 1.2
        return max(0.2, 0.8 * math.sqrt(max(0.0, 1.0 - t * t)))

    zs = [-3.4 + 0.1 * i for i in range(69)]  # -3.4 .. 3.4
    lathe(obj, zs, radius)
    return obj


def cylinder() -> Obj:
    """CASE-022：等厚圆柱（无收缩），期望 bottleneck_score < 0.3。"""
    obj = Obj([
        "edge_cases/cylinder_unifrom_thickness.obj",
        "等厚圆柱：半径恒 0.5，z ∈ [0, 3]（沿 z 三等分可切成 3 个 region）",
        "期望：任一 region 的 bottleneck_score < 0.3（无瓶颈证据）",
    ])
    zs = [0.25 * i for i in range(13)]  # 0 .. 3.0
    lathe(obj, zs, lambda _z: 0.5)
    return obj


def two_components() -> Obj:
    """CASE-024：两个互不连通的组件。"""
    obj = Obj([
        "edge_cases/two_disconnected_components.obj",
        "两个互不连通的立方体：中心 (-2,0,0) 与 (2,0,0)，半边长 0.5",
        "期望：两个 region 落在不同 connectivity_component_id",
    ])
    box(obj, (-2.0, 0.0, 0.0), 0.5)
    box(obj, (2.0, 0.0, 0.0), 0.5)
    return obj


def y_branch() -> Obj:
    """CASE-025：Y 形分叉（主干 + 两条臂，共用分叉环）。"""
    obj = Obj([
        "edge_cases/y_branch.obj",
        "Y 形分叉：主干 z ∈ [0, 3]（半径 0.3），两条臂自 z=3 的分叉环沿 ±45° 伸出",
        "两条臂与主干**共享分叉环顶点**（同一批 OBJ 顶点索引），保证网格连通",
        "期望：branch_count = 1（主分叉），loop_count = 0",
    ])
    stem_zs = [0.25 * i for i in range(13)]  # 0 .. 3.0
    rings = lathe(obj, stem_zs, lambda _z: 0.3)
    junction = rings[-1]

    for sign in (1.0, -1.0):
        dx = sign * math.sin(math.radians(45.0))
        dz = math.cos(math.radians(45.0))
        prev = junction
        for k in range(1, 7):
            step = 0.35 * k
            cur = [
                obj.add_vertex(
                    obj.verts[junction[i] - 1][0] + dx * step,
                    obj.verts[junction[i] - 1][1],
                    obj.verts[junction[i] - 1][2] + dz * step,
                )
                for i in range(len(junction))
            ]
            stitch(obj, prev, cur)
            prev = cur
    return obj


def closed_loop() -> Obj:
    """CASE-026：闭合环（环面），期望 loop_count >= 1。"""
    obj = Obj([
        "edge_cases/closed_loop.obj",
        "环面（闭合环）：主半径 1.0、管半径 0.3，位于 xy 平面（轴向 +z）",
        "期望：loop_count >= 1",
    ])
    major, minor = 24, 12
    big_r, small_r = 1.0, 0.3
    grid: list[list[int]] = []
    for i in range(major):
        u = math.tau * i / major
        row = []
        for j in range(minor):
            v = math.tau * j / minor
            x = (big_r + small_r * math.cos(v)) * math.cos(u)
            y = (big_r + small_r * math.cos(v)) * math.sin(u)
            z = small_r * math.sin(v)
            row.append(obj.add_vertex(x, y, z))
        grid.append(row)
    for i in range(major):
        i2 = (i + 1) % major
        for j in range(minor):
            j2 = (j + 1) % minor
            obj.add_quad(grid[i][j], grid[i2][j], grid[i2][j2], grid[i][j2])
    return obj


def open_mesh() -> Obj:
    """CASE-028：有边界的开放网格（xy 平面 4x4 栅格）。"""
    obj = Obj([
        "edge_cases/open_mesh.obj",
        "开放栅格：xy 平面 z=0，[-1,1]^2，4x4 四边形（8x8=64 三角形）",
        "期望：boundary_flag = true（外周存在仅 1 面邻接的边界边）",
    ])
    n = 4
    grid: list[list[int]] = []
    for iy in range(n + 1):
        row = []
        for ix in range(n + 1):
            row.append(obj.add_vertex(-1.0 + 2.0 * ix / n, -1.0 + 2.0 * iy / n, 0.0))
        grid.append(row)
    for iy in range(n):
        for ix in range(n):
            obj.add_quad(grid[iy][ix], grid[iy][ix + 1], grid[iy + 1][ix + 1], grid[iy + 1][ix])
    return obj


def closed_sphere() -> Obj:
    """CASE-029：闭合球体（正二十面体），期望所有 region boundary_flag = false。"""
    obj = Obj([
        "edge_cases/closed_sphere.obj",
        "闭合球体：正二十面体（12 顶点 / 20 面），半径 1.0",
        "期望：boundary_flag = false（无边界边）",
    ])
    icosahedron(obj, (0.0, 0.0, 0.0), 1.0)
    return obj


def branch_detection_fail() -> Obj:
    """CASE-030：异常拓扑 —— 闭合球体 + 一个**不被任何面引用**的孤立顶点。"""
    obj = Obj([
        "edge_cases/branch_detection_fail.obj",
        "异常拓扑：正二十面体（半径 1.0）+ 孤立顶点 (5, 5, 5)，该顶点**不被任何面引用**",
        "期望：以孤立顶点构成的 region 无三角形 ⇒ 分支/环路检测失败 ⇒ evidence_incomplete = true；",
        "      其余 region 与邻接图正常",
    ])
    icosahedron(obj, (0.0, 0.0, 0.0), 1.0)
    obj.add_vertex(5.0, 5.0, 5.0)  # 孤立顶点（无面引用）
    return obj


FIXTURES = {
    "dumbbell.obj": dumbbell,
    "cylinder_unifrom_thickness.obj": cylinder,
    "two_disconnected_components.obj": two_components,
    "y_branch.obj": y_branch,
    "closed_loop.obj": closed_loop,
    "open_mesh.obj": open_mesh,
    "closed_sphere.obj": closed_sphere,
    "branch_detection_fail.obj": branch_detection_fail,
}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out",
        default="tests/fixtures/edge_cases",
        help="输出目录（默认 tests/fixtures/edge_cases）",
    )
    args = parser.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for name, build in sorted(FIXTURES.items()):
        obj = build()
        path = out / name
        path.write_text(obj.render(), encoding="utf-8", newline="\n")
        print(f"{path}: {len(obj.verts)} vertices, {len(obj.faces)} triangles")


if __name__ == "__main__":
    main()
