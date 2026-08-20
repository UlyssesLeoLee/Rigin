#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
UAI-UT-001 单元测试设计书生成器 (IPA 共通フレーム2013 準拠)。

依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之「単体テストプロセス」 (4.7) 编制。
设计原则:
- 数据驱动: 文档内容以 Python 数据结构定义, 渲染为 Markdown
- 每个测试用例遵循 "id/name/category/输入/期望/覆盖" 五要素
- 编号独立: UAI-UT-CASE-NNN 在模块间连续
- V1+ 全范围: 覆盖 13 个核心模块 + DCC 集成层 + V1+ 扩展点
- 章节结构严格遵循 ipa_standards.SECTION_STRUCTURES["UAI-UT-001"]
"""
import io
import sys
from pathlib import Path

# 引入共享 IPA 标准模块
sys.path.insert(0, str(Path(__file__).parent))
from ipa_standards import (
    DOC_IDENTITIES, SECTION_STRUCTURES,
    render_doc_header, render_section_zero, render_scope_section,
    render_assumptions_constraints, render_terms_section,
    make_filename, section_ref,
)

OUTPUT = Path(r"D:\Rigin\docs\UAI-Unit-Test-Design.md")


# ============================================================
# 元信息
# ============================================================
META = {
    "title": "Universal Articulation Intelligence — 单元测试设计书",
    "id": "UAI-UT-001",
    "version": "v0.1 (Draft)",
    "status": "测试设计阶段（Unit Test Design）— 定义模块级单元测试的目标、范围、策略、用例与覆盖门禁",
    "date": "2026-08-19",
    "author": "AI Research / Architecture (assisted)",
    "doc_standard": "参照日本 IPA 共通フレーム2013（SLCP-JCF2013）之「テスト設計プロセス」惯例编制，章节结构对齐典型单元测试设计书（テスト戦略/テスト対象/テスト技法/テスト環境/テストケース/完了基準）",
    "upstream_docs": [
        ("UAI-REQ-001", "《Universal Articulation Intelligence 需求定义书》v0.3", "上游依据"),
        ("UAI-BD-001", "《Universal Articulation Intelligence 基本设计书》v0.3", "上游依据（系统构成/模块划分/§14 测试方针）"),
        ("UAI-DD-001", "《Universal Articulation Intelligence 详细设计书》v0.3", "上游依据（模块内部/数据结构/接口契约/错误码/DCC §11.5）"),
        ("UAI-POC-001", "《UAI PoC 最小闭环开发计划书》v0.1", "下游关联（§5 退出准则 EXIT-007 单元测试独立性）"),
        ("UAI-MOCK-001", "《UAI Mock 测试项目设计书》v0.1", "下游关联（Mock Provider 行为契约）"),
    ],
    "scope": "V1+ 全范围",
    "purpose": "为 UAI Rust Core 各模块（UAI-DD-MOD-001~013）及 V1+ 扩展层（DCC 集成层、API Gateway 网络层、新输入类型适配层等）定义单元测试设计基线：测试目标、测试对象、用例设计、覆盖目标、Mock 策略、度量门禁。本文档不描述具体测试代码实现，只定义\"测什么、怎么测、合格标准\"。",
    "non_goals": [
        "不包含集成测试设计（见 UAI-IT-001）",
        "不包含端到端系统测试设计（见 UAI-ST-001）",
        "不锁定具体测试框架（如 cargo test、rstest、mockall 等），仅给出能力方向",
        "不包含性能/负载/安全等非功能测试详细设计（这些纳入系统测试 ST 或专项测试设计）",
    ],
    "scope_in": [
        "13 个核心模块的内部组件/函数级单元测试设计（UAI-DD-MOD-001~013）",
        "V1+ 扩展层：DCC 集成层（UAI-DD-DCC-001~004）",
        "V1+ 扩展层：API Gateway 网络层（对应 UAI-API-001~005 的网络化实现）",
        "V1+ 扩展层：新输入类型适配层（Point Cloud / 3DGS / Video / Mocap 适配模块，需求附录 A.1）",
        "V1+ 扩展层：新输出原语编译器（Muscle / Tendon / Cable / Soft Structure 等，需求附录 A.2）",
        "共享测试设施：Test Double 策略、Fixture 管理、Assertion 库、覆盖率度量",
    ],
    "scope_out": [
        "模块间集成测试（UAI-IT-001）",
        "端到端/验收测试（UAI-ST-001）",
        "性能基准与压测（ST 或专项）",
        "安全渗透测试（ST）",
        "DCC 软件兼容性矩阵测试（ST）",
    ],
    "audience": [
        "Rust Core 工程师（最直接读者）",
        "QA 工程师（用例设计评审与执行）",
        "架构师（覆盖门禁与设计回归分析）",
        "CI 平台维护者（门禁规则配置）",
    ],
}


# ============================================================
# 测试策略
# ============================================================
TEST_STRATEGY = {
    "approach": "白盒测试为主，以模块为粒度组织；Mock 替代外部 Provider 与跨模块依赖，保证测试在无外部服务条件下确定性与可重复执行。",
    "techniques": [
        ("等价类划分", "按 UAI-FR-* 需求 ID 划分功能等价类，每个等价类至少 1 个代表用例。"),
        ("边界值分析", "对数值型输入（厚度/曲率/伸长度等）在 [0, 1] / 阈值附近构造边界值。"),
        ("错误猜测", "针对已知风险（R-01 LLM 不可靠、R-02 Bottleneck 误判等）设计对抗性用例。"),
        ("状态转移测试", "针对 ProcessingRun 状态机（Accepted→Running→Completed/PartiallyCompleted/Failed）与 ValidationReport 状态构造覆盖。"),
        ("契约测试", "对 Provider 抽象接口（LLM/Physics/Vector/Graph/DCC）构造符合 §8.5 / §11.5 接口契约的 Mock 实现，确保调用方契约兼容性。"),
        ("属性测试（Property-based）", "对结构不变量（如 Region Adjacency Graph 无环、Skeleton Hierarchy 严格树形）使用随机生成+不变量断言。"),
        ("黄金主测试（Golden Master）", "对 DSL 编译、Bottleneck 评分等确定性算法使用固定输入+固定期望输出比对。"),
    ],
    "mock_strategy": {
        "philosophy": "Mock 外部 Provider（LLM/Physics/Vector/Graph/DCC），不 Mock 核心领域逻辑（UAI-NFR-GEN-001 Rust 侧逻辑必须真实运行）。",
        "tools": "Mock 工具能力方向: 函数级桩（trait mock）、行为预设（scenario-based mock）、调用记录（spy）。具体 crate 选型留待实装（候选：mockall、wiremock、custom scenario registry，参考 UAI-MOCK-001 的实现模式）。",
        "fixture": "测试资产（FIX-001~005）由 UAI-MOCK-001 提供；新输入类型（Point Cloud / 3DGS / Video）的 fixture 须按相同元数据规范构造。",
        "determinism": "所有时间相关测试使用注入时钟（clock injection），不依赖 wall clock。",
    },
    "coverage_targets": {
        "statement": 0.85,
        "branch": 0.75,
        "path": "对所有关键算法（Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象）覆盖主要路径，复杂分支不少于 60%",
        "mutation": "对核心模块（MOD-001/003/004/008/009/010）执行 mutation testing，mutation score ≥ 0.70",
        "note": "V1+ 扩展模块（DCC/新输入/新输出）的覆盖率目标初期为 0.70（语句）/ 0.60（分支），成熟后提升至核心模块标准。",
    },
    "naming_convention": "测试函数命名: `ut_<module>_<component>_<scenario>_<expected>`，例如 `ut_ingest_integrity_validator_non_manifold_mesh_returns_reject`。",
    "test_isolation": "每个测试用例须为独立 crate 内 #[test] / #[tokio::test] 函数，禁止用例间共享可变状态；使用 fresh fixture per case（#[fixture] 每次新建）。",
    "async_handling": "所有 async 函数测试使用 #[tokio::test] 或等价机制；不依赖真实时间（tokio::time::pause / advance）。",
}


# ============================================================
# 测试设施
# ============================================================
TEST_INFRA = {
    "test_double_registry": "建立 `tests/test_doubles/` 目录，统一托管所有 Mock 实现；Mock 与产品代码同 crate 编译以便类型检查，但通过 cfg(test) 隔离避免进入发布物。",
    "fixture_management": "测试资产（mesh / 序列 / 视频 / 3DGS）以二进制形式提交至 tests/fixtures/，配合 fixtures.toml 元数据描述文件（含预期分类/反例标记/定性期望方向）。",
    "assertion_libraries": "基础断言: 内置 assert!/assert_eq!; 浮点容差: approx crate 或自定义 ulps 容差; JSON Schema 校验: jsonschema crate; 图同构: 自定义或 petgraph 辅助。",
    "property_testing": "使用 proptest / quickcheck 风格框架; DSL 解析、Region Adjacency 构造、Pattern 抽象等场景生成随机输入并验证不变量。",
    "snapshot_testing": "对确定性算法（DSL 编译输出、Bottleneck 评分）的输出使用 insta 或等价 snapshot 测试，snapshot 文件与代码同仓 review。",
    "coverage_tool": "cargo-tarpaulin 或 cargo-llvm-cov; 在 CI 中生成 coverage.html 与 lcov.info; 覆盖率门禁以 core 模块（lib.rs 起的 domain 层）为目标范围，不含 bin/cli 与 example。",
    "test_execution_modes": [
        "fast (默认): 排除 marked_slow 的用例，CI 必跑，< 5 min",
        "full: 包含所有用例，含 mutation testing，本地/CI nightly",
        "property: 仅属性测试，独立 run profile",
    ],
    "mock_provider_reuse": "复用 UAI-MOCK-001 定义的 Mock Provider，但本层级关注 Mock 自身的单元测试（即\"测 Mock 行为是否符合契约\"，而非通过 Mock 测产品）。",
}


# ============================================================
# 度量与门禁
# ============================================================
QUALITY_GATES = {
    "ci_required": [
        "编译通过 (cargo build --all-targets)",
        "静态分析 (cargo clippy -- -D warnings)",
        "format 检查 (cargo fmt --check)",
        "unit tests fast (cargo test --lib --bins)",
        "coverage 报告生成 (cargo-tarpaulin)",
        "覆盖率门禁: core 模块语句 ≥ 0.85, 分支 ≥ 0.75（V1+ 扩展模块 ≥ 0.70/0.60）",
    ],
    "ci_nightly": [
        "full unit tests (含 marked_slow)",
        "mutation testing (cargo-mutants) on core modules",
        "property tests (proptest default cases 10000)",
        "doc tests (cargo test --doc)",
    ],
    "pre_release": [
        "覆盖率人工 review 漏测区域",
        "测试用例与需求追踪矩阵对齐 (无 orphan case / 无 un-traced requirement)",
        "新增/修改代码的测试 review 强制门禁",
    ],
    "metrics_collected": [
        "line_coverage / branch_coverage / region_coverage / mutation_score",
        "test_count (按模块/按类别)",
        "test_execution_time (mean / p95 / p99)",
        "test_flakiness_rate (重跑成功率)",
    ],
}


# ============================================================
# 模块测试数据
# ============================================================

MODULES = [
    {
        "id": "UAI-DD-MOD-001",
        "name": "Ingestion & Validation",
        "short": "MOD-001",
        "responsibility": "校验输入资产格式与完整性，转换为内部统一网格表示",
        "components": ["FormatDetector", "MeshParser (Static Mesh 专用)", "IntegrityValidator", "IngestResultEmitter"],
        "traces": ["UAI-FR-DEC-001", "UAI-FR-DATA-001", "UAI-NFR-SEC-001", "UAI-ERR-001"],
        "test_objectives": [
            "FormatDetector: 正确识别并路由支持的资产格式",
            "MeshParser: 完整解析为内部统一表示，保留所有必要字段",
            "IntegrityValidator: 准确检出非流形/退化/孤立/超限缺陷",
            "IngestResultEmitter: 正确产出 ProcessingRun 初始状态",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-001", "name": "OBJ 格式正常输入解析", "category": "happy-path",
             "components": "FormatDetector, MeshParser, IntegrityValidator",
             "pre": "测试资产: obj/v1/clean_quad_sphere.obj; Manifest: StaticMesh",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "调用完整 Ingestion 流程",
             "expected": "Ok(InternalMesh { mesh_id, vertices[>=100], faces[>=200], schema_version=1 }), ProcessingRun.status=Accepted, warnings=[]",
             "mocks": "无 (Ingestion 无外部依赖)",
             "covers": "UAI-FR-DEC-001, UAI-NFR-SEC-001, UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-002", "name": "GLB 二进制格式解析", "category": "happy-path",
             "components": "FormatDetector, MeshParser",
             "pre": "测试资产: glb/v1/dragon.glb",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "二进制 glTF 解析",
             "expected": "Ok(InternalMesh) 含 normals/uvs 字段; warnings 可能含 uv 缺失但通过",
             "mocks": "无",
             "covers": "UAI-FR-DEC-001, UAI-FR-DATA-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-003", "name": "FormatDetector 拒绝不支持格式", "category": "error",
             "components": "FormatDetector",
             "pre": "测试资产: png 图像文件误传入",
             "input": "ingest(png_file, StaticMesh)",
             "op": "格式识别",
             "expected": "Err(IngestError::UnsupportedFormat(\"png\"))",
             "mocks": "无",
             "covers": "UAI-ERR-001, UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-004", "name": "非流形边比例超阈值拒绝", "category": "error",
             "components": "IntegrityValidator",
             "pre": "测试资产: edge_cases/non_manifold_high_ratio.obj (非流形边比例 > T_manifold=0.05)",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "完整性校验",
             "expected": "Err(IngestError::IntegrityViolation{stage: 'manifold', ratio: 0.12, threshold: 0.05})",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001, UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-005", "name": "退化三角形存在但通过警告", "category": "edge",
             "components": "IntegrityValidator",
             "pre": "测试资产: edge_cases/degenerate_triangles_minor.obj (< 5 退化面)",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "完整性校验",
             "expected": "Ok(InternalMesh) 但 warnings 含 ['degenerate_triangle_count=4']",
             "mocks": "无",
             "covers": "UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-006", "name": "孤立顶点存在但通过警告", "category": "edge",
             "components": "IntegrityValidator",
             "pre": "测试资产: edge_cases/isolated_vertices.obj",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "完整性校验",
             "expected": "Ok(InternalMesh) 但 warnings 含 ['isolated_vertex_count=N']",
             "mocks": "无",
             "covers": "UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-007", "name": "超大小限制拒绝", "category": "error",
             "components": "IntegrityValidator",
             "pre": "测试资产: 顶点/面数 > 1.0e8 (超 NFR 配置上限)",
             "input": "ingest(asset_file, StaticMesh)",
             "op": "大小校验",
             "expected": "Err(IngestError::SizeLimitExceeded{count: N, limit: 1.0e8})",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001, UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-008", "name": "空文件输入处理", "category": "edge",
             "components": "MeshParser",
             "pre": "测试资产: empty.obj (0 顶点 0 面)",
             "input": "ingest(empty_file, StaticMesh)",
             "op": "解析",
             "expected": "Err(IngestError::EmptyAsset) 或 IntegrityViolation, 不应 panic",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-009", "name": "资产类型标签不匹配", "category": "error",
             "components": "FormatDetector, IngestResultEmitter",
             "pre": "测试资产为 Point Cloud 但 tag=StaticMesh (V1 输入类型)",
             "input": "ingest(pc_file, StaticMesh)",
             "op": "类型一致性校验",
             "expected": "Err(IngestError::TypeMismatch{expected: 'StaticMesh', actual_inferred: 'PointCloud'})",
             "mocks": "无",
             "covers": "UAI-ERR-001",
             "trace": "UAI-DD-MOD-001"},
            {"id": "UAI-UT-CASE-010", "name": "IngestResultEmitter 写入 ProcessingRun", "category": "contract",
             "components": "IngestResultEmitter",
             "pre": "已 mock 的 InMemoryProcessingRunStore",
             "input": "Accepted 路径: 有效输入",
             "op": "emit(ProcessingRun{run_id, asset_ref, status: Accepted, stage_timeline: [{stage=0, start_at, end_at, status: Success}]})",
             "expected": "store 中可查询该 run_id; stage_timeline 阶段 0 标记为 Success",
             "mocks": "ProcessingRunStore trait (in-memory impl)",
             "covers": "UAI-NFR-OBS-002",
             "trace": "UAI-DD-MOD-001, UAI-DD-DATA-§3.7"},
        ],
    },
    {
        "id": "UAI-DD-MOD-002",
        "name": "Geometry Feature Engine",
        "short": "MOD-002",
        "responsibility": "并行计算网格表面曲率/厚度/体积/伸长度/对称性/空间关系/测地距离/中轴结构",
        "components": ["CurvatureEstimator", "ThicknessVolumeEstimator", "ElongationSymmetryAnalyzer",
                       "SpatialRelationBuilder", "MedialStructureExtractor", "GeometryEvidenceAggregator"],
        "traces": ["UAI-FR-GEO-001~006"],
        "test_objectives": [
            "各 Estimator 在典型网格上产出稳定数值",
            "并行化路径产生与串行一致的结果（顺序无关）",
            "对退化/病态输入不 panic，记录 evidence_incomplete",
            "GeometryEvidence 聚合字段完整且 schema_version 正确",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-011", "name": "球面曲率估计稳定", "category": "happy-path",
             "components": "CurvatureEstimator",
             "pre": "FIX-001 (已知曲率的人形网格) 或 unit_sphere 单元测试资产",
             "input": "extract_geometry(mesh, regions)",
             "op": "对球状 region 计算曲率",
             "expected": "curvature_stats.mean ≈ 1/r (容差 ±0.05); std/max 字段非 NaN",
             "mocks": "无",
             "covers": "UAI-FR-GEO-001",
             "trace": "UAI-DD-MOD-002, UAI-DD-DATA-§3.2"},
            {"id": "UAI-UT-CASE-012", "name": "管状结构伸长度高", "category": "happy-path",
             "components": "ElongationSymmetryAnalyzer",
             "pre": "edge_cases/cylinder_long.obj (明显细长结构)",
             "input": "extract_geometry(mesh, regions[long_cylinder])",
             "op": "伸长度计算",
             "expected": "elongation > 0.7 (高伸长度)",
             "mocks": "无",
             "covers": "UAI-FR-GEO-003",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-013", "name": "球体伸长度低", "category": "happy-path",
             "components": "ElongationSymmetryAnalyzer",
             "pre": "unit_sphere.obj",
             "input": "extract_geometry(mesh, regions[sphere])",
             "op": "伸长度计算",
             "expected": "elongation < 0.3 (低伸长度)",
             "mocks": "无",
             "covers": "UAI-FR-GEO-003",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-014", "name": "厚度估计非负且有界", "category": "property",
             "components": "ThicknessVolumeEstimator",
             "pre": "10 个随机 mesh fixture",
             "input": "extract_geometry 对所有 region",
             "op": "属性测试: 100 个随机采样点",
             "expected": "thickness >= 0; thickness <= mesh.bounding_box.diagonal",
             "mocks": "无",
             "covers": "UAI-FR-GEO-002",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-015", "name": "镜像对称部件对称性分数高", "category": "happy-path",
             "components": "ElongationSymmetryAnalyzer",
             "pre": "edge_cases/symmetric_arms.obj (左右对称结构)",
             "input": "extract_geometry(mesh, regions)",
             "op": "对称性检测",
             "expected": "symmetry_score > 0.8; 标识 SYMMETRIC_WITH 关系",
             "mocks": "无",
             "covers": "UAI-FR-GEO-004",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-016", "name": "空间关系 + 测地距离计算", "category": "happy-path",
             "components": "SpatialRelationBuilder",
             "pre": "edge_cases/two_disconnected_components.obj",
             "input": "extract_geometry(mesh, regions)",
             "op": "构建 region 邻接 + 测地距离",
             "expected": "geodesic_adjacency 反映真实邻接; 跨组件 region 距离 = +inf 或 sentinel",
             "mocks": "无",
             "covers": "UAI-FR-GEO-005",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-017", "name": "中轴提取对管状结构有效", "category": "happy-path",
             "components": "MedialStructureExtractor",
             "pre": "edge_cases/cylinder_long.obj",
             "input": "extract_geometry(mesh, regions[cylinder])",
             "op": "中轴线提取",
             "expected": "medial_summary 含 axis 起点/终点 + 半径; 与 cylinder 几何中心吻合 (容差 ±5%)",
             "mocks": "无",
             "covers": "UAI-FR-GEO-006",
             "trace": "UAI-DD-MOD-002"},
            {"id": "UAI-UT-CASE-018", "name": "并行执行与串行结果一致", "category": "contract",
             "components": "全部 Estimator",
             "pre": "FIX-001",
             "input": "两次调用: 并行 (rayon) vs 串行 (单线程)",
             "op": "compare two outputs",
             "expected": "Map<RegionId, GeometryEvidence> 在忽略 field 顺序与浮点末位误差后等价",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-003",
             "trace": "UAI-DD-MOD-002, UAI-DD-NFR-001"},
            {"id": "UAI-UT-CASE-019", "name": "单 region 失败不阻断其他", "category": "error",
             "components": "任意 Estimator (注入 panic 模拟)",
             "pre": "FIX-001 + 在内部 Estimator 注入 Err",
             "input": "extract_geometry 对 multi-region mesh",
             "op": "故障注入",
             "expected": "失败 region: evidence_incomplete=true; 成功 region 正常; 不 panic, 返回 Partial Result",
             "mocks": "无 (内部故障注入)",
             "covers": "UAI-ERR-002",
             "trace": "UAI-DD-MOD-002, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-UT-CASE-020", "name": "GeometryEvidence schema_version 一致", "category": "contract",
             "components": "GeometryEvidenceAggregator",
             "pre": "任意输入",
             "input": "extract_geometry 任意 mesh",
             "op": "检查输出 schema_version",
             "expected": "所有 evidence.schema_version 相同且等于当前 lib 常量",
             "mocks": "无",
             "covers": "UAI-DATA-003",
             "trace": "UAI-DD-MOD-002, UAI-DD-DATA-§3.2"},
        ],
    },
    {
        "id": "UAI-DD-MOD-003",
        "name": "Topology Feature Engine",
        "short": "MOD-003",
        "responsibility": "计算连通性/组件/边界/缝合线/分支/环路/瓶颈评分/区域邻接",
        "components": ["ConnectivityAnalyzer", "BoundarySeamDetector", "BranchLoopDetector",
                       "BottleneckScorer", "RegionAdjacencyBuilder"],
        "traces": ["UAI-FR-TOP-001~006", "UAI-BD-FUNC-002", "UAI-DD-ALG-001"],
        "test_objectives": [
            "BottleneckScorer 只产出连续分数, 不做布尔 Joint 判定 (强制 UAI-FR-TOP-006)",
            "Bottleneck 分数对已知强瓶颈案例产出高值, 但绝不直接标记 joint",
            "Region Adjacency Graph 满足无环/连通性等不变量",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-021", "name": "BottleneckScorer 哑铃形高分数", "category": "happy-path",
             "components": "BottleneckScorer",
             "pre": "FIX-004 (哑铃形单一刚体 — 已知高 Bottleneck 非关节)",
             "input": "extract_topology(mesh, regions)",
             "op": "瓶颈评分",
             "expected": "bottleneck_score ∈ [0.7, 1.0]; 严禁 is_joint=true (该字段不存在)",
             "mocks": "无",
             "covers": "UAI-FR-TOP-004, UAI-FR-TOP-006 (强约束)",
             "trace": "UAI-DD-MOD-003, UAI-DD-ALG-001"},
            {"id": "UAI-UT-CASE-022", "name": "BottleneckScorer 圆柱形低分数", "category": "happy-path",
             "components": "BottleneckScorer",
             "pre": "edge_cases/cylinder_unifrom_thickness.obj (无明显收缩)",
             "input": "extract_topology",
             "op": "瓶颈评分",
             "expected": "bottleneck_score < 0.3",
             "mocks": "无",
             "covers": "UAI-FR-TOP-004",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-023", "name": "BottleneckScorer 仅产出证据分数 (类型检查)", "category": "contract",
             "components": "BottleneckScorer",
             "pre": "任意输入",
             "input": "检查 TopologyEvidence 字段定义",
             "op": "编译期类型检查 + 运行时反射",
             "expected": "TopologyEvidence 不含 is_joint / joint_type 字段; 仅含 bottleneck_score (Float32 0-1)",
             "mocks": "无",
             "covers": "UAI-FR-TOP-006 (强制架构级约束)",
             "trace": "UAI-DD-MOD-003, UAI-BD-FUNC-002"},
            {"id": "UAI-UT-CASE-024", "name": "连体网格多组件正确分割", "category": "happy-path",
             "components": "ConnectivityAnalyzer",
             "pre": "edge_cases/two_disconnected_components.obj",
             "input": "extract_topology",
             "op": "组件分析",
             "expected": "connectivity_component_id 划分正确, 2 个 region 在不同 component",
             "mocks": "无",
             "covers": "UAI-FR-TOP-001",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-025", "name": "分支环路检测 (树状结构)", "category": "happy-path",
             "components": "BranchLoopDetector",
             "pre": "edge_cases/y_branch.obj (Y 形分叉)",
             "input": "extract_topology",
             "op": "分支/环路分析",
             "expected": "branch_count=1 (主分叉); loop_count=0",
             "mocks": "无",
             "covers": "UAI-FR-TOP-003",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-026", "name": "环路检测 (闭合环结构)", "category": "happy-path",
             "components": "BranchLoopDetector",
             "pre": "edge_cases/closed_loop.obj",
             "input": "extract_topology",
             "op": "环路分析",
             "expected": "loop_count >= 1",
             "mocks": "无",
             "covers": "UAI-FR-TOP-003",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-027", "name": "Region Adjacency Graph 无环不变量", "category": "property",
             "components": "RegionAdjacencyBuilder",
             "pre": "20 个随机 region 划分 fixture",
             "input": "对每组输入构建邻接图",
             "op": "属性测试",
             "expected": "邻接图无环 (PART_OF 边除外); 节点度满足基本约束",
             "mocks": "无",
             "covers": "UAI-FR-TOP-005",
             "trace": "UAI-DD-MOD-003, UAI-DD-REL-001"},
            {"id": "UAI-UT-CASE-028", "name": "BoundarySeamDetector 标识边界", "category": "happy-path",
             "components": "BoundarySeamDetector",
             "pre": "edge_cases/open_mesh.obj (有边界)",
             "input": "extract_topology",
             "op": "边界检测",
             "expected": "boundary_flag=true (至少一个 region)",
             "mocks": "无",
             "covers": "UAI-FR-TOP-002",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-029", "name": "boundary 检测在闭合网格为 false", "category": "happy-path",
             "components": "BoundarySeamDetector",
             "pre": "edge_cases/closed_sphere.obj (无边界)",
             "input": "extract_topology",
             "op": "边界检测",
             "expected": "boundary_flag=false for all regions",
             "mocks": "无",
             "covers": "UAI-FR-TOP-002",
             "trace": "UAI-DD-MOD-003"},
            {"id": "UAI-UT-CASE-030", "name": "分支度异常 region 标记 incomplete", "category": "error",
             "components": "BranchLoopDetector",
             "pre": "edge_cases/branch_detection_fail.obj (故意构造异常拓扑)",
             "input": "extract_topology",
             "op": "强制算法返回 Err",
             "expected": "该 region evidence_incomplete=true; 邻接图其他部分正常",
             "mocks": "无",
             "covers": "UAI-ERR-002",
             "trace": "UAI-DD-MOD-003"},
        ],
    },
    {
        "id": "UAI-DD-MOD-004",
        "name": "Structural Decomposition Engine",
        "short": "MOD-004",
        "responsibility": "执行层级化递归拆分, 应用 Structural Grammar 规则集, 判断拆分终止",
        "components": ["GrammarRuleEngine", "DecompositionController", "PartGraphBuilder"],
        "traces": ["UAI-FR-DEC-001~004", "UAI-FR-GRAM-001~003", "UAI-DD-ALG-002"],
        "test_objectives": [
            "GrammarRuleEngine 各规则判定逻辑可独立测试",
            "DecompositionController 终止判断与 §7.2 算法一致",
            "PartGraphBuilder 产出的层级树严格父子 (无环, 完整覆盖)",
            "规则触发可追溯 (UAI-FR-GRAM-002)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-031", "name": "Bottleneck Rule 对高瓶颈 region 触发拆分", "category": "happy-path",
             "components": "GrammarRuleEngine (Bottleneck Rule)",
             "pre": "FIX-004 (哑铃); region.bottleneck_score=0.85",
             "input": "rule.evaluate(region, evidence)",
             "op": "规则评估",
             "expected": "RuleVerdict { trigger: true, confidence > 0.5, explanation 含 'bottleneck_score=0.85' }",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-032", "name": "Motion Independence Rule 在无 motion 数据时不触发", "category": "edge",
             "components": "GrammarRuleEngine (Motion Independence Rule)",
             "pre": "evidence.motion_summary = None",
             "input": "rule.evaluate",
             "op": "规则评估",
             "expected": "RuleVerdict { trigger: false, confidence: 0.0, explanation: 'no motion evidence' }",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-033", "name": "Symmetry Rule 在对称 region 触发", "category": "happy-path",
             "components": "GrammarRuleEngine (Symmetry Rule)",
             "pre": "edge_cases/symmetric_arms.obj; evidence.symmetry_score=0.9",
             "input": "rule.evaluate",
             "op": "规则评估",
             "expected": "RuleVerdict { trigger: true, confidence > 0.7, explanation 含 symmetry_score }",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-034", "name": "DecompositionController 终止判断", "category": "contract",
             "components": "DecompositionController",
             "pre": "证据上下文无任何规则触发 (全 empty verdicts)",
             "input": "should_decompose_further(region, evidence, grammar_rules)",
             "op": "调用 §7.2 算法",
             "expected": "return Terminate",
             "mocks": "无",
             "covers": "UAI-FR-DEC-002",
             "trace": "UAI-DD-MOD-004, UAI-DD-ALG-002"},
            {"id": "UAI-UT-CASE-035", "name": "多规则加权求和 (高权重触发)", "category": "contract",
             "components": "DecompositionController",
             "pre": "3 条规则: conf=[0.4, 0.3, 0.5], weight=[1, 2, 1]; weighted=0.4+0.6+0.5=1.5",
             "input": "should_decompose_further",
             "op": "调用加权算法",
             "expected": "weighted_confidence (归一化后) > THRESHOLD_CONTINUE → ContinueDecompose",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001",
             "trace": "UAI-DD-MOD-004, UAI-DD-ALG-002"},
            {"id": "UAI-UT-CASE-036", "name": "PartGraphBuilder 输出严格层级树", "category": "property",
             "components": "PartGraphBuilder",
             "pre": "20 个随机 region + 规则 verdict 序列",
             "input": "build(graph_input)",
             "op": "属性测试: 检查结构性不变量",
             "expected": "(1) 树形 (无环, 除 PART_OF 边); (2) 根唯一 (asset 节点); (3) 每节点有触发规则引用",
             "mocks": "无",
             "covers": "UAI-FR-DEC-001, UAI-FR-GRAM-002",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-037", "name": "未知类别 region 仍产出拆分建议", "category": "happy-path",
             "components": "全部",
             "pre": "FIX-003 (未知/虚构类别, 训练库外)",
             "input": "完整 Decomposition 流程",
             "op": "end-to-end in single module",
             "expected": "产出非空 PartGraph; 不抛 'unknown category' 异常",
             "mocks": "无",
             "covers": "UAI-FR-DEC-004, UAI-FR-DEC-003",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-038", "name": "空输入 (无 region) 安全返回", "category": "edge",
             "components": "DecompositionController, PartGraphBuilder",
             "pre": "empty regions set",
             "input": "decompose(empty)",
             "op": "调用",
             "expected": "Ok(PartGraph { nodes: [] }) 不 panic",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-039", "name": "规则评估可追溯 (UAI-FR-GRAM-002)", "category": "contract",
             "components": "PartGraphBuilder",
             "pre": "任意输入",
             "input": "build 输出",
             "op": "检查 PartGraph 节点字段",
             "expected": "每个节点含 triggering_rules: List<RuleReference> 字段 (非空) 指向 RuleVerdict",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-002",
             "trace": "UAI-DD-MOD-004"},
            {"id": "UAI-UT-CASE-040", "name": "THRESHOLD_CONTINUE 配置可注入", "category": "contract",
             "components": "DecompositionController",
             "pre": "thresholds.continue_decompose = 0.7 (自定义)",
             "input": "should_decompose_further with custom threshold",
             "op": "变更阈值观察行为",
             "expected": "weighted_confidence=0.65 → Terminate; 0.75 → Continue; 边界 0.7 严格比较",
             "mocks": "无",
             "covers": "UAI-FR-DEC-002, UAI-DD-ALG-002",
             "trace": "UAI-DD-MOD-004"},
        ],
    },
    {
        "id": "UAI-DD-MOD-005",
        "name": "Retrieval Coordinator",
        "short": "MOD-005",
        "responsibility": "协调 Vector 检索与 Graph 匹配, 产出候选相似结构与模式",
        "components": ["VectorQueryClient", "GraphMatcher", "PatternCandidateRanker"],
        "traces": ["UAI-FR-VEC-001~004", "UAI-FR-GRAPH-001~003", "UAI-DD-IF-005"],
        "test_objectives": [
            "VectorQueryClient 调用符合 §8.5 接口契约",
            "GraphMatcher 对 Vector 结果执行子图同构近似",
            "PatternCandidateRanker 综合向量相似度 + 图匹配度排序",
            "Provider 切换不需修改 MOD-005 代码 (UAI-NFR-EXT-001)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-041", "name": "VectorQueryClient 符合接口契约", "category": "contract",
             "components": "VectorQueryClient",
             "pre": "Mock Vector Store 注入",
             "input": "query(vector=fixture_vec, top_k=5)",
             "op": "调用",
             "expected": "调用 Mock 的 query 方法且传参一致; 返回 List<{ref, score}>; score ∈ [0,1]",
             "mocks": "VectorStore trait (mock)",
             "covers": "UAI-NFR-EXT-001, UAI-DD-IF-005",
             "trace": "UAI-DD-MOD-005, UAI-DD-IF-005"},
            {"id": "UAI-UT-CASE-042", "name": "GraphMatcher 部分匹配产出匹配度", "category": "happy-path",
             "components": "GraphMatcher",
             "pre": "query_subgraph 与候选 5 个 instance graph (3 个完全匹配, 2 个部分)",
             "input": "match_pattern(query_subgraph)",
             "op": "近似子图匹配",
             "expected": "5 个结果; 完全匹配 score=1.0; 部分匹配 score ∈ (0, 1); 无匹配时为空 List",
             "mocks": "GraphStore trait (mock)",
             "covers": "UAI-FR-GRAPH-002",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-043", "name": "空候选结果处理", "category": "edge",
             "components": "VectorQueryClient, GraphMatcher, PatternCandidateRanker",
             "pre": "Mock Vector Store 返回空 List",
             "input": "retrieve(vector, k=10)",
             "op": "完整流程",
             "expected": "Ok(List::new()) 不 panic; ranker 跳过空输入",
             "mocks": "VectorStore 返回 []",
             "covers": "UAI-ERR-002",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-044", "name": "Provider 切换 (Vector Local → Remote)", "category": "contract",
             "components": "VectorQueryClient",
             "pre": "同一接口 Local impl (in-mem) vs Remote impl (HTTP mock)",
             "input": "同一调用, 不同实现注入",
             "op": "两轮调用",
             "expected": "返回结构一致; 调用方代码无修改",
             "mocks": "两种 VectorStore impl",
             "covers": "UAI-NFR-EXT-001",
             "trace": "UAI-DD-MOD-005, UAI-DEPLOY-CONF-001"},
            {"id": "UAI-UT-CASE-045", "name": "PatternCandidateRanker 排序稳定性", "category": "property",
             "components": "PatternCandidateRanker",
             "pre": "30 组 (vector_sim, graph_match) 随机样本",
             "input": "rank(candidates)",
             "op": "属性测试",
             "expected": "rank 结果按 final_score = α·sim + β·match_score 严格降序; α+β=1.0",
             "mocks": "无",
             "covers": "UAI-FR-VEC-003",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-046", "name": "top_k=0 边界", "category": "edge",
             "components": "VectorQueryClient",
             "pre": "top_k=0",
             "input": "query(vec, k=0)",
             "op": "调用",
             "expected": "Ok([]) 或 Err(SpecViolation), 取决于 §8.5 契约定义 (建议 Ok([]))",
             "mocks": "VectorStore mock",
             "covers": "UAI-ERR-001",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-047", "name": "Vector + Graph 联动顺序", "category": "contract",
             "components": "全部",
             "pre": "Spy Vector Store + Spy Graph Store",
             "input": "retrieve(vec, k=5)",
             "op": "调用顺序断言",
             "expected": "Vector 必先调用, Graph 调用次数 ≤ Vector 返回数; 不可并行 (依赖)",
             "mocks": "Spy 实现",
             "covers": "UAI-FR-VEC-003 (Vector→Graph 顺序)",
             "trace": "UAI-DD-MOD-005, UAI-BD-FLOW-001"},
            {"id": "UAI-UT-CASE-048", "name": "图匹配超时不阻塞", "category": "error",
             "components": "GraphMatcher",
             "pre": "Mock Graph Store 模拟 5s 延迟",
             "input": "match_pattern 设置 timeout=100ms",
             "op": "超时处理",
             "expected": "返回 Err(Timeout) 或部分结果 (取决于 §8.5 契约) 不挂起",
             "mocks": "GraphStore mock 延迟",
             "covers": "UAI-ERR-003",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-049", "name": "候选输出含 source_instance_ref", "category": "contract",
             "components": "PatternCandidateRanker",
             "pre": "任意输入",
             "input": "retrieve",
             "op": "检查输出字段",
             "expected": "每个 SimilarPatternCandidate 含 pattern_ref/vector_similarity/graph_match_score/source_instance_id",
             "mocks": "无",
             "covers": "UAI-FR-VEC-002, UAI-FR-GRAPH-002",
             "trace": "UAI-DD-MOD-005"},
            {"id": "UAI-UT-CASE-050", "name": "K 大于候选数处理", "category": "edge",
             "components": "VectorQueryClient",
             "pre": "Mock Vector 内部仅 3 个候选, k=10",
             "input": "query(vec, k=10)",
             "op": "调用",
             "expected": "Ok(长度=3); 不报错 (允许 K>实际候选数, 按 UAI-MOCK-001 Part C.3 约定)",
             "mocks": "VectorStore 固定 3 候选",
             "covers": "UAI-ERR-002",
             "trace": "UAI-DD-MOD-005, UAI-MOCK-§C.3"},
        ],
    },
    {
        "id": "UAI-DD-MOD-006",
        "name": "Structural DSL Layer",
        "short": "MOD-006",
        "responsibility": "DSL 语法/语义校验, 承载 LLM 输出 (不执行编译)",
        "components": ["DslGrammarSpec", "DslSerializer", "DslValidator"],
        "traces": ["UAI-FR-DSL-001~004", "UAI-BD-DSL-001~004", "UAI-DD-DSL-005~006"],
        "test_objectives": [
            "DslValidator 区分语法错误与语义错误 (不同错误码)",
            "语法错误用例: 不完整结构/缺失引号/非法关键字",
            "语义错误用例: JOINT 出现在无 SEGMENT 的位置",
            "Validator 不做编译, 仅校验 (UAI-DD-MOD-006 范围)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-051", "name": "DSL 正常解析示例", "category": "happy-path",
             "components": "DslSerializer, DslValidator",
             "pre": "fixture: dsl/valid_simple.dsl",
             "input": "DslValidator::validate(text)",
             "op": "完整校验",
             "expected": "Ok(Ast); source_rule_refs 字段填充",
             "mocks": "无",
             "covers": "UAI-FR-DSL-001~002, UAI-BD-DSL-001~002",
             "trace": "UAI-DD-MOD-006, UAI-DD-DSL-005"},
            {"id": "UAI-UT-CASE-052", "name": "DSL 语法错误: 缺失大括号", "category": "error",
             "components": "DslValidator",
             "pre": "fixture: dsl/syntax_missing_brace.dsl",
             "input": "validate",
             "op": "校验",
             "expected": "Err(DslError::Syntax{line, col, expected: '}'}) (错误码 UAI-ERRC-2002 子类型 syntax)",
             "mocks": "无",
             "covers": "UAI-DD-DSL-006 (语法错误)",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-053", "name": "DSL 语法错误: 非法关键字", "category": "error",
             "components": "DslValidator",
             "pre": "fixture: dsl/syntax_invalid_keyword.dsl",
             "input": "validate",
             "op": "校验",
             "expected": "Err(Syntax{expected: 'PART|JOINT|SEGMENT|STRUCTURE'})",
             "mocks": "无",
             "covers": "UAI-DD-DSL-006",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-054", "name": "DSL 语义错误: JOINT 孤悬", "category": "error",
             "components": "DslValidator",
             "pre": "fixture: dsl/semantic_orphan_joint.dsl (顶层 JOINT 无 PART 容器)",
             "input": "validate",
             "op": "校验",
             "expected": "Err(DslError::Semantic{kind: OrphanJoint, ...}) (与语法错误区分)",
             "mocks": "无",
             "covers": "UAI-DD-DSL-006 (语义错误)",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-055", "name": "DSL 语义错误: PART 缺 ROLE", "category": "error",
             "components": "DslValidator",
             "pre": "fixture: dsl/semantic_part_no_role.dsl",
             "input": "validate",
             "op": "校验",
             "expected": "Err(Semantic{kind: MissingPartRole})",
             "mocks": "无",
             "covers": "UAI-BD-DSL-002 (PART role 必填)",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-056", "name": "DSL 序列化往返一致", "category": "property",
             "components": "DslSerializer",
             "pre": "50 个随机生成 Ast",
             "input": "serialize → parse → compare",
             "op": "属性测试",
             "expected": "Ast 等价 (忽略 source_rule_refs 字段); 无信息丢失",
             "mocks": "无",
             "covers": "UAI-BD-DSL-004",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-057", "name": "DSL 接受所有 joint_type 枚举", "category": "happy-path",
             "components": "DslValidator",
             "pre": "5 个 dsl fixture: rotational, hinge, ball, slider, fixed",
             "input": "validate 每个",
             "op": "校验",
             "expected": "全部 Ok",
             "mocks": "无",
             "covers": "UAI-BD-DSL-003",
             "trace": "UAI-DD-MOD-006, UAI-BD-DSL-003"},
            {"id": "UAI-UT-CASE-058", "name": "DSL 校验不执行编译 (边界)", "category": "contract",
             "components": "DslValidator",
             "pre": "语法/语义有效但 referenced part 不存在的 dsl",
             "input": "validate",
             "op": "校验",
             "expected": "Ok(Ast); reference 解析留待 Compiler, Validator 不报错",
             "mocks": "无",
             "covers": "UAI-FR-DSL-003 (Validator 职责边界)",
             "trace": "UAI-DD-MOD-006, UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-059", "name": "空 DSL 输入处理", "category": "edge",
             "components": "DslValidator",
             "pre": "input = \"\"",
             "input": "validate",
             "op": "校验",
             "expected": "Err(Syntax{expected: 'STRUCTURE'})",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-006"},
            {"id": "UAI-UT-CASE-060", "name": "DSL source_rule_refs 必填 (UAI-DD-DSL-005)", "category": "contract",
             "components": "DslSerializer",
             "pre": "Ast with missing source_rule_refs",
             "input": "serialize",
             "op": "序列化",
             "expected": "Err(ValidationFailure{field: source_rule_refs}); 序列化时强制检查",
             "mocks": "无",
             "covers": "UAI-DD-DSL-005, UAI-FR-GRAM-002 (端到端可解释)",
             "trace": "UAI-DD-MOD-006, UAI-DD-DSL-005"},
        ],
    },
    {
        "id": "UAI-DD-MOD-007",
        "name": "LLM Reasoning Adapter",
        "short": "MOD-007",
        "responsibility": "封装 LLM Provider 调用, 输入 Structural Evidence, 输出 DSL 假设 + 置信度",
        "components": ["EvidenceSummarizer", "PromptComposer", "LlmProviderClient", "DslResponseParser", "HypothesisRanker (初步)"],
        "traces": ["UAI-FR-AI-001~006", "UAI-NFR-EXT-001", "UAI-DD-IF-005", "UAI-DD-SEQ-§5.2"],
        "test_objectives": [
            "EvidenceSummarizer 压缩原始证据为 LLM 友好摘要 (UAI-FR-AI-001)",
            "PromptComposer 使用固定字段模板, 便于版本化与回归",
            "DslResponseParser 解析失败触发降级路径 (UAI-DD-MOD-007-FALLBACK)",
            "Provider 抽象: 切换 mock/real LLM 不修改业务代码",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-061", "name": "EvidenceSummarizer 不含原始几何", "category": "contract",
             "components": "EvidenceSummarizer",
             "pre": "GeometryEvidence 含 curvature_stats/thickness 等 30+ 字段",
             "input": "summarize(evidence)",
             "op": "压缩",
             "expected": "输出含统计摘要字符串, 不含 vertex/face 数组; token 数 < N (建议 < 2000)",
             "mocks": "无",
             "covers": "UAI-FR-AI-001 (严禁原始几何)",
             "trace": "UAI-DD-MOD-007, UAI-FR-AI-001"},
            {"id": "UAI-UT-CASE-062", "name": "PromptComposer 模板固定字段", "category": "contract",
             "components": "PromptComposer",
             "pre": "证据摘要 + SimilarPattern",
             "input": "compose",
             "op": "组装",
             "expected": "prompt 字符串含固定 key: system_role / evidence_summary / similar_patterns / output_schema_spec; 版本号 v{date}",
             "mocks": "无",
             "covers": "UAI-FR-AI-001 (结构化输入)",
             "trace": "UAI-DD-MOD-007"},
            {"id": "UAI-UT-CASE-063", "name": "LlmProviderClient 符合 §8.5 契约", "category": "contract",
             "components": "LlmProviderClient",
             "pre": "Mock LLM 注入 (见 UAI-MOCK-001 Part C.1)",
             "input": "invoke(evidence_summary, timeout_ms=5000)",
             "op": "调用",
             "expected": "调用 Mock 的 invoke; 传参一致; 返回 Result<List<DslCandidate>, LlmError>",
             "mocks": "LlmProvider trait mock",
             "covers": "UAI-NFR-EXT-001, UAI-DD-IF-005",
             "trace": "UAI-DD-MOD-007, UAI-DD-IF-005"},
            {"id": "UAI-UT-CASE-064", "name": "DslResponseParser 正常解析", "category": "happy-path",
             "components": "DslResponseParser",
             "pre": "LLM 返回 JSON: {hypotheses: [{dsl, confidence, rules}]}",
             "input": "parse(json)",
             "op": "解析",
             "expected": "Ok(List<DslCandidate>) 含主+备选 (≥2)",
             "mocks": "无",
             "covers": "UAI-FR-AI-003 (多假设)",
             "trace": "UAI-DD-MOD-007"},
            {"id": "UAI-UT-CASE-065", "name": "DslResponseParser 触发降级 (不可解析)", "category": "error",
             "components": "DslResponseParser, UAI-DD-MOD-007-FALLBACK",
             "pre": "LLM 返回非 JSON / 截断的字符串",
             "input": "parse(invalid_response)",
             "op": "解析失败",
             "expected": "返回 Err(UnparsableDsl); Fallback 路径产出规则驱动假设 (minimum viable dsl)",
             "mocks": "无 (Fallback 由 GrammarRuleEngine 真实生成)",
             "covers": "UAI-ERR-002, UAI-DD-SEQ-§5.2",
             "trace": "UAI-DD-MOD-007, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-UT-CASE-066", "name": "HypothesisRanker 初步排序 (LLM 自报 conf)", "category": "happy-path",
             "components": "HypothesisRanker",
             "pre": "3 个 DslCandidate, self_conf=[0.7, 0.9, 0.5]",
             "input": "rank(candidates)",
             "op": "排序",
             "expected": "输出按 self_conf 降序; rank 字段填充 0, 1, 2",
             "mocks": "无",
             "covers": "UAI-FR-AI-004 (可解释输出含 confidence)",
             "trace": "UAI-DD-MOD-007"},
            {"id": "UAI-UT-CASE-067", "name": "LLM 超时返回 Timeout 错误", "category": "error",
             "components": "LlmProviderClient",
             "pre": "Mock LLM 阻塞 timeout_ms 后返回",
             "input": "invoke(evidence, timeout_ms=200)",
             "op": "调用 + 等待",
             "expected": "Err(LlmError::Timeout) 接近 timeout_ms 时刻返回 (容差 ±50ms)",
             "mocks": "LlmProvider mock 阻塞",
             "covers": "UAI-ERR-002, UAI-DD-SEQ-§5.2",
             "trace": "UAI-DD-MOD-007, UAI-DD-IF-005"},
            {"id": "UAI-UT-CASE-068", "name": "主备选假设数 >= 2 (UAI-FR-AI-003)", "category": "contract",
             "components": "DslResponseParser, HypothesisRanker",
             "pre": "LLM 返回单假设",
             "input": "parse + rank",
             "op": "解析后检查 is_alternative 数量",
             "expected": "若返回 < 2, 触发补充生成至少 1 个备选; 否则在 ProcessingRun.warning 记录",
             "mocks": "无",
             "covers": "UAI-FR-AI-003",
             "trace": "UAI-DD-MOD-007, UAI-FR-AI-003"},
            {"id": "UAI-UT-CASE-069", "name": "Provider 切换 (Mock → Local GPT4All)", "category": "contract",
             "components": "LlmProviderClient",
             "pre": "配置切换 LlmProvider 实现",
             "input": "同一 invoke 调用, 不同 impl",
             "op": "回归调用方代码",
             "expected": "调用方无修改; 输出结构一致",
             "mocks": "两种 LlmProvider impl",
             "covers": "UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001",
             "trace": "UAI-DD-MOD-007"},
            {"id": "UAI-UT-CASE-070", "name": "PromptComposer 不泄露凭据", "category": "security",
             "components": "PromptComposer",
             "pre": "运行环境含 API key env var",
             "input": "compose",
             "op": "检查 prompt 字符串",
             "expected": "prompt 字符串不含 API key / token / 任何凭据",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-002, UAI-DD-NFR-004",
             "trace": "UAI-DD-MOD-007, UAI-NFR-SEC-002"},
        ],
    },
    {
        "id": "UAI-DD-MOD-008",
        "name": "Rig Compiler",
        "short": "MOD-008",
        "responsibility": "确定性编译 DSL → Structural Graph / Articulation Graph / Rig Graph / Skeleton / Constraints / Skinning Regions",
        "components": ["DslToStructuralGraphCompiler", "StructuralToArticulationCompiler",
                       "ArticulationToRigCompiler", "SkeletonExporter", "SkinningRegionEstimator", "ConstraintExporter"],
        "traces": ["UAI-FR-DSL-003~004", "UAI-FR-RIG-001~006", "UAI-BD-FUNC-006", "UAI-BD-FUNC-011"],
        "test_objectives": [
            "四段编译链严格确定性 (相同输入相同输出)",
            "任一子阶段失败返回结构化 CompileError, 不产出部分 Rig",
            "SkeletonExporter 产出符合 §A.2 MVP 子集",
            "SkinningRegionEstimator MVP 简化算法正确性",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-071", "name": "DSL → Structural Graph 编译正确", "category": "happy-path",
             "components": "DslToStructuralGraphCompiler",
             "pre": "fixture: dsl/valid_arm_with_hinge.dsl",
             "input": "compile",
             "op": "调用第一段",
             "expected": "StructuralGraph { nodes, edges }; 节点数 = PART+SEGMENT 数; 边 = PART_OF + SYMMETRIC_WITH",
             "mocks": "无",
             "covers": "UAI-FR-DSL-003, UAI-FR-RIG-001",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-072", "name": "Structural → Articulation 关节映射", "category": "happy-path",
             "components": "StructuralToArticulationCompiler",
             "pre": "StructuralGraph 含 JOINT 类型标注 (rotational/hinge/ball)",
             "input": "compile",
             "op": "关节类型映射",
             "expected": "ArticulationGraph { joints: [{type: Hinge, ...}, {type: Ball, ...}] }; type 一一对应",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001, UAI-BD-DSL-003",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-073", "name": "Articulation → Universal Rig Graph 实例化", "category": "happy-path",
             "components": "ArticulationToRigCompiler",
             "pre": "ArticulationGraph 含 Hinge/Ball/Fixed 三种",
             "input": "compile",
             "op": "原语实例化",
             "expected": "UniversalRigGraph 含对应原语实例; instance_id 唯一; type 字段正确",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-074", "name": "SkeletonExporter 导出 MVP 子集", "category": "happy-path",
             "components": "SkeletonExporter",
             "pre": "UniversalRigGraph 含 Bone/Hinge/Ball Joint",
             "input": "export(rig_graph)",
             "op": "导出",
             "expected": "Skeleton { bones[], joints[] }; MVP 子集: 至少 Bone/Hinge/Ball 覆盖",
             "mocks": "无",
             "covers": "UAI-FR-RIG-003, UAI-REQ-§39",
             "trace": "UAI-DD-MOD-008, UAI-BD-FUNC-011"},
            {"id": "UAI-UT-CASE-075", "name": "编译失败不产出部分 Rig (UAI-FR-DSL-003)", "category": "error",
             "components": "全部 Compiler",
             "pre": "DslValidator 已通过, 但 ArticulationToRigCompiler 注入失败 (例如 ref 无效)",
             "input": "compile",
             "op": "调用链",
             "expected": "Err(CompileError{stage, reason, dsl_fragment_ref}); 不返回 partial_rig",
             "mocks": "无 (内部故障注入)",
             "covers": "UAI-FR-DSL-003 (确定性)",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-076", "name": "编译输出含 source_rule_refs (可追溯)", "category": "contract",
             "components": "全部 Compiler",
             "pre": "任意 dsl with source_rule_refs",
             "input": "compile",
             "op": "完整编译",
             "expected": "RigGraph 每个节点继承 source_rule_refs; 不为空",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-002, UAI-BD-DSL-004",
             "trace": "UAI-DD-MOD-008, UAI-BD-DSL-004"},
            {"id": "UAI-UT-CASE-077", "name": "SkinningRegionEstimator MVP 简化算法", "category": "happy-path",
             "components": "SkinningRegionEstimator",
             "pre": "FIX-001 (含 Skeleton 的人类网格)",
             "input": "estimate(rig_graph, mesh)",
             "op": "区域划分",
             "expected": "SkinningRegion[] 每个 region 关联 joint; 覆盖全部 mesh vertices (无 orphan)",
             "mocks": "无",
             "covers": "UAI-FR-RIG-004 (MVP 简化)",
             "trace": "UAI-DD-MOD-008, UAI-FR-RIG-004"},
            {"id": "UAI-UT-CASE-078", "name": "Skin Weights 归一化", "category": "property",
             "components": "SkinningRegionEstimator",
             "pre": "FIX-001",
             "input": "estimate",
             "op": "属性测试: 对所有顶点",
             "expected": "Σ weight (per vertex) ≈ 1.0 (容差 ±0.01); weight ∈ [0, 1]",
             "mocks": "无",
             "covers": "UAI-FR-RIG-004, UAI-FR-PHY-006 (weight discontinuity)",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-079", "name": "ConstraintExporter 产出 Constraint 描述", "category": "happy-path",
             "components": "ConstraintExporter",
             "pre": "RigGraph 含 Hinge 关节 (有 axis + limits)",
             "input": "export",
             "op": "导出",
             "expected": "Constraint { joint_ref, type, axis, lower_limit, upper_limit }; limits 符合 DSL 标注",
             "mocks": "无",
             "covers": "UAI-FR-RIG-005",
             "trace": "UAI-DD-MOD-008"},
            {"id": "UAI-UT-CASE-080", "name": "黄金主测试: 完整四段编译 (snapshot)", "category": "contract",
             "components": "全部 Compiler",
             "pre": "golden_inputs/standard_human_arm.dae (含 DSL 中间表示)",
             "input": "compile end-to-end",
             "op": "snapshot 比对",
             "expected": "输出与 baseline snapshot 一致 (跨平台字节级一致, 浮点使用 deterministic mode)",
             "mocks": "无",
             "covers": "UAI-FR-DSL-003 (确定性)",
             "trace": "UAI-DD-MOD-008"},
        ],
    },
    {
        "id": "UAI-DD-MOD-009",
        "name": "Physics Validation Coordinator",
        "short": "MOD-009",
        "responsibility": "协调物理引擎执行 Motion Probe / 仿真, 汇总 Validation Report",
        "components": ["MotionProbeGenerator", "PhysicsEngineClient", "ValidationMetricsCollector", "ValidationReportBuilder"],
        "traces": ["UAI-FR-PHY-001~009", "UAI-NFR-EXT-001", "UAI-DD-IF-005", "UAI-DD-DATA-§3.4"],
        "test_objectives": [
            "MotionProbeGenerator 对每个 Joint 生成标准化探测序列",
            "Provider 抽象: 切换 Mock/Real Physics 不修改业务代码",
            "ValidationReport 字段完整, MVP 三项必填 (Penetration/Stretching/Joint Instability)",
            "物理引擎不可用时 validation_skipped=true (UAI-DD-SEQ-§5.2)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-081", "name": "MotionProbeGenerator 每个 Joint 独立探测", "category": "happy-path",
             "components": "MotionProbeGenerator",
             "pre": "RigGraph 含 3 个 Joint",
             "input": "generate(rig_graph, config)",
             "op": "生成探测序列",
             "expected": "MotionProbe 数 >= Joint 数; 每个 Joint 至少 1 个 Probe (轴向旋转 + 位移)",
             "mocks": "无",
             "covers": "UAI-FR-PHY-001",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-082", "name": "PhysicsEngineClient 符合 §8.5 契约", "category": "contract",
             "components": "PhysicsEngineClient",
             "pre": "Mock Physics (见 UAI-MOCK-001 Part C.2)",
             "input": "simulate(rig, motion_probes, timeout_ms=10000)",
             "op": "调用",
             "expected": "调用 Mock simulate; 返回 Result<ValidationMetrics, PhysicsError>",
             "mocks": "PhysicsEngine trait mock",
             "covers": "UAI-NFR-EXT-001, UAI-DD-IF-005",
             "trace": "UAI-DD-MOD-009, UAI-DD-IF-005"},
            {"id": "UAI-UT-CASE-083", "name": "MVP 三项指标必填", "category": "contract",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics 返回完整 ValidationMetrics",
             "input": "build(metrics)",
             "op": "构建",
             "expected": "Report 含 penetration_detected (Bool), stretching_score (Float32), joint_instability_score (Float32); 三项均非 null",
             "mocks": "Mock Physics",
             "covers": "UAI-FR-PHY-002~004, UAI-REQ-§39",
             "trace": "UAI-DD-MOD-009, UAI-REQ-§39"},
            {"id": "UAI-UT-CASE-084", "name": "物理引擎不可用降级 (validation_skipped)", "category": "error",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics 不可用 (返回连接错误, 非 LlmDegraded)",
             "input": "simulate",
             "op": "调用失败处理",
             "expected": "Report.validation_skipped=true, overall_pass=null (非 false!); degraded_mode_flags 含 PhysicsSkipped",
             "mocks": "PhysicsEngine 不可用",
             "covers": "UAI-DD-SEQ-§5.2, UAI-ERR-002",
             "trace": "UAI-DD-MOD-009, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-UT-CASE-085", "name": "Penetration 检出触发 UAI-ERRC-3001", "category": "happy-path",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics preset: penetration=true",
             "input": "build",
             "op": "构建",
             "expected": "Report.penetration_detected=true; 关联错误码 UAI-ERRC-3001; overall_pass=false",
             "mocks": "Mock Physics (preset)",
             "covers": "UAI-FR-PHY-002, UAI-DD-ERRCODE-§9",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-086", "name": "Joint Instability 检出触发 UAI-ERRC-3002", "category": "happy-path",
             "components": "ValidationReportBuilder",
             "pre": "preset: joint_instability_score > 0.7",
             "input": "build",
             "op": "构建",
             "expected": "Report.joint_instability_score > 0.7; 关联错误码 UAI-ERRC-3002",
             "mocks": "Mock Physics (preset)",
             "covers": "UAI-FR-PHY-004, UAI-DD-ERRCODE-§9",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-087", "name": "MVP 范围: V1 项 (volume_loss) 可空", "category": "contract",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics 不返回 V1 字段",
             "input": "build",
             "op": "构建",
             "expected": "Report.volume_loss_score = None (V1); 序列化时字段缺失不报错",
             "mocks": "Mock Physics (MVP 模式)",
             "covers": "UAI-FR-PHY-003 (MVP 仅三项)",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-088", "name": "Provider 切换 (Mock → Real Physics)", "category": "contract",
             "components": "PhysicsEngineClient",
             "pre": "配置切换 Physics 实现",
             "input": "同 simulate, 不同 impl",
             "op": "调用",
             "expected": "调用方无修改; 报告结构一致",
             "mocks": "两种 PhysicsEngine impl",
             "covers": "UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-089", "name": "超时返回 PhysicsError::Timeout", "category": "error",
             "components": "PhysicsEngineClient",
             "pre": "Mock Physics 阻塞 timeout_ms",
             "input": "simulate 设置 timeout=100ms",
             "op": "调用 + 等待",
             "expected": "Err(PhysicsError::Timeout) 接近 timeout; 不挂起",
             "mocks": "Mock Physics 阻塞",
             "covers": "UAI-ERR-002, UAI-DD-IF-005",
             "trace": "UAI-DD-MOD-009"},
            {"id": "UAI-UT-CASE-090", "name": "ValidationReport schema_version 一致", "category": "contract",
             "components": "ValidationReportBuilder",
             "pre": "任意",
             "input": "build",
             "op": "检查 schema_version",
             "expected": "report.schema_version 等于当前 lib 常量; 与其他 Evidence 一致",
             "mocks": "无",
             "covers": "UAI-DATA-003",
             "trace": "UAI-DD-MOD-009, UAI-DD-DATA-§3.4"},
        ],
    },
    {
        "id": "UAI-DD-MOD-010",
        "name": "Confidence & Explanation Service",
        "short": "MOD-010",
        "responsibility": "汇总证据/假设/验证, 产出结构化置信度 + 解释",
        "components": ["EvidenceAggregator", "ConfidenceCalculator", "ExplanationComposer"],
        "traces": ["UAI-FR-CONF-001~003", "UAI-DD-MOD-010-A", "UAI-DD-ALG-003"],
        "test_objectives": [
            "ConfidenceCalculator 按加权公式计算 final_confidence",
            "正负证据区分 (UAI-FR-CONF-002)",
            "降级模式下 (LlmDegraded/PhysicsSkipped) 相应分量降权, 不虚报高置信度",
            "可解释输出含 Alternative + Reason + Validation Result",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-091", "name": "ConfidenceCalculator 加权计算", "category": "happy-path",
             "components": "ConfidenceCalculator",
             "pre": "rule_evidence=0.8, retrieval_sim=0.6, llm_conf=0.7, physics_score=0.9",
             "input": "calculate(weights=[0.3, 0.2, 0.2, 0.3])",
             "op": "计算",
             "expected": "final = 0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78 (容差 ±0.01)",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001, UAI-DD-MOD-010-A",
             "trace": "UAI-DD-MOD-010, UAI-DD-ALG-003"},
            {"id": "UAI-UT-CASE-092", "name": "LlmDegraded 降权 (非置零)", "category": "edge",
             "components": "ConfidenceCalculator",
             "pre": "llm_self_confidence = null (degraded)",
             "input": "calculate",
             "op": "降权逻辑",
             "expected": "llm 分量权重降低 (建议 0.5x); 其他分量归一化; final 仍为有效值",
             "mocks": "无",
             "covers": "UAI-DD-SEQ-§5.2 (LlmDegraded 不虚报)",
             "trace": "UAI-DD-MOD-010, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-UT-CASE-093", "name": "PhysicsSkipped 降权", "category": "edge",
             "components": "ConfidenceCalculator",
             "pre": "validation_skipped=true",
             "input": "calculate",
             "op": "降权",
             "expected": "physics 分量降权 (建议 0.5x); final ∈ [0, 1]",
             "mocks": "无",
             "covers": "UAI-DD-SEQ-§5.2 (PhysicsSkipped 不虚报)",
             "trace": "UAI-DD-MOD-010, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-UT-CASE-094", "name": "正负证据区分 (UAI-FR-CONF-002)", "category": "contract",
             "components": "EvidenceAggregator",
             "pre": "假设 h 含: positive=[rule_evidence, retrieval_match], negative=[no_motion_data, low_symmetry]",
             "input": "aggregate",
             "op": "汇总",
             "expected": "Explanation.positive_evidence 与 .negative_evidence 分别填充, 互不混合",
             "mocks": "无",
             "covers": "UAI-FR-CONF-002",
             "trace": "UAI-DD-MOD-010"},
            {"id": "UAI-UT-CASE-095", "name": "ExplanationComposer 结构化输出", "category": "contract",
             "components": "ExplanationComposer",
             "pre": "含多假设 + 验证报告的输入",
             "input": "compose",
             "op": "生成解释",
             "expected": "Explanation { confidence, positive_evidence, negative_evidence, alternatives_summary, reason, validation_result }",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001 (五要素)",
             "trace": "UAI-DD-MOD-010"},
            {"id": "UAI-UT-CASE-096", "name": "rank_hypotheses 排序稳定", "category": "property",
             "components": "ConfidenceCalculator (与 rank 联动)",
             "pre": "10 个假设, random final_conf ∈ [0, 1]",
             "input": "rank_hypotheses",
             "op": "属性测试",
             "expected": "严格降序; ties 维持原始顺序 (stable sort); rank 字段填充 0..N-1",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001, UAI-DD-ALG-003",
             "trace": "UAI-DD-MOD-010, UAI-DD-ALG-003"},
            {"id": "UAI-UT-CASE-097", "name": "空假设列表安全返回", "category": "edge",
             "components": "EvidenceAggregator",
             "pre": "hypotheses = []",
             "input": "aggregate",
             "op": "调用",
             "expected": "Ok(EmptyExplanation) 不 panic",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-010"},
            {"id": "UAI-UT-CASE-098", "name": "置信度越界保护 [0, 1]", "category": "property",
             "components": "ConfidenceCalculator",
             "pre": "100 组随机输入 (含极端值)",
             "input": "calculate",
             "op": "属性测试",
             "expected": "final_confidence ∈ [0.0, 1.0]; 若 > 1 clamp 至 1; 若 < 0 clamp 至 0",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001 (有效置信度)",
             "trace": "UAI-DD-MOD-010"},
            {"id": "UAI-UT-CASE-099", "name": "Confidence Calibration 离线评估支持 (UAI-FR-CONF-003)", "category": "contract",
             "components": "ConfidenceCalculator",
             "pre": "calibration_dataset (predicted, actual) 100 对",
             "input": "export_calibration_data",
             "op": "导出 calibration 数据",
             "expected": "可计算 ECE / Brier Score; 数据可序列化为 JSON",
             "mocks": "无",
             "covers": "UAI-FR-CONF-003",
             "trace": "UAI-DD-MOD-010, UAI-REQ-OI-02"},
            {"id": "UAI-UT-CASE-100", "name": "多假设竞争: 高规则证据但低 physics 评分", "category": "happy-path",
             "components": "ConfidenceCalculator",
             "pre": "h1: rule=0.9, physics=0.2; h2: rule=0.5, physics=0.95",
             "input": "rank",
             "op": "排序",
             "expected": "当 physics 权重 > rule 权重时, h2 rank 更靠前 (验证权重敏感性)",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001, UAI-DD-ALG-003",
             "trace": "UAI-DD-MOD-010"},
        ],
    },
    {
        "id": "UAI-DD-MOD-011",
        "name": "Human-in-the-loop Correction Service",
        "short": "MOD-011",
        "responsibility": "接收人工修正, 关联原始判断/修正结果/验证分数, 写入 Experience Graph",
        "components": ["CorrectionRequestValidator", "CorrectionSnapshotBuilder", "CorrectionPersister"],
        "traces": ["UAI-FR-HIL-001~005", "UAI-DD-DATA-§3.5"],
        "test_objectives": [
            "CorrectionRecord 含原始快照 (回溯) + 修正结果 + 物理分数 + 标识",
            "修正目标引用校验 (防 orphan record)",
            "用户体验字段 (user_id) 脱敏处理",
            "记录支持多次修正迭代 (不覆盖历史)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-101", "name": "正常修正记录写入", "category": "happy-path",
             "components": "CorrectionRequestValidator, CorrectionPersister",
             "pre": "hypothesis_id 有效 (已存在); corrected_value 合法",
             "input": "submit_correction(req)",
             "op": "写入",
             "expected": "Ok(correction_id); CorrectionRecord 写入 Experience Graph; 字段完整",
             "mocks": "ExperienceGraphStore trait",
             "covers": "UAI-FR-HIL-001",
             "trace": "UAI-DD-MOD-011, UAI-DD-DATA-§3.5"},
            {"id": "UAI-UT-CASE-102", "name": "无效 hypothesis_id 拒绝", "category": "error",
             "components": "CorrectionRequestValidator",
             "pre": "hypothesis_id 不存在",
             "input": "submit_correction",
             "op": "校验",
             "expected": "Err(InvalidTarget{hypothesis_id, reason: 'not found'})",
             "mocks": "ExperienceGraphStore 返回 None",
             "covers": "UAI-FR-HIL-001, UAI-ERR-001",
             "trace": "UAI-DD-MOD-011"},
            {"id": "UAI-UT-CASE-103", "name": "原始 AI 判断快照完整", "category": "contract",
             "components": "CorrectionSnapshotBuilder",
             "pre": "已有 hypothesis 含 dsl/structural_graph/rig_graph/confidence",
             "input": "build_snapshot(hypothesis)",
             "op": "快照构建",
             "expected": "snapshot 含全部 hypothesis 字段; 可独立反序列化 (Pattern Mining 离线消费)",
             "mocks": "无",
             "covers": "UAI-FR-HIL-003, UAI-FR-HIL-004",
             "trace": "UAI-DD-MOD-011, UAI-FR-LEARN-001"},
            {"id": "UAI-UT-CASE-104", "name": "physics_score_at_correction 准确记录", "category": "contract",
             "components": "CorrectionPersister",
             "pre": "修正时刻的 ValidationReport 已存在",
             "input": "submit_correction(req with validation_report_id)",
             "op": "关联写入",
             "expected": "CorrectionRecord.physics_score_at_correction = 该 validation_report 的 overall_score",
             "mocks": "无",
             "covers": "UAI-FR-HIL-003",
             "trace": "UAI-DD-MOD-011, UAI-FR-HIL-003"},
            {"id": "UAI-UT-CASE-105", "name": "修正原因结构化标签 (UAI-FR-HIL-002)", "category": "happy-path",
             "components": "CorrectionPersister",
             "pre": "reason_tags = ['joint_position_wrong']",
             "input": "submit_correction",
             "op": "写入",
             "expected": "Record.reason_tags 包含该标签; reason_text 可选",
             "mocks": "无",
             "covers": "UAI-FR-HIL-002",
             "trace": "UAI-DD-MOD-011"},
            {"id": "UAI-UT-CASE-106", "name": "user_id 脱敏", "category": "security",
             "components": "CorrectionPersister",
             "pre": "corrected_by = 'user@example.com' (邮箱)",
             "input": "submit_correction",
             "op": "写入",
             "expected": "Record.corrected_by 存储为脱敏值 (e.g. hash or 'user_<short_hash>'); 不存明文邮箱",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-002, UAI-DD-DATA-§3.5",
             "trace": "UAI-DD-MOD-011, UAI-NFR-SEC-002"},
            {"id": "UAI-UT-CASE-107", "name": "多次修正迭代 (不覆盖)", "category": "happy-path",
             "components": "CorrectionPersister",
             "pre": "同一 hypothesis_id 已存在 correction_id=1",
             "input": "submit_correction(同 hypothesis_id, 新 corrected_value)",
             "op": "再次写入",
             "expected": "产生新 correction_id=2; 旧 correction_id=1 仍可查询; 不覆盖",
             "mocks": "无",
             "covers": "UAI-FR-HIL-001, UAI-DD-REL-002",
             "trace": "UAI-DD-MOD-011, UAI-DD-REL-§4"},
            {"id": "UAI-UT-CASE-108", "name": "final_accepted 标记", "category": "happy-path",
             "components": "CorrectionPersister",
             "pre": "Artist 提交 final accepted 结果",
             "input": "submit_correction with final_accepted=true",
             "op": "写入",
             "expected": "Record.final_accepted=true; 可被查询为'最终采纳'结果",
             "mocks": "无",
             "covers": "UAI-FR-HIL-001",
             "trace": "UAI-DD-MOD-011"},
            {"id": "UAI-UT-CASE-109", "name": "聚焦不确定区域标记 (UAI-FR-HIL-005)", "category": "contract",
             "components": "CorrectionRequestValidator (输出低置信度假设列表)",
             "pre": "已有 hypotheses, 多个 final_confidence < 0.5",
             "input": "list_low_confidence_hypotheses(threshold=0.5)",
             "op": "查询",
             "expected": "返回低置信度假设列表; 与 UI/CLI 配合供 Artist 优先审查",
             "mocks": "无",
             "covers": "UAI-FR-HIL-005",
             "trace": "UAI-DD-MOD-011, UAI-FR-HIL-005"},
            {"id": "UAI-UT-CASE-110", "name": "Provider 抽象: ExperienceGraphStore 可替换", "category": "contract",
             "components": "CorrectionPersister",
             "pre": "In-memory vs Persistent 两种 impl",
             "input": "同 submit_correction, 不同 impl",
             "op": "调用",
             "expected": "调用方无修改; Record 写入两个不同 store 一致",
             "mocks": "两种 ExperienceGraphStore impl",
             "covers": "UAI-NFR-EXT-001",
             "trace": "UAI-DD-MOD-011"},
        ],
    },
    {
        "id": "UAI-DD-MOD-012",
        "name": "Learning Loop / Pattern Mining Worker",
        "short": "MOD-012",
        "responsibility": "离线/异步从 Experience Graph 挖掘 Pattern/Rule, 回写 Pattern Graph",
        "components": ["ExperienceScanner", "PatternAbstractor", "PatternGraphWriter"],
        "traces": ["UAI-FR-LEARN-001~003", "UAI-FR-GRAPH-003", "UAI-DD-ALG-004"],
        "test_objectives": [
            "ExperienceScanner 增量扫描基于 schema_version + 时间戳",
            "PatternAbstractor 聚类 + 规则归纳, support_count >= MIN_SUPPORT",
            "Pattern 版本管理 (pattern_version 递增)",
            "失败案例保留, 不被静默丢弃 (UAI-FR-LEARN-002)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-111", "name": "ExperienceScanner 增量扫描", "category": "happy-path",
             "components": "ExperienceScanner",
             "pre": "ExperienceGraph 100 条记录, cursor=t",
             "input": "scan(since=t, schema_version=current)",
             "op": "扫描",
             "expected": "仅返回 t 之后且 schema_version 匹配的记录; 不重复扫描",
             "mocks": "ExperienceGraphStore mock",
             "covers": "UAI-FR-LEARN-001, UAI-DATA-003",
             "trace": "UAI-DD-MOD-012"},
            {"id": "UAI-UT-CASE-112", "name": "PatternAbstractor 聚类生成 Pattern", "category": "happy-path",
             "components": "PatternAbstractor",
             "pre": "20 条相似 experience_records (相同 condition_signature)",
             "input": "abstract(records, MIN_SUPPORT=10)",
             "op": "聚类",
             "expected": "产生 1 个 Pattern; support_count=20; condition_signature 稳定",
             "mocks": "无",
             "covers": "UAI-FR-GRAPH-003, UAI-DD-ALG-004",
             "trace": "UAI-DD-MOD-012, UAI-DD-ALG-004"},
            {"id": "UAI-UT-CASE-113", "name": "PatternAbstractor support 不足不生成", "category": "edge",
             "components": "PatternAbstractor",
             "pre": "5 条相似 (MIN_SUPPORT=10)",
             "input": "abstract",
             "op": "聚类",
             "expected": "不生成 Pattern; 返回 Ok(无变化) 或 Err(InsufficientSupport); 不写 Pattern Graph",
             "mocks": "无",
             "covers": "UAI-DD-ALG-004, UAI-FR-GRAPH-003",
             "trace": "UAI-DD-MOD-012"},
            {"id": "UAI-UT-CASE-114", "name": "Pattern 版本递增", "category": "contract",
             "components": "PatternGraphWriter",
             "pre": "已有 Pattern(pattern_id=X, pattern_version=3)",
             "input": "update_pattern(new_cluster)",
             "op": "更新",
             "expected": "新 Pattern: pattern_id=X, pattern_version=4; 旧版本仍可查询 (不覆盖)",
             "mocks": "无",
             "covers": "UAI-FR-LEARN-003, UAI-DATA-003",
             "trace": "UAI-DD-MOD-012, UAI-FR-LEARN-003"},
            {"id": "UAI-UT-CASE-115", "name": "失败案例保留参与挖掘 (UAI-FR-LEARN-002)", "category": "contract",
             "components": "ExperienceScanner, PatternAbstractor",
             "pre": "ExperienceGraph 含 5 条 failed_validation + 5 条 corrected_by_human",
             "input": "scan + abstract",
             "op": "扫描+挖掘",
             "expected": "失败/修正案例被纳入聚类; 产生的 Pattern 体现「失败模式」或「修正模式」",
             "mocks": "无",
             "covers": "UAI-FR-LEARN-002",
             "trace": "UAI-DD-MOD-012, UAI-FR-LEARN-002"},
            {"id": "UAI-UT-CASE-116", "name": "Counterexample 关联", "category": "happy-path",
             "components": "PatternAbstractor",
             "pre": "Pattern A 含 counterexample 1 条 (相同 signature 但结论相反)",
             "input": "abstract",
             "op": "挖掘",
             "expected": "Pattern A.counterexample_refs 含该条引用",
             "mocks": "无",
             "covers": "UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6",
             "trace": "UAI-DD-MOD-012, UAI-DD-DATA-§3.6"},
            {"id": "UAI-UT-CASE-117", "name": "Pattern deprecation 不物理删除", "category": "happy-path",
             "components": "PatternGraphWriter",
             "pre": "Pattern X 已被 update_pattern 替换为 V2",
             "input": "deprecate(X)",
             "op": "弃用",
             "expected": "Pattern X 状态 = Deprecated (而非物理删除); 历史假设仍可追溯到 X",
             "mocks": "无",
             "covers": "UAI-DD-REL-§4, UAI-FR-GRAPH-003",
             "trace": "UAI-DD-MOD-012, UAI-DD-REL-§4"},
            {"id": "UAI-UT-CASE-118", "name": "Pattern 抽象的不变量", "category": "property",
             "components": "PatternAbstractor",
             "pre": "30 组随机 experience_records (含高斯聚类)",
             "input": "abstract",
             "op": "属性测试",
             "expected": "(1) 支持数 ≥ MIN_SUPPORT; (2) confidence ∈ [0, 1]; (3) evidence_refs 非空; (4) support_count 与 evidence_refs 长度一致",
             "mocks": "无",
             "covers": "UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6",
             "trace": "UAI-DD-MOD-012"},
            {"id": "UAI-UT-CASE-119", "name": "Worker 异步执行不阻塞主流程", "category": "contract",
             "components": "全部 (异步执行)",
             "pre": "后台 Worker 进程",
             "input": "start_worker()",
             "op": "启动",
             "expected": "Worker 独立调度 (e.g. tokio::spawn); 不阻塞 ProcessingRun 主流程; 失败仅记录日志",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-002, UAI-BD-FUNC-010",
             "trace": "UAI-DD-MOD-012, UAI-BD-FUNC-010"},
            {"id": "UAI-UT-CASE-120", "name": "数据保留策略 (UAI-DATA-004)", "category": "contract",
             "components": "ExperienceScanner",
             "pre": "ExperienceGraph 大量历史记录",
             "input": "scan with retention_policy",
             "op": "扫描 + 归档",
             "expected": "不主动清理失败案例; 仅在显式 archive 调用下归档",
             "mocks": "无",
             "covers": "UAI-DATA-004",
             "trace": "UAI-DD-MOD-012, UAI-DATA-004"},
        ],
    },
    {
        "id": "UAI-DD-MOD-013",
        "name": "API Gateway / CLI",
        "short": "MOD-013",
        "responsibility": "对外暴露资产提交/结果查询/修正提交接口; CLI 为 MVP 主要交互形态",
        "components": ["RequestRouter", "RequestSchemaValidator", "ResponseSerializer", "CliCommandDispatcher"],
        "traces": ["UAI-API-001~004", "UAI-DD-IF-001~004", "UAI-BD-IF-005", "UAI-NFR-OBS-002"],
        "test_objectives": [
            "RequestSchemaValidator 字段级校验 (对应 §8.1-8.3)",
            "ResponseSerializer 三段式封装 (status/data/error)",
            "CLI 子命令映射正确 (submit/status/result/correct/batch-submit/export)",
            "请求路由到内部模块 1:1 (无业务逻辑)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-121", "name": "CLI submit 子命令映射", "category": "contract",
             "components": "CliCommandDispatcher",
             "pre": "uai submit test.obj --type static_mesh",
             "input": "CLI parse + dispatch",
             "op": "调用 UAI-DD-IF-001",
             "expected": "请求字段: asset_content_ref, asset_type=StaticMesh; 响应 run_id, status=Accepted",
             "mocks": "无 (CLI 调内部模块)",
             "covers": "UAI-API-001, UAI-DD-IF-001",
             "trace": "UAI-DD-MOD-013, UAI-DD-IF-001"},
            {"id": "UAI-UT-CASE-122", "name": "CLI status / result 子命令", "category": "contract",
             "components": "CliCommandDispatcher",
             "pre": "uai status <run_id> / uai result <run_id>",
             "input": "CLI parse + dispatch",
             "op": "调用 UAI-DD-IF-002",
             "expected": "请求: run_id; 响应: status, structural_part_graph, hypotheses 摘要, validation_reports, confidence_data, degraded_mode_flags",
             "mocks": "无",
             "covers": "UAI-API-002, UAI-DD-IF-002",
             "trace": "UAI-DD-MOD-013"},
            {"id": "UAI-UT-CASE-123", "name": "CLI correct 子命令", "category": "contract",
             "components": "CliCommandDispatcher",
             "pre": "uai correct <hypothesis_id> --value <...>",
             "input": "CLI parse + dispatch",
             "op": "调用 UAI-DD-IF-003",
             "expected": "请求: hypothesis_id, corrected_value; 响应: correction_id, accepted",
             "mocks": "无",
             "covers": "UAI-API-003, UAI-DD-IF-003",
             "trace": "UAI-DD-MOD-013"},
            {"id": "UAI-UT-CASE-124", "name": "CLI batch-submit 异步队列", "category": "happy-path",
             "components": "CliCommandDispatcher",
             "pre": "uai batch-submit <dir> 含 10 个 .obj",
             "input": "CLI parse + 异步循环",
             "op": "10 次 UAI-DD-IF-001",
             "expected": "10 个 run_id; 不阻塞; 顺序或并行由实现决定",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-002, UAI-API-004",
             "trace": "UAI-DD-MOD-013, UAI-NFR-PERF-002"},
            {"id": "UAI-UT-CASE-125", "name": "CLI export 子命令", "category": "happy-path",
             "components": "CliCommandDispatcher",
             "pre": "uai export <run_id> --format skeleton",
             "input": "CLI parse + 调用 UAI-BD-FUNC-011 导出",
             "op": "导出",
             "expected": "本地文件: skeleton.fbx (或指定格式); 包含 Universal Rig 子集",
             "mocks": "无",
             "covers": "UAI-FR-RIG-003, UAI-BD-FUNC-011",
             "trace": "UAI-DD-MOD-013, UAI-DD-IF-004"},
            {"id": "UAI-UT-CASE-126", "name": "RequestSchemaValidator 字段级校验", "category": "contract",
             "components": "RequestSchemaValidator",
             "pre": "提交请求缺 asset_type 字段",
             "input": "validate",
             "op": "校验",
             "expected": "Err(ValidationError{field: 'asset_type', reason: 'required'}); 不进入内部模块",
             "mocks": "无",
             "covers": "UAI-API-001, UAI-ERR-001, UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-013, UAI-DD-IF-001"},
            {"id": "UAI-UT-CASE-127", "name": "ResponseSerializer 三段式封装", "category": "contract",
             "components": "ResponseSerializer",
             "pre": "内部模块返回 Result<T, E>",
             "input": "serialize",
             "op": "封装",
             "expected": "Ok 时: {status: Success, data, error: null}; Err 时: {status: Error, data: null, error: {code, message, stage}}",
             "mocks": "无",
             "covers": "UAI-DD-IF-§8.0, UAI-ERR-001",
             "trace": "UAI-DD-MOD-013, UAI-DD-IF-§8.0"},
            {"id": "UAI-UT-CASE-128", "name": "RequestRouter 1:1 路由到内部模块", "category": "contract",
             "components": "RequestRouter",
             "pre": "请求 ID = UAI-API-001 (submit)",
             "input": "route",
             "op": "路由",
             "expected": "路由到 UAI-BD-FUNC-001 (Ingestion); 路由映射表静态可验证",
             "mocks": "无",
             "covers": "UAI-API-001~005, UAI-BD-IF-001~004",
             "trace": "UAI-DD-MOD-013, UAI-BD-IF-§7"},
            {"id": "UAI-UT-CASE-129", "name": "CLI 错误友好提示 (UAI-NFR-OBS-001)", "category": "happy-path",
             "components": "CliCommandDispatcher, ResponseSerializer",
             "pre": "提交不存在的文件",
             "input": "uai submit nonexistent.obj",
             "op": "调用",
             "expected": "stderr 友好错误: 'Error: file not found: nonexistent.obj'; 非 panic / stack trace",
             "mocks": "无",
             "covers": "UAI-NFR-OBS-001, UAI-ERR-003",
             "trace": "UAI-DD-MOD-013"},
            {"id": "UAI-UT-CASE-130", "name": "V1+: API Gateway 网络层 (HTTP/gRPC)", "category": "contract",
             "components": "RequestRouter (V1+ 网络层扩展)",
             "pre": "V1+ 实现: HTTP server (e.g. axum)",
             "input": "POST /v1/assets (JSON)",
             "op": "HTTP 请求",
             "expected": "字段映射与 CLI 一致; 状态码对应 status (200 Success, 400 Rejected, 500 Error)",
             "mocks": "HTTP test client",
             "covers": "UAI-API-001~005 (V1+ 网络化)",
             "trace": "UAI-DD-MOD-013, UAI-BD-NFR-005"},
        ],
    },
]


# ============================================================
# V1+ 扩展
# ============================================================
V1_PLUS_SECTIONS = [
    {
        "id": "UAI-DD-DCC-001~004",
        "name": "DCC 通用集成层 (UAI-DD-DCC-*)",
        "responsibility": "双通道适配主流 3D 软件: 原生脚本通道 (优先) + RPA 通道 (兜底)",
        "components": ["DccSession", "NativeBindingRegistry", "UiAutomationProfileRegistry",
                       "USOPCompiler (DCC 端)", "RpaChannel", "NativeScriptingChannel"],
        "traces": ["UAI-API-005 (DCC 集成预留)", "UAI-DD-§11.5", "OI-06"],
        "test_objectives": [
            "USOP 抽象层与 Provider 接口一致",
            "能力探测优先 Native, 失败时回退 RPA",
            "RPA 默认禁用, 须显式启用",
            "失败/超时计入既有 degraded_mode_flags (DccRpaFallbackUsed/DccRpaOperationFailed)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-131", "name": "USOP 编译为各 DCC 原生脚本", "category": "contract",
             "components": "NativeBindingRegistry",
             "pre": "DCC registry 含 Maya/Blender/Houdini 绑定",
             "input": "compile_usop(usop, target_dcc='Maya')",
             "op": "调用",
             "expected": "返回 Maya MEL/Python 脚本字符串; 不同 DCC 输出不同但语义等价",
             "mocks": "Mock DCC session",
             "covers": "UAI-DD-DCC-002, UAI-DD-DCC-001",
             "trace": "UAI-DD-§11.5.2, UAI-DD-DCC-001"},
            {"id": "UAI-UT-CASE-132", "name": "能力探测: Native 优先", "category": "contract",
             "components": "select_channel",
             "pre": "Maya 在 Native registry 中",
             "input": "select_channel('Maya', 'CreateJoint')",
             "op": "调用",
             "expected": "返回 NativeScriptingChannel; 不调用 RPA",
             "mocks": "Spy on RPA",
             "covers": "UAI-DD-DCC-000 (Native 优先)",
             "trace": "UAI-DD-§11.5.3, UAI-DD-DCC-002"},
            {"id": "UAI-UT-CASE-133", "name": "能力探测: Native 缺失回退 RPA", "category": "happy-path",
             "components": "select_channel",
             "pre": "某老旧 DCC 不在 Native registry, 但在 RPA profile registry",
             "input": "select_channel('LegacyDCC', 'CreateJoint')",
             "op": "调用",
             "expected": "返回 RpaChannel; 标记 DccRpaFallbackUsed",
             "mocks": "无",
             "covers": "UAI-DD-DCC-000, UAI-DD-DCC-002",
             "trace": "UAI-DD-§11.5.3"},
            {"id": "UAI-UT-CASE-134", "name": "RPA 默认禁用", "category": "security",
             "components": "select_channel",
             "pre": "RPA channel 未在 config 中启用",
             "input": "select_channel (尝试 RPA 路径)",
             "op": "调用",
             "expected": "返回 Unsupported(reason: 'rpa_disabled') 或 Err; 不静默激活",
             "mocks": "无",
             "covers": "UAI-DD-DCC-004 (默认禁用)",
             "trace": "UAI-DD-§11.5.5, UAI-DD-DCC-004"},
            {"id": "UAI-UT-CASE-135", "name": "RPA UiAccessibilityLocator 优先于图像匹配", "category": "contract",
             "components": "UiAccessibilityLocator",
             "pre": "DCC 软件有可访问性 API",
             "input": "locate(control_id='Joint_Button')",
             "op": "调用",
             "expected": "优先返回 Accessibility tree 找到的节点; 不调用 ImageFallbackLocator",
             "mocks": "Spy on ImageFallbackLocator",
             "covers": "UAI-DD-DCC-003 (Accessibility 优先)",
             "trace": "UAI-DD-§11.5.4, UAI-DD-DCC-003"},
            {"id": "UAI-UT-CASE-136", "name": "RPA StateVerifier 闭环验证", "category": "happy-path",
             "components": "StateVerifier",
             "pre": "执行 CreateJoint 后",
             "input": "verify_state(expected: joint_created)",
             "op": "调用",
             "expected": "读取场景大纲/属性面板; 匹配到 joint 即 Ok; 否则 Err",
             "mocks": "Mock DCC session state",
             "covers": "UAI-DD-DCC-003 (闭环验证)",
             "trace": "UAI-DD-§11.5.4"},
            {"id": "UAI-UT-CASE-137", "name": "SessionRecorder 记录操作序列", "category": "contract",
             "components": "SessionRecorder",
             "pre": "RPA 执行 N 步操作",
             "input": "execute_and_record",
             "op": "执行 + 记录",
             "expected": "recording 数组含 N 步操作 + 每步验证结果; 可重放 (供失败分析)",
             "mocks": "无",
             "covers": "UAI-DD-DCC-003, UAI-NFR-OBS-002",
             "trace": "UAI-DD-§11.5.4, UAI-NFR-OBS-002"},
            {"id": "UAI-UT-CASE-138", "name": "预演/可回滚检查点", "category": "security",
             "components": "RPA 沙箱 (V1+ 设计方向)",
             "pre": "目标 DCC 支持场景快照",
             "input": "execute_with_checkpoint",
             "op": "执行",
             "expected": "先 snapshot; 失败时 rollback 到 snapshot; 成功时 commit",
             "mocks": "无",
             "covers": "UAI-DD-DCC-004 (可回滚)",
             "trace": "UAI-DD-§11.5.5, UAI-DD-DCC-004"},
            {"id": "UAI-UT-CASE-139", "name": "DCC 错误码 (UAI-ERRC-5001~5003)", "category": "contract",
             "components": "全部",
             "pre": "各错误场景",
             "input": "各错误触发",
             "op": "调用",
             "expected": "5001 原生绑定缺失; 5002 RPA 定位失败; 5003 RPA 状态校验不通过",
             "mocks": "无",
             "covers": "UAI-DD-DCC-§11.5.6, UAI-ERRC-§9",
             "trace": "UAI-DD-§11.5.6"},
            {"id": "UAI-UT-CASE-140", "name": "DCC Provider 独立进程隔离", "category": "security",
             "components": "DCC Runtime",
             "pre": "DCC Provider 进程与 Rust Core 进程分离",
             "input": "IPC 通信",
             "op": "跨进程调用",
             "expected": "通信仅通过序列化数据; 不共享 Rust Core 内存; 进程崩溃不污染 Core",
             "mocks": "无",
             "covers": "UAI-NFR-RUST-003, UAI-DD-DCC-004",
             "trace": "UAI-DD-§11.5.5, UAI-NFR-RUST-003"},
        ],
    },
    {
        "id": "V1-INPUT",
        "name": "新输入类型适配层 (Point Cloud / 3DGS / Video / Mocap, UAI-REQ-附录A.1)",
        "responsibility": "扩展 Ingestion 接受非 Mesh 输入, 通过统一抽象转为内部表示",
        "components": ["PointCloudAdapter", "ThreeDGSAdapter", "VideoAdapter", "MocapAdapter", "InputTypeRouter"],
        "traces": ["UAI-REQ-§13, 附录A.1", "UAI-ERRC-1001 (格式不支持)"],
        "test_objectives": [
            "每种输入类型的 Adapter 独立单元测试",
            "Adapter 输出为统一 InternalMesh 或新 InternalPointCloud / InternalSequence",
            "输入类型与 Adapter 路由 1:1",
            "V1+ 范围覆盖率目标: 0.70/0.60 (初期)",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-141", "name": "PointCloudAdapter 输出统一表示", "category": "happy-path",
             "components": "PointCloudAdapter",
             "pre": "fixture: pointcloud/v1/clean_plant.ply",
             "input": "ingest(file, PointCloud)",
             "op": "解析 + 表面重建",
             "expected": "Ok(InternalPointCloud { points[], normals[], density })",
             "mocks": "无",
             "covers": "UAI-REQ-§13, UAI-REQ-附录A.1",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-142", "name": "VideoAdapter 提取 Motion Evidence", "category": "happy-path",
             "components": "VideoAdapter",
             "pre": "fixture: video/v1/walking_figure.mp4",
             "input": "ingest(file, Video)",
             "op": "逐帧 + 特征点追踪",
             "expected": "Ok(InternalSequence { frames[], motion_vectors[] })",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1, UAI-FR-DEC-007",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-143", "name": "3DGSAdapter 高斯球解析", "category": "happy-path",
             "components": "ThreeDGSAdapter",
             "pre": "fixture: 3dgs/v1/scene.ply",
             "input": "ingest(file, ThreeDGS)",
             "op": "解析高斯参数",
             "expected": "Ok(InternalGaussianSet { gaussians[] })",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1 (Research)",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-144", "name": "MocapAdapter BVH/FBX 解析", "category": "happy-path",
             "components": "MocapAdapter",
             "pre": "fixture: mocap/v1/walk.bvh",
             "input": "ingest(file, Mocap)",
             "op": "骨骼层级 + 帧数据",
             "expected": "Ok(InternalMocap { skeleton_hierarchy, frames[] })",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1 (Research→V1)",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-145", "name": "InputTypeRouter 路由分发", "category": "contract",
             "components": "InputTypeRouter",
             "pre": "type=PointCloud, file=ply",
             "input": "route(file, type)",
             "op": "路由",
             "expected": "调用 PointCloudAdapter; 不调用 MeshParser",
             "mocks": "Spy on adapters",
             "covers": "UAI-REQ-附录A.1 (V1+ 多类型)",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-146", "name": "未知输入类型拒绝", "category": "error",
             "components": "InputTypeRouter",
             "pre": "type=Hologram (虚构)",
             "input": "route",
             "op": "调用",
             "expected": "Err(UnsupportedInputType)",
             "mocks": "无",
             "covers": "UAI-ERRC-1001",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-147", "name": "Adapter 失败不污染其他 Adapter", "category": "error",
             "components": "InputTypeRouter",
             "pre": "PointCloudAdapter 注入失败",
             "input": "route(PC file, PointCloud)",
             "op": "调用",
             "expected": "Err; 不影响其他 Adapter 的注册/路由表",
             "mocks": "无",
             "covers": "UAI-ERR-002",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-148", "name": "VideoAdapter Motion 证据压缩", "category": "contract",
             "components": "VideoAdapter, EvidenceSummarizer",
             "pre": "30s 视频 → 900 帧",
             "input": "ingest + extract_motion_evidence",
             "op": "完整",
             "expected": "motion_evidence 长度 < 100 (摘要后); 原始帧不暴露给 LLM",
             "mocks": "无",
             "covers": "UAI-FR-AI-001 (严禁原始数据)",
             "trace": "UAI-REQ-附录A.1, UAI-FR-AI-001"},
            {"id": "UAI-UT-CASE-149", "name": "Dynamic 3DGS 时序维度", "category": "happy-path",
             "components": "ThreeDGSAdapter",
             "pre": "fixture: 3dgs_dynamic/v1/anim.ply (含时间维)",
             "input": "ingest(file, DynamicThreeDGS)",
             "op": "解析",
             "expected": "Ok(InternalDynamicGaussianSet { gaussians_per_frame[] })",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1 (Research)",
             "trace": "UAI-REQ-附录A.1"},
            {"id": "UAI-UT-CASE-150", "name": "新输入类型覆盖 Ingestion 完整性校验", "category": "contract",
             "components": "各 Adapter",
             "pre": "fixture: 损坏的 PC/Video/3DGS",
             "input": "ingest",
             "op": "校验",
             "expected": "每个 Adapter 调用 IntegrityValidator; Err(IngestError::IntegrityViolation)",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-001",
             "trace": "UAI-DD-MOD-001, UAI-NFR-SEC-001"},
        ],
    },
    {
        "id": "V1-OUTPUT",
        "name": "新输出原语编译器 (Muscle / Tendon / Cable / Soft Structure, UAI-REQ-附录A.2)",
        "responsibility": "扩展 Rig Compiler 产出 Soft 原语, 不止 Bone/Rigid/Hinge/Ball Joint",
        "components": ["MuscleExporter", "TendonExporter", "CableExporter", "SoftStructureExporter", "ProceduralDeformationCompiler"],
        "traces": ["UAI-REQ-§23, 附录A.2", "UAI-FR-RIG-001~006"],
        "test_objectives": [
            "Soft 原语导出字段完整且符合 Universal Rig Graph 表示",
            "导出与已有 Bone/Hinge 等原语并存",
            "可逆性: Universal Rig Graph → 导出 → Universal Rig Graph 语义等价",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-151", "name": "MuscleExporter 产出 Muscle 原语", "category": "happy-path",
             "components": "MuscleExporter",
             "pre": "DSL 含 muscle declaration",
             "input": "export(rig_graph)",
             "op": "导出",
             "expected": "Muscle { origin, insertion, max_force, activation_curve }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001, UAI-REQ-附录A.2",
             "trace": "UAI-REQ-§23, UAI-REQ-附录A.2"},
            {"id": "UAI-UT-CASE-152", "name": "TendonExporter 路线规划", "category": "happy-path",
             "components": "TendonExporter",
             "pre": "DSL 含 tendon 路径",
             "input": "export",
             "op": "导出",
             "expected": "Tendon { path[], anchor_points, friction_coefficient }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-REQ-§23"},
            {"id": "UAI-UT-CASE-153", "name": "CableExporter 多关节柔性", "category": "happy-path",
             "components": "CableExporter",
             "pre": "DSL 含 cable 跨越多 joint",
             "input": "export",
             "op": "导出",
             "expected": "Cable { segments[], stiffness_per_segment, slack }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-REQ-§23"},
            {"id": "UAI-UT-CASE-154", "name": "SoftStructureExporter 弹性体参数", "category": "happy-path",
             "components": "SoftStructureExporter",
             "pre": "DSL 含 soft_body region",
             "input": "export",
             "op": "导出",
             "expected": "SoftStructure { stiffness_matrix, damping, mass_distribution }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-REQ-§23"},
            {"id": "UAI-UT-CASE-155", "name": "ProceduralDeformationCompiler 规则驱动形变", "category": "happy-path",
             "components": "ProceduralDeformationCompiler",
             "pre": "DSL 含 procedural_deform { trigger, fn }",
             "input": "compile",
             "op": "编译",
             "expected": "ProceduralDeform { trigger_condition, deform_function_ref }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-REQ-§23"},
            {"id": "UAI-UT-CASE-156", "name": "RetargetMapping 跨骨架映射", "category": "happy-path",
             "components": "RetargetMappingExporter (V1+ 新增)",
             "pre": "源骨架 + 目标骨架, 已知 joint name mapping",
             "input": "export_retarget(src, tgt)",
             "op": "导出",
             "expected": "RetargetMap { joint_pairs[], rest_pose_delta[] }",
             "mocks": "无",
             "covers": "UAI-FR-RIG-006 (V1/Research)",
             "trace": "UAI-REQ-§23, UAI-FR-RIG-006"},
            {"id": "UAI-UT-CASE-157", "name": "Soft 原语与 Rigid 原语并存", "category": "happy-path",
             "components": "全部 Exporter",
             "pre": "UniversalRigGraph 同时含 Bone 与 Muscle",
             "input": "export",
             "op": "导出",
             "expected": "导出结果含两类原语; 互不覆盖; 总数 = Bone 数 + Muscle 数",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001",
             "trace": "UAI-FR-RIG-001"},
            {"id": "UAI-UT-CASE-158", "name": "导出 → Universal Rig 往返一致", "category": "property",
             "components": "全部 Exporter + Rig Compiler",
             "pre": "50 个随机 rig graph",
             "input": "export → parse_back",
             "op": "属性测试",
             "expected": "语义等价 (节点数/边数/类型一致); 字段顺序无关",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001, UAI-DATA-003",
             "trace": "UAI-FR-RIG-001"},
            {"id": "UAI-UT-CASE-159", "name": "导出格式 (FBX) 中性序列化", "category": "contract",
             "components": "SkeletonExporter (V1+ 扩展)",
             "pre": "FBX SDK 注入 (mock)",
             "input": "export_skeleton(rig, format=FBX)",
             "op": "导出",
             "expected": "FBX 文件含 Skeleton + Skinning; 可被 Maya/Blender 读取",
             "mocks": "FBX SDK mock",
             "covers": "UAI-FR-RIG-003 (V1 完整)",
             "trace": "UAI-REQ-附录A.2"},
            {"id": "UAI-UT-CASE-160", "name": "DCC 导出闭环 (RIG-001 + DCC)", "category": "contract",
             "components": "DCC Runtime + Exporter",
             "pre": "目标 DCC=Blender; 启用 Native 通道",
             "input": "export_via_dcc(rig, dcc='Blender')",
             "op": "调用",
             "expected": "USOP 序列经 Native channel 到达 Blender; 验证后导出; 含 Rigid + Soft",
             "mocks": "Mock DCC session",
             "covers": "UAI-FR-RIG-001 + UAI-DD-DCC-001",
             "trace": "UAI-DD-§11.5 + UAI-FR-RIG-001"},
        ],
    },
    {
        "id": "V1-API",
        "name": "API Gateway 网络层 (UAI-NFR-EXT-001 + UAI-API-001~005 网络化)",
        "responsibility": "对外提供 HTTP/gRPC 接口, 实现 MOD-013 的网络化形态 (CLI 与 API 并存)",
        "components": ["HttpServer (axum/actix)", "GrpcServer (可选)", "ApiAuth", "RateLimiter", "OpenApiSpec"],
        "traces": ["UAI-NFR-EXT-001", "UAI-API-001~005", "UAI-NFR-SEC-001~003"],
        "test_objectives": [
            "请求字段映射与 CLI 一致 (UAI-DD-IF-001~004 复用)",
            "状态码与 status 字段对应",
            "认证/授权/限流策略独立测试",
            "OpenAPI 规范自动生成与人工维护对齐",
        ],
        "cases": [
            {"id": "UAI-UT-CASE-161", "name": "POST /v1/assets 字段映射", "category": "contract",
             "components": "HttpServer",
             "pre": "HTTP request with multipart upload",
             "input": "POST /v1/assets",
             "op": "路由 + 解析",
             "expected": "字段映射到 UAI-DD-IF-001 RequestSchemaValidator; 返回 200 + run_id",
             "mocks": "HTTP test client (axum::TestServer)",
             "covers": "UAI-API-001",
             "trace": "UAI-DD-MOD-013 (V1+), UAI-API-001"},
            {"id": "UAI-UT-CASE-162", "name": "GET /v1/runs/:id 状态码语义", "category": "contract",
             "components": "HttpServer",
             "pre": "run_id 存在/不存在/已完成",
             "input": "GET /v1/runs/{id}",
             "op": "调用",
             "expected": "Accepted: 202; Completed: 200; Failed: 200 (with body); NotFound: 404",
             "mocks": "无",
             "covers": "UAI-API-002, UAI-NFR-OBS-001",
             "trace": "UAI-API-002"},
            {"id": "UAI-UT-CASE-163", "name": "POST /v1/corrections 修正提交", "category": "contract",
             "components": "HttpServer",
             "pre": "有效 correction req",
             "input": "POST /v1/corrections",
             "op": "调用",
             "expected": "200 + correction_id; 401 if unauthenticated",
             "mocks": "无",
             "covers": "UAI-API-003, UAI-NFR-SEC-002",
             "trace": "UAI-API-003"},
            {"id": "UAI-UT-CASE-164", "name": "认证 (JWT) 中间件", "category": "security",
             "components": "ApiAuth",
             "pre": "无 token / 过期 token / 有效 token",
             "input": "GET /v1/runs/{id}",
             "op": "调用",
             "expected": "无: 401; 过期: 401; 有效: 200",
             "mocks": "Mock Auth provider",
             "covers": "UAI-NFR-SEC-002",
             "trace": "UAI-NFR-SEC-002"},
            {"id": "UAI-UT-CASE-165", "name": "限流 (Rate Limit)", "category": "security",
             "components": "RateLimiter",
             "pre": "100 req/s, 持续 5s",
             "input": "GET /v1/runs/{id}",
             "op": "调用",
             "expected": "前 ~100 通过, 之后 429 Too Many Requests",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-002 (运维安全)",
             "trace": "UAI-NFR-SEC-002"},
            {"id": "UAI-UT-CASE-166", "name": "OpenAPI 规范与实现对齐", "category": "contract",
             "components": "OpenApiSpec",
             "pre": "openapi.yaml in repo",
             "input": "auto-validate against running server",
             "op": "测试",
             "expected": "所有 endpoints 严格匹配 spec; 字段类型一致; 错误响应 schema 匹配",
             "mocks": "无",
             "covers": "UAI-NFR-OBS-001 (可观测)",
             "trace": "UAI-NFR-OBS-001"},
            {"id": "UAI-UT-CASE-167", "name": "gRPC 通道 (V1+ 可选) 与 HTTP 字段一致", "category": "contract",
             "components": "GrpcServer",
             "pre": "Proto 定义与 openapi 对齐",
             "input": "gRPC SubmitAsset",
             "op": "调用",
             "expected": "返回字段与 HTTP 路径相同 (语义一致)",
             "mocks": "tonic test client",
             "covers": "UAI-NFR-EXT-001 (协议无关)",
             "trace": "UAI-NFR-EXT-001"},
            {"id": "UAI-UT-CASE-168", "name": "大文件上传分块处理", "category": "edge",
             "components": "HttpServer",
             "pre": "asset > 100MB",
             "input": "multipart upload",
             "op": "调用",
             "expected": "流式处理; 不一次性加载内存; 失败时部分写入回滚",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-001, UAI-NFR-SEC-001",
             "trace": "UAI-NFR-PERF-001"},
            {"id": "UAI-UT-CASE-169", "name": "TLS/HTTPS 强制", "category": "security",
             "components": "HttpServer",
             "pre": "HTTP-only 配置",
             "input": "http://server/...",
             "op": "调用",
             "expected": "生产模式: 重定向到 HTTPS 或拒绝; 测试模式: 允许",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-002",
             "trace": "UAI-NFR-SEC-002"},
            {"id": "UAI-UT-CASE-170", "name": "CORS 策略 (浏览器客户端)", "category": "security",
             "components": "HttpServer",
             "pre": "Origin: 允许/拒绝列表",
             "input": "OPTIONS 预检 + 实际请求",
             "op": "调用",
             "expected": "允许: 200 + CORS 头; 拒绝: 403",
             "mocks": "无",
             "covers": "UAI-NFR-SEC-002 (外部接口安全)",
             "trace": "UAI-NFR-SEC-002"},
        ],
    },
]


# ============================================================
# 追踪矩阵
# ============================================================
TRACE_MATRIX = {
    "purpose": "将 UT-CASE 与需求/基本设计/详细设计追踪, 用于覆盖率审计与孤儿用例检测。",
    "by_requirement": [
        # 关键追踪示例 (非穷举)
        ("UAI-FR-GEO-001~006", "UAI-UT-CASE-011~020"),
        ("UAI-FR-TOP-001~006", "UAI-UT-CASE-021~030 (含 UAI-FR-TOP-006 强约束)"),
        ("UAI-FR-DEC-001~004", "UAI-UT-CASE-031~040"),
        ("UAI-FR-GRAM-001~003", "UAI-UT-CASE-031, 033, 035, 036, 039"),
        ("UAI-FR-DSL-001~004", "UAI-UT-CASE-051~060"),
        ("UAI-FR-GRAPH-001~005", "UAI-UT-CASE-041~050, 111~120"),
        ("UAI-FR-VEC-001~004", "UAI-UT-CASE-041, 045~050"),
        ("UAI-FR-AI-001~006", "UAI-UT-CASE-061~070"),
        ("UAI-FR-PHY-001~009", "UAI-UT-CASE-081~090"),
        ("UAI-FR-RIG-001~006", "UAI-UT-CASE-071~080, 151~160"),
        ("UAI-FR-CONF-001~003", "UAI-UT-CASE-091~100"),
        ("UAI-FR-HIL-001~005", "UAI-UT-CASE-101~110"),
        ("UAI-FR-LEARN-001~003", "UAI-UT-CASE-111~120"),
        ("UAI-NFR-EXT-001", "UAI-UT-CASE-044, 069, 088, 110, 167"),
        ("UAI-NFR-PERF-003", "UAI-UT-CASE-018"),
        ("UAI-NFR-SEC-001", "UAI-UT-CASE-001, 003, 008, 150"),
        ("UAI-NFR-SEC-002", "UAI-UT-CASE-070, 106, 164, 165, 169, 170"),
        ("UAI-NFR-OBS-001~003", "UAI-UT-CASE-129, 166"),
        ("UAI-NFR-RUST-003", "UAI-UT-CASE-140"),
        ("UAI-DATA-001~004", "UAI-UT-CASE-002, 020, 111, 114, 117, 120, 158"),
        ("UAI-API-001~005", "UAI-UT-CASE-121~130, 161~170"),
        ("UAI-ERR-001~003", "UAI-UT-CASE-003, 004, 007, 019, 046, 065, 067, 089, 102, 126, 146, 147"),
        ("UAI-DD-DCC-000~004", "UAI-UT-CASE-131~140"),
    ],
    "by_module": [
        ("UAI-DD-MOD-001", "UAI-UT-CASE-001~010"),
        ("UAI-DD-MOD-002", "UAI-UT-CASE-011~020"),
        ("UAI-DD-MOD-003", "UAI-UT-CASE-021~030"),
        ("UAI-DD-MOD-004", "UAI-UT-CASE-031~040"),
        ("UAI-DD-MOD-005", "UAI-UT-CASE-041~050"),
        ("UAI-DD-MOD-006", "UAI-UT-CASE-051~060"),
        ("UAI-DD-MOD-007", "UAI-UT-CASE-061~070"),
        ("UAI-DD-MOD-008", "UAI-UT-CASE-071~080, 151~160"),
        ("UAI-DD-MOD-009", "UAI-UT-CASE-081~090"),
        ("UAI-DD-MOD-010", "UAI-UT-CASE-091~100"),
        ("UAI-DD-MOD-011", "UAI-UT-CASE-101~110"),
        ("UAI-DD-MOD-012", "UAI-UT-CASE-111~120"),
        ("UAI-DD-MOD-013", "UAI-UT-CASE-121~130, 161~170"),
        ("UAI-DD-DCC-001~004", "UAI-UT-CASE-131~140"),
        ("V1-INPUT (新输入类型)", "UAI-UT-CASE-141~150"),
        ("V1-OUTPUT (新输出原语)", "UAI-UT-CASE-151~160"),
        ("V1-API (网络层)", "UAI-UT-CASE-161~170"),
    ],
}


# ============================================================
# 渲染
# ============================================================
def render_meta_table(rows):
    lines = ["| 项目 | 内容 |", "|---|---|"]
    for k, v in rows:
        lines.append(f"| {k} | {v} |")
    return "\n".join(lines)


def render_module_section(module):
    out = []
    out.append(f"### {module['short']} ({module['id']}) — {module['name']}")
    out.append("")
    out.append(f"**职责**: {module['responsibility']}")
    out.append("")
    out.append(f"**内部组件**: {', '.join(f'`{c}`' for c in module['components'])}")
    out.append("")
    out.append(f"**关联追踪**: {', '.join(module['traces'])}")
    out.append("")
    out.append("**测试目标**:")
    for obj in module["test_objectives"]:
        out.append(f"- {obj}")
    out.append("")
    out.append("**测试用例**:")
    out.append("")
    for case in module["cases"]:
        out.append(f"#### {case['id']}: {case['name']}")
        out.append("")
        out.append(f"| 项目 | 内容 |")
        out.append(f"|---|---|")
        out.append(f"| **类别** | {case['category']} |")
        out.append(f"| **关联组件** | {case['components']} |")
        out.append(f"| **前置条件** | {case['pre']} |")
        out.append(f"| **输入** | {case['input']} |")
        out.append(f"| **操作** | {case['op']} |")
        out.append(f"| **期望输出** | {case['expected']} |")
        out.append(f"| **Mock 策略** | {case['mocks']} |")
        out.append(f"| **覆盖需求** | {case['covers']} |")
        out.append(f"| **关联追踪** | {case['trace']} |")
        out.append("")
    return "\n".join(out)


def render_v1_section(section):
    out = []
    out.append(f"### {section['id']} — {section['name']}")
    out.append("")
    out.append(f"**职责**: {section['responsibility']}")
    out.append("")
    out.append(f"**内部组件**: {', '.join(f'`{c}`' for c in section['components'])}")
    out.append("")
    out.append(f"**关联追踪**: {', '.join(section['traces'])}")
    out.append("")
    out.append("**测试目标**:")
    for obj in section["test_objectives"]:
        out.append(f"- {obj}")
    out.append("")
    out.append("**测试用例**:")
    out.append("")
    for case in section["cases"]:
        out.append(f"#### {case['id']}: {case['name']}")
        out.append("")
        out.append(f"| 项目 | 内容 |")
        out.append(f"|---|---|")
        out.append(f"| **类别** | {case['category']} |")
        out.append(f"| **关联组件** | {case['components']} |")
        out.append(f"| **前置条件** | {case['pre']} |")
        out.append(f"| **输入** | {case['input']} |")
        out.append(f"| **操作** | {case['op']} |")
        out.append(f"| **期望输出** | {case['expected']} |")
        out.append(f"| **Mock 策略** | {case['mocks']} |")
        out.append(f"| **覆盖需求** | {case['covers']} |")
        out.append(f"| **关联追踪** | {case['trace']} |")
        out.append("")
    return "\n".join(out)


def render_strategy_section(s):
    out = []
    out.append(f"### 2.1 总体测试方法")
    out.append("")
    out.append(s["approach"])
    out.append("")
    out.append("### 2.2 测试技术与适用场景")
    out.append("")
    out.append("| 技术 | 适用场景 |")
    out.append("|---|---|")
    for name, desc in s["techniques"]:
        out.append(f"| **{name}** | {desc} |")
    out.append("")
    out.append("### 2.3 Mock 策略")
    out.append("")
    out.append("| 维度 | 方针 |")
    out.append("|---|---|")
    for k, v in s["mock_strategy"].items():
        out.append(f"| **{k}** | {v} |")
    out.append("")
    out.append("### 2.4 覆盖目标")
    out.append("")
    out.append("| 指标 | 目标值 | 备注 |")
    out.append("|---|---|---|")
    for k, v in s["coverage_targets"].items():
        out.append(f"| **{k}** | {v} | — |")
    out.append("")
    out.append("### 2.5 命名约定")
    out.append("")
    out.append(s["naming_convention"])
    out.append("")
    out.append("### 2.6 测试隔离")
    out.append("")
    out.append(s["test_isolation"])
    out.append("")
    out.append("### 2.7 异步处理")
    out.append("")
    out.append(s["async_handling"])
    out.append("")
    return "\n".join(out)


def render_infra_section(s):
    out = ["### 测试设施架构", "", s["test_double_registry"], ""]
    out.append("### 各组件")
    out.append("")
    out.append("| 设施 | 描述 |")
    out.append("|---|---|")
    for k, v in s.items():
        if k == "test_double_registry":
            continue
        if isinstance(v, list):
            v = "; ".join(v)
        out.append(f"| **{k}** | {v} |")
    out.append("")
    return "\n".join(out)


def render_quality_gates(q):
    out = []
    out.append("### 7.1 CI 必过门禁 (Required)")
    out.append("")
    for item in q["ci_required"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.2 CI Nightly (强烈建议)")
    out.append("")
    for item in q["ci_nightly"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.3 发布前门禁 (Pre-release)")
    out.append("")
    for item in q["pre_release"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.4 度量采集")
    out.append("")
    out.append("| 指标 | 用途 |")
    out.append("|---|---|")
    for m in q["metrics_collected"]:
        out.append(f"| `{m}` | 持续观察, 趋势分析 |")
    out.append("")
    return "\n".join(out)


def render_trace_matrix(t):
    out = []
    out.append("### 10.1 按需求追踪")
    out.append("")
    out.append(t["purpose"])
    out.append("")
    out.append("| 需求 ID | 覆盖用例 |")
    out.append("|---|---|")
    for req, cases in t["by_requirement"]:
        out.append(f"| `{req}` | {cases} |")
    out.append("")
    out.append("### 10.2 按模块追踪")
    out.append("")
    out.append("| 模块 | 覆盖用例 |")
    out.append("|---|---|")
    for mod, cases in t["by_module"]:
        out.append(f"| `{mod}` | {cases} |")
    out.append("")
    out.append("### 10.3 覆盖审计方法")
    out.append("")
    out.append("- 每个 PR 须保持 10.1 矩阵行集合不缩减 (即不允许悄悄删除覆盖某需求的用例)")
    out.append("- 每个新需求须有对应 UT-CASE, 由 PR review checklist 检查")
    out.append("- 覆盖率报告应能生成 `requirement_id → covered_cases` 反向索引")
    out.append("")
    return "\n".join(out)


def build_document():
    """按 IPA 共通フレーム2013 单体测试过程 (4.7) 编制文档结构。"""
    parts = []

    # === § 文档头部 (H1 + 元信息) ===
    parts.append(render_doc_header(
        doc_id="UAI-UT-001",
        version=META['version'],
        status=META['status'],
        date=META['date'],
    ))

    # === §0 文档管理信息 (IPA 标准) ===
    parts.append(render_section_zero(
        doc_id="UAI-UT-001",
        version=META['version'],
        upstream_docs=META['upstream_docs'],
        terms=False,  # 本文专业术语在 §3
        author=META['author'],
    ))

    # === §1 目的 ===
    parts.append("## 1. 目的\n")
    parts.append(f"{META['purpose']}")
    parts.append("")
    parts.append("本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「单体测试过程」编制, "
                 "不描述具体测试代码实现, 只定义\"测什么、怎么测、合格标准\"。\n")
    parts.append("---\n")

    # === §2 对象范围 ===
    parts.append(render_scope_section(
        scope_in=META['scope_in'],
        scope_out=META['scope_out'],
        non_goals=META['non_goals'],
    ))

    # === §3 用语定义 ===
    UT_TERMS = [
        {"term": "单体测试 (单体テスト)", "def": "针对单个函数/结构体的隔离测试, 通常为同一 crate 内 #[test] 函数, 不跨模块边界调用真实实现 (外部依赖须 Mock)。"},
        {"term": "Mock / Stub / Spy", "def": "测试替身 (Test Double) 的三种角色: Mock 验证行为, Stub 提供固定返回值, Spy 记录调用历史。"},
        {"term": "Property-based Testing", "def": "基于属性的测试, 自动生成随机输入并验证不变量, 用于算法/数据结构 (如 Region Adjacency 树形不变量) 验证。"},
        {"term": "Snapshot Testing", "def": "对确定性算法输出做快照比对, 适用于 DSL 编译、Bottleneck 评分等纯函数 (浮点须 deterministic mode)。"},
        {"term": "Mutation Testing", "def": "通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。"},
        {"term": "Line / Branch / Path Coverage", "def": "覆盖率三个层级: 行覆盖 (语句执行比例) / 分支覆盖 (if-else 两支均被覆盖) / 路径覆盖 (所有控制流路径)。"},
        {"term": "测试夹具 (Fixture)", "def": "测试数据与初始状态的统称, 含 mesh 文件、Evidence 预置、in-memory store 等。"},
    ]
    parts.append(render_terms_section(UT_TERMS))

    # === §4 前提条件·制约条件 ===
    parts.append(render_assumptions_constraints(
        preconditions=[
            "上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認, 模块边界与接口契约稳定。",
            "Mock Provider 项目 (UAI-MOCK-001) 已实现并提供 §8.5 接口契约的 Mock 实现。",
            "测试资产 (FIX-001~005, 见 UAI-MOCK-001 Part B.4) 已构造并托管。",
            "Rust 工具链 (stable) + cargo-tarpaulin/cargo-mutants/proptest 等测试工具已就绪 (能力方向, 具体 crate 选型见 §8)。",
        ],
        constraints=[
            "本阶段 (PoC) 不引入 GPU 依赖; 几何/拓扑特征计算走 CPU 路径, 性能断言按 CPU 路径设定。",
            "Python 仅在 Mock LLM (MOD-007) 边界使用, 不得承载任何核心领域逻辑 (UAI-NFR-GEN-001~003)。",
            "覆盖率门禁按 ipa_standards.SECTION_STRUCTURES 中定义的 0.85/0.75 目标, 不可下调。",
            "覆盖率工具的 measurement scope 仅限 core domain 层 (lib.rs 起的 domain 子模块), 不含 bin/cli/example。",
        ],
        assumptions=[
            "A-UT-01: 浮点计算可通过 deterministic mode (如 RUSTFLAGS='-C target-feature=+avx2' 锁定, 或数值化输入对比) 实现跨平台字节级一致。",
            "A-UT-02: Property-based 测试生成器在合理时间预算 (PoC 阶段单次不超过 10000 cases) 内可达到足够覆盖。",
        ],
    ))

    # === §5 测试策略 ===
    parts.append("## 5. 测试策略\n")
    parts.append(render_strategy_section(TEST_STRATEGY))
    parts.append("\n---\n")

    # === §6 测试对象与覆盖目标 ===
    parts.append("## 6. 测试对象与覆盖目标\n")
    parts.append("### 6.1 测试对象 (テスト対象)")
    parts.append("")
    parts.append("测试对象为 UAI Rust Core 各模块 (UAI-DD-MOD-001~013) 的内部组件/函数, 以及 V1+ 扩展层。")
    parts.append("具体模块清单见 §10 (模块单元测试) 与 §11 (V1+ 扩展)。")
    parts.append("")
    parts.append("### 6.2 覆盖目标 (完了基准之一)")
    parts.append("")
    parts.append("| 指标 | 目标值 | 备注 |")
    parts.append("|---|---|---|")
    for k, v in TEST_STRATEGY["coverage_targets"].items():
        if k == "note":
            continue
        if isinstance(v, str):
            out_v = v
        elif isinstance(v, (int, float)):
            out_v = str(v)
        else:
            out_v = ", ".join(f"{kk}={vv}" for kk, vv in v.items())
        parts.append(f"| **{k}** | {out_v} | — |")
    parts.append(f"| **note** | {TEST_STRATEGY['coverage_targets'].get('note', '—')} | — |")
    parts.append("")
    parts.append("### 6.3 在测试金字塔中的位置")
    parts.append("")
    parts.append("| 维度 | 单元测试 (本文档) | 集成测试 (UAI-IT-001) | 系统测试 (UAI-ST-001) |")
    parts.append("|---|---|---|---|")
    parts.append("| 测试对象 | 模块内部函数/结构体 | 模块间接口 + 数据流 | 端到端 CLI/API 链路 |")
    parts.append("| Mock 范围 | 外部 Provider + 跨模块依赖 | 跨模块真实调用, Mock 仅外部 | 全部真实 (含真实 Provider 可选) |")
    parts.append("| 覆盖率目标 | 语句 0.85 / 分支 0.75 (核心) | 接口契约 100% 覆盖 | 验收标准 AC-01~08 全覆盖 |")
    parts.append("| 执行速度 | < 5 min (fast mode) | < 30 min | 小时级 |")
    parts.append("| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |")
    parts.append("\n---\n")

    # === §7 测试技法 ===
    parts.append("## 7. 测试技法\n")
    parts.append("| 技术 | 适用场景 |")
    parts.append("|---|---|")
    for name, desc in TEST_STRATEGY["techniques"]:
        parts.append(f"| **{name}** | {desc} |")
    parts.append("\n---\n")

    # === §8 测试环境 ===
    parts.append("## 8. 测试环境\n")
    parts.append(render_infra_section(TEST_INFRA))
    parts.append("\n---\n")

    # === §9 测试数据 ===
    parts.append("## 9. 测试数据\n")
    parts.append("| 类别 | 来源 | 存储 |")
    parts.append("|---|---|---|")
    parts.append("| 标准测试资产 (FIX-001~005) | UAI-MOCK-001 Part B.4 | `tests/fixtures/` (LFS 或 git) |")
    parts.append("| 边界用例资产 | 手工构造 | `tests/fixtures/edge_cases/` |")
    parts.append("| 反例资产 (Bottleneck≠Joint) | 手工构造 + 标注 | `tests/fixtures/counterexamples/` |")
    parts.append("| V1+ 输入类型资产 | 第三方公开数据集 + 手工构造 | `tests/fixtures/v1/<type>/` |")
    parts.append("| Golden 输入 (编译算法) | 手工构造 | `tests/fixtures/golden_inputs/` |")
    parts.append("")
    parts.append("**fixtures.toml 规范** (每个资产元数据):")
    parts.append("```toml")
    parts.append("[FIX-001]")
    parts.append("category = \"humanoid\"")
    parts.append("is_counterexample = false")
    parts.append("expected_qualitative = \"high_confidence_skeleton\"")
    parts.append("size = \"medium\"")
    parts.append("source = \"synthetic\"")
    parts.append("license = \"internal\"")
    parts.append("```")
    parts.append("\n---\n")

    # === §10 测试用例 (模块单体) ===
    parts.append("## 10. 测试用例 (模块单体)\n")
    parts.append("本节针对 UAI-DD-001 §2 定义的 13 个核心模块逐一定义单元测试设计。每个模块独立一节, 含测试目标、组件覆盖、用例清单。")
    parts.append("")
    parts.append("**总用例数**: 130 条 (13 模块 × 平均 10 条), 编号 UAI-UT-CASE-001~130。")
    parts.append("")
    for m in MODULES:
        parts.append(render_module_section(m))
        parts.append("\n---\n")

    # === §11 测试用例 (V1+ 扩展) ===
    parts.append("## 11. 测试用例 (V1+ 扩展)\n")
    parts.append("V1+ 范围扩展点 (DCC 集成层、新输入类型、新输出原语、API 网络层) 的单元测试设计, 编号 UAI-UT-CASE-131~170。")
    parts.append("")
    for s in V1_PLUS_SECTIONS:
        parts.append(render_v1_section(s))
        parts.append("\n---\n")

    # === §12 完了基准 ===
    parts.append("## 12. 完了基准 (Acceptance Criteria)\n")
    parts.append(render_quality_gates(QUALITY_GATES))
    parts.append("\n---\n")

    # === §13 CI/CD 集成 ===
    parts.append("## 13. CI/CD 集成\n")
    parts.append("| 触发点 | 执行的测试 | 失败处理 |")
    parts.append("|---|---|---|")
    parts.append("| PR 推送 | fast unit tests + coverage 报告 | 阻止 merge |")
    parts.append("| 合并到 main | full unit tests (含 slow) | 邮件告警 |")
    parts.append("| 每日 02:00 | mutation testing on core + property tests 10000 cases | 周报汇总 |")
    parts.append("| 发布 tag | full + mutation + doc tests + benchmark | 阻止发布 |")
    parts.append("")
    parts.append("CI 配置示例 (`.github/workflows/unit.yml`):")
    parts.append("```yaml")
    parts.append("on: [push, pull_request]")
    parts.append("jobs:")
    parts.append("  unit:")
    parts.append("    runs-on: ubuntu-latest")
    parts.append("    steps:")
    parts.append("      - uses: actions/checkout@v4")
    parts.append("      - run: rustup default stable")
    parts.append("      - run: cargo build --all-targets")
    parts.append("      - run: cargo clippy --all-targets -- -D warnings")
    parts.append("      - run: cargo test --lib --bins --features=test-fast")
    parts.append("      - run: cargo tarpaulin --out lcov --output-dir coverage")
    parts.append("      - uses: codecov/codecov-action@v3")
    parts.append("```")
    parts.append("\n---\n")

    # === §14 需求追踪矩阵 ===
    parts.append("## 14. 需求追踪矩阵\n")
    parts.append(render_trace_matrix(TRACE_MATRIX))
    parts.append("---\n")

    # === §15 自评 ===
    parts.append("## 15. 自评 (Self-Review)\n")
    parts.append("| 检查项 | 状态 | 说明 |")
    parts.append("|---|---|---|")
    parts.append("| 13 个核心模块均覆盖 | ✅ | §10 共 130 用例 |")
    parts.append("| V1+ 扩展层均覆盖 (DCC/新输入/新输出/API) | ✅ | §11 共 40 用例 |")
    parts.append("| V1+ 范围超出当前设计文档部分已标注 (OI-06 等) | ✅ | 见 DCC/新类型相关追踪 |")
    parts.append("| 覆盖率目标可客观度量 | ✅ | cargo-tarpaulin/lcov, 数值化 |")
    parts.append("| Mock 策略符合 Provider 抽象 | ✅ | §5.3 + UAI-NFR-EXT-001 |")
    parts.append("| 反例用例 (Bottleneck≠Joint) 已覆盖 | ✅ | UAI-UT-CASE-021~023 |")
    parts.append("| 用例 ID 唯一且可追踪 | ✅ | 170 条连续编号, 14.1/14.2 双向 |")
    parts.append("| 与 PoC 退出准则关联 | ✅ | UAI-POC-EXIT-007 (单测独立性) 由 §5.6/§8 保障 |")
    parts.append("| 是否越界进入集成/系统测试设计 | ✅ 未越界 | 本文档仅定义模块内测试, 跨模块/端到端见 IT/ST |")
    parts.append("| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§15 顺序对齐单体测试过程 (4.7) 标准结构 |")
    parts.append("")
    parts.append("**遗留缺口与改进项**:")
    parts.append("- 170 条用例为设计基线, 实际工程化时按 PoC WBS-1~15 顺序逐步落地")
    parts.append("- V1+ 范围 (DCC/新输入类型) 的用例在 PoC 阶段不强制, 但用例设计作为后续路线图")
    parts.append("- Mutation testing 阈值 (0.70) 需基于 PoC 实测调整")
    parts.append("- THRESHOLD_CONTINUE / MIN_SUPPORT 等参数化测试用例在 PoC 阶段通过基准数据校准\n")
    parts.append("---\n")

    # 结尾
    parts.append("*本文档为单体测试设计阶段产出, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) 单体测试过程编制; "
                 "具体测试代码实现由 Rust Core 工程师按本文档与 WBS 排期执行。集成测试见 UAI-IT-001, 系统测试见 UAI-ST-001。*\n")

    return "\n".join(parts)


def main():
    if hasattr(sys.stdout, "reconfigure"):
        try:
            sys.stdout.reconfigure(encoding="utf-8")
        except Exception:
            pass
    content = build_document()
    OUTPUT.write_text(content, encoding="utf-8")
    print(f"  ✓ {OUTPUT.name}  ({len(content):,} bytes, {content.count(chr(10))} lines)")


if __name__ == "__main__":
    main()
