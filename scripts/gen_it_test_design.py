#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
UAI-IT-001 集成测试设计书生成器 (IPA 共通フレーム2013 準拠)。

依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之「結合テストプロセス」 (4.7) 编制。
设计原则:
- 关注模块间接口 + 数据流 (不重复模块内单元测试)
- 集成点 (Integration Point) 为核心组织单元
- 测试外部 Provider 通过 Mock 替代 (UT-001 已验证 Mock 自身契约)
- 用例 ID: UAI-IT-CASE-NNN, 跨集成点连续编号
- 章节结构严格遵循 ipa_standards.SECTION_STRUCTURES["UAI-IT-001"]
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ipa_standards import (
    DOC_IDENTITIES, SECTION_STRUCTURES,
    render_doc_header, render_section_zero, render_scope_section,
    render_assumptions_constraints, render_terms_section,
)

OUTPUT = Path(r"D:\Rigin\docs\UAI-Integration-Test-Design.md")


META = {
    "title": "Universal Articulation Intelligence — 集成测试设计书",
    "id": "UAI-IT-001",
    "version": "v0.1 (Draft)",
    "status": "测试设计阶段（Integration Test Design）— 定义模块间接口契约测试、跨模块数据流测试、Provider 集成测试、错误传播测试与端到端链路集成测试",
    "date": "2026-08-19",
    "author": "AI Research / Architecture (assisted)",
    "doc_standard": "参照日本 IPA 共通フレーム2013（SLCP-JCF2013）之「結合テスト設計プロセス」惯例编制，覆盖模块间接口（I/F）テスト、機能間連携テスト、API 契約テスト 等典型集成测试范畴",
    "upstream_docs": [
        ("UAI-REQ-001", "需求定义书 v0.3", "上游依据（需求 ID）"),
        ("UAI-BD-001", "基本设计书 v0.3", "上游依据（模块划分/§7 接口/§8 处理流程）"),
        ("UAI-DD-001", "详细设计书 v0.3", "上游依据（§2 模块内部/§3 数据结构/§4 关系/§5 时序/§6 DSL/§7 算法/§8 接口/§9 错误码/§11.5 DCC）"),
        ("UAI-UT-001", "单元测试设计书 v0.1", "横向依据（UT 验证模块内部, IT 验证跨模块）"),
        ("UAI-MOCK-001", "Mock 测试项目设计书 v0.1", "依据（Mock Provider 行为契约）"),
        ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联（§5 EXIT-008 Provider 切换架构验证）"),
    ],
    "scope": "V1+ 全范围",
    "purpose": "为 UAI Rust Core 模块间接口、跨模块数据流、Provider 集成、知识库集成、错误传播、端到端链路（不含完整 E2E）定义集成测试设计基线。集成测试位于单元测试（UAI-UT-001）与系统测试（UAI-ST-001）之间，关注\"模块协作\"而非\"模块内部\"或\"完整业务场景\"。",
    "non_goals": [
        "不重复单元测试范畴（模块内函数/结构体测试，见 UAI-UT-001）",
        "不覆盖端到端 CLI/API 全链路业务场景（见 UAI-ST-001）",
        "不锁定集成测试框架（test-harness / integration-test crate / 自建 harness，能力方向）",
        "不包含性能压测（见 UAI-ST-001）",
    ],
    "scope_in": [
        "13 个核心模块的相邻两两集成测试（UAI-DD-MOD-001↔002/003, 002↔004, 003↔004, 004↔005, 005↔007, 007↔008, 008↔009, 009↔010, 010↔013, 等）",
        "Provider 集成（LLM/Physics/Vector/Graph/DCC）的契约切换与一致性测试",
        "跨模块数据结构传递（GeometryEvidence → TopologyEvidence → RegionGraph → PartGraph → ArticulationHypothesis → RigHypothesis → ValidationReport → ConfidenceData → CLI Response）",
        "降级路径跨模块传播（LlmDegraded/PhysicsSkipped 在下游模块如何被识别和降权）",
        "Knowledge Graph 集成（Instance/Experience/Pattern Graph 的写入与查询）",
        "端到端链路集成（CLI submit → result，模块 1-10 串联，但仅模块交互层面，不涉及真实业务场景）",
        "DCC 集成层（V1+）",
        "V1+ 新输入类型 + 新输出原语集成（Point Cloud/3DGS/Video/Mocap + Muscle/Tendon/Cable/Soft）",
    ],
    "scope_out": [
        "单元测试（见 UAI-UT-001）",
        "端到端业务场景与验收测试（见 UAI-ST-001）",
        "性能/负载/稳定性压测（见 UAI-ST-001）",
        "安全渗透测试（见 UAI-ST-001）",
    ],
    "audience": [
        "Rust Core 工程师（最直接读者）",
        "架构师（接口契约评审）",
        "QA 工程师（集成测试设计与执行）",
    ],
}


# ============================================================
# 集成测试策略
# ============================================================
TEST_STRATEGY = {
    "approach": "以集成点 (Integration Point) 为单位组织, 每个集成点定义测试目标、数据契约、Mock 策略、用例清单。Mock 仅用于跨集成点边界的外部 Provider 与基础设施（DB/文件系统/网络），模块间调用为真实集成。",
    "techniques": [
        ("接口契约测试 (Contract)", "对模块间数据契约（GeometryEvidence/RigHypothesis/ValidationReport 等）做 schema 验证, 确认上下游对字段语义理解一致"),
        ("数据流追踪 (Data Flow)", "对跨模块传递的关键对象, 在源/中/汇三处断言 schema_version/字段非空/引用有效"),
        ("集成覆盖率 (Integration Coverage)", "对每个集成点构造\"调用对\"覆盖率指标: 调用次数 / 错误传播路径数 / 降级路径命中数"),
        ("降级路径传播 (Degraded Path)", "LlmDegraded/PhysicsSkipped 等降级标志在下游模块须被正确识别, 不虚报高置信度"),
        ("Provider 切换集成 (Provider Swap)", "同集成点切换 Mock/Real Provider, 调用方代码无修改"),
        ("状态机跨模块 (Cross-Module State)", "ProcessingRun 状态机在多模块串联下的状态转移正确性"),
        ("错误传播 (Error Propagation)", "模块内错误须被下游正确接收并转化为合适的错误码 (UAI-ERRC-*) 与 ProcessingRun.degraded_mode_flags"),
        ("一致性 (Consistency)", "相同输入在端到端集成下产出与单模块单元测试组合一致的最终结果"),
    ],
    "mock_strategy": {
        "philosophy": "集成测试的核心是验证\"模块协作\", 因此 Mock 仅出现在集成点的外部边界; 模块间调用必须真实运行。",
        "mock_layers": [
            "Provider 层 (LLM/Physics/Vector/Graph/DCC) — 见 UAI-MOCK-001",
            "基础设施层 (File System / Clock / Random) — 使用 in-memory / injected 实现",
            "外部服务 (HTTP/gRPC) — 使用 wiremock 或 in-process server",
        ],
        "fixture": "复用 UAI-MOCK-001 Part B.4 测试资产 (FIX-001~005); 集成测试额外准备\"集成链路 fixture\"(完整几何+拓扑证据上下文)",
        "determinism": "时间、随机数、并发调度通过注入控制; LLM 输出预置 (UAI-MOCK-001 Part C.1 三模式)",
        "isolation": "每个集成测试用例使用独立 fixture 实例, 避免跨用例污染 (e.g. 经验图/Pattern 图的读写)",
    },
    "coverage_targets": {
        "interface_coverage": "每个模块间接口契约 (UAI-DD-IF-001~005, UAI-DD-REL-001~006) 100% 覆盖",
        "data_flow_coverage": "每个跨模块数据结构在至少 2 个集成点被验证",
        "degraded_path_coverage": "每个降级路径 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed) 在 2 个以上集成点被验证",
        "integration_call_coverage": "相邻模块对的真实调用 100% 覆盖 (不允许空跑/跳过)",
        "performance_integration": "主链路 (submit → result) 集成测试单次 < 5s (PoC); 端到端场景 < 60s (含 mock 物理仿真)",
    },
    "naming_convention": "测试函数命名: `it_<from_module>_to_<to_module>_<scenario>_<expected>`, 例如 `it_ingest_to_geometry_clean_mesh_extracts_curvature_in_range`",
    "test_isolation": "每个集成测试用例初始化独立 in-memory store (Instance/Experience/Pattern Graph), 测试结束后清理; 跨测试不允许共享真实文件系统状态",
    "async_handling": "使用 #[tokio::test]; 跨模块异步调用通过 tokio::join! 或顺序 await 显式编排, 验证执行顺序",
}


# ============================================================
# 测试设施
# ============================================================
TEST_INFRA = {
    "test_harness_dir": "建立 `tests/integration/` 目录, 与单元测试隔离; 集成测试入口 `tests/integration/main.rs` (Rust) 或对应 `#[test]` 注解的 integration 目录。",
    "in_memory_stores": "InstanceGraphStore / ExperienceGraphStore / PatternGraphStore 的 in-memory 实现, 与生产接口一致 (UAI-NFR-EXT-001); 集成测试使用 in-memory, 生产使用 persistent。",
    "integration_fixtures": "除 UAI-MOCK-001 的 FIX-001~005 外, 集成测试需要: 完整证据上下文 fixture (含已计算 Geometry/Topology Evidence 的中间态); 多假设 fixture (主+备选)。",
    "provider_mock_advanced": "Provider Mock 行为可编排: 预设调用次数、超时注入、分支条件触发 (如\"第 3 次调用返回 Timeout\")。",
    "schema_validator": "对每个跨模块数据对象, 使用 JSON Schema 或 Rust type-level 反射做 schema 校验; 在集成测试中作为独立 assertion。",
    "call_tracer": "使用 trait spy 记录模块间调用序列; 验证调用顺序与参数 (e.g. Vector 必在 Graph 之前调用, UAI-BD-FLOW-001)。",
    "parallel_test_isolation": "并行执行时通过 cargo test --test-threads=N 控制, 避免共享资源竞争; 各集成测试使用独立 in-memory store 实例",
    "fixture_reuse": "复用 UAI-MOCK-001 Part B.4 的所有 fixture; 集成测试在 FIX-001~005 上构造完整链路, 验证端到端行为符合 Mock 项目设计",
}


# ============================================================
# 度量与门禁
# ============================================================
QUALITY_GATES = {
    "ci_required": [
        "编译通过 (cargo build --tests --all-features)",
        "静态分析 (cargo clippy --tests -- -D warnings)",
        "集成测试 fast mode (cargo test --test integration --features=test-fast)",
        "接口契约 100% 通过 (每个 UAI-DD-IF-* 与 UAI-DD-REL-* 至少 1 个集成用例覆盖)",
        "降级路径用例全部通过 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed)",
    ],
    "ci_nightly": [
        "full 集成测试 (含 V1+ 集成)",
        "跨模块数据流快照测试 (data structure 字段级稳定)",
        "Provider 切换回归 (Mock↔Real 行为等价性)",
    ],
    "pre_release": [
        "集成覆盖率审计 (集成点 100% 覆盖, 无 un-traced 集成点)",
        "Mock 切换 Real Provider dry-run (架构验证 UAI-POC-EXIT-008)",
        "ProcessingRun 状态机跨模块转移审计",
    ],
    "metrics_collected": [
        "integration_coverage (集成点 100% 检查)",
        "data_structure_field_coverage (跨模块对象字段在源/中/汇 100% 覆盖)",
        "degraded_path_hit_count (降级路径实际命中数)",
        "provider_swap_success_rate (Mock↔Real 切换成功率)",
        "integration_test_execution_time (mean / p95)",
    ],
}


# ============================================================
# 集成点定义
# ============================================================
# 每个集成点: from_module, to_module, contract, data_objects, traces, cases

INTEGRATION_POINTS = [
    # ============================================================
    # IP-01: Ingestion -> Geometry
    # ============================================================
    {
        "id": "IP-01",
        "name": "Ingestion → Geometry Feature Engine",
        "from": "UAI-DD-MOD-001",
        "to": "UAI-DD-MOD-002",
        "interface": "InternalMesh (出) → GeometryEvidence (入)",
        "contract_ref": "UAI-DD-IF-001, UAI-DD-DATA-§3.1, §3.2",
        "traces": ["UAI-FR-GEO-001~006", "UAI-BD-FUNC-001", "UAI-SEQ-§5.1"],
        "objectives": [
            "Ingestion 输出的 InternalMesh 能被 Geometry Engine 正确消费",
            "vertices/faces/normals/uvs 字段在跨模块传递中无丢失",
            "schema_version 跨模块一致 (UAI-DATA-003)",
            "GeometryEvidence 中 region_id 引用回 InternalMesh 的 region 划分",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-001", "name": "InternalMesh 字段无损传递", "category": "contract",
             "components": "ingest_output, geometry_input",
             "pre": "FIX-001 OBJ 文件",
             "input": "ingest → extract_geometry 完整链路",
             "op": "调用",
             "expected": "InternalMesh.vertices 数 = extract_geometry 输入区域顶点数总和; 字段无丢失; schema_version 一致",
             "mocks": "无 (跨模块真实调用)",
             "covers": "UAI-FR-GEO-001~006, UAI-DATA-003",
             "trace": "IP-01, UAI-BD-FLOW-001"},
            {"id": "UAI-IT-CASE-002", "name": "Region 划分与 Geometry Evidence 引用一致", "category": "contract",
             "components": "RegionSet (出 Ingestion/入 Geometry)",
             "pre": "FIX-001 (含 5 region 划分)",
             "input": "完整 ingest+geometry 链路",
             "op": "调用",
             "expected": "GeometryEvidence.region_id 与 Ingestion 输出的 region_set 元素 1:1 对应; 引用有效",
             "mocks": "无",
             "covers": "UAI-FR-GEO-001, UAI-DD-REL-001",
             "trace": "IP-01"},
            {"id": "UAI-IT-CASE-003", "name": "Mesh 退化不阻断 Geometry 完整 Evidence 产出", "category": "error",
             "components": "IntegrityValidator (注入警告), Geometry Engine",
             "pre": "FIX-001 + 注入 warnings (degenerate_triangle_count=4)",
             "input": "ingest (有警告但通过) → extract_geometry",
             "op": "调用",
             "expected": "Geometry Evidence 仍产出; warnings 在 ProcessingRun.stage_timeline 记录",
             "mocks": "无",
             "covers": "UAI-ERR-002, UAI-NFR-OBS-002",
             "trace": "IP-01, UAI-BD-FUNC-013"},
            {"id": "UAI-IT-CASE-004", "name": "Ingestion Reject 后 Geometry 不被调用", "category": "error",
             "components": "Ingestion, Geometry Engine (spy)",
             "pre": "故意非流形超阈值 fixture",
             "input": "ingest → 预期 reject",
             "op": "调用 + 验证 spy",
             "expected": "Ingestion 返回 Err; Geometry Engine 完全未被调用 (spy 计数 = 0)",
             "mocks": "Spy on Geometry Engine",
             "covers": "UAI-ERR-001, UAI-BD-FLOW-001",
             "trace": "IP-01, UAI-BD-ERR-001"},
            {"id": "UAI-IT-CASE-005", "name": "Geometry 调用模式 (并行 vs 串行)", "category": "performance",
             "components": "Geometry Engine (UAI-DD-NFR-001 并行)",
             "pre": "FIX-001 (multi-region mesh)",
             "input": "extract_geometry 并行 vs 串行调用",
             "op": "对比两次输出",
             "expected": "Map<RegionId, Evidence> 在忽略浮点末位误差后等价; 并行调用相对串行不改变输出",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-003",
             "trace": "IP-01, UAI-DD-NFR-001"},
            {"id": "UAI-IT-CASE-006", "name": "V1+ 新输入 (Point Cloud) → Geometry 适配", "category": "v1+",
             "components": "PointCloudAdapter, Geometry Engine",
             "pre": "fixture: pointcloud/v1/clean_plant.ply",
             "input": "ingest(PC) → extract_geometry",
             "op": "调用",
             "expected": "PC 重建为 mesh 后 Geometry Evidence 正常产出; warnings 含 'pc_to_mesh_reconstruction'",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1 (V1+)",
             "trace": "IP-01 (V1+)"},
            {"id": "UAI-IT-CASE-007", "name": "Geometry 失败不阻断 Ingestion 已 Accepted 状态", "category": "error",
             "components": "Geometry Engine (注入 Err), Ingestion 状态保留",
             "pre": "FIX-001 + Geometry 注入内部异常",
             "input": "完整链路",
             "op": "调用",
             "expected": "ProcessingRun.status = PartiallyCompleted; stage_timeline[stage=2] 含 warning + evidence_incomplete=true",
             "mocks": "无 (内部故障注入)",
             "covers": "UAI-ERR-002, UAI-NFR-OBS-002",
             "trace": "IP-01, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-IT-CASE-008", "name": "Ingestion 元数据 (版本/来源) 透传到 Geometry Evidence", "category": "contract",
             "components": "Ingestion 元数据 → ProcessingRun.asset_ref",
             "pre": "FIX-001 with custom asset_ref = 'test_asset_v1'",
             "input": "完整链路",
             "op": "调用",
             "expected": "Geometry Evidence 可通过 region_id.asset_ref 追溯到原始资产",
             "mocks": "无",
             "covers": "UAI-NFR-OBS-002, UAI-DATA-003",
             "trace": "IP-01, UAI-NFR-OBS-002"},
        ],
    },

    # ============================================================
    # IP-02: Ingestion -> Topology (parallel with IP-01)
    # ============================================================
    {
        "id": "IP-02",
        "name": "Ingestion → Topology Feature Engine",
        "from": "UAI-DD-MOD-001",
        "to": "UAI-DD-MOD-003",
        "interface": "InternalMesh (出) → TopologyEvidence + RegionAdjacencyGraph (入)",
        "contract_ref": "UAI-DD-IF-001, UAI-DD-DATA-§3.2",
        "traces": ["UAI-FR-TOP-001~006", "UAI-BD-FUNC-002", "UAI-DD-ALG-001"],
        "objectives": [
            "Ingestion 输出能被 Topology 正确消费",
            "BottleneckScorer 仅产出 evidence 分数, 不产出布尔 joint 判定 (UAI-FR-TOP-006 强约束)",
            "Geometry 与 Topology 真正分离 (可独立调用, UAI-§46.1 自审)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-009", "name": "Topology Evidence 字段完整 + schema_version 一致", "category": "contract",
             "components": "TopologyEngine output",
             "pre": "FIX-001",
             "input": "ingest → extract_topology",
             "op": "调用",
             "expected": "TopologyEvidence 含 connectivity_component_id/boundary_flag/branch_count/loop_count/bottleneck_score; schema_version 与 InternalMesh 一致",
             "mocks": "无",
             "covers": "UAI-FR-TOP-001~006, UAI-DATA-003",
             "trace": "IP-02, UAI-BD-FUNC-002"},
            {"id": "UAI-IT-CASE-010", "name": "BottleneckScorer 强制仅产出 evidence_score (反例 fixture)", "category": "contract",
             "components": "BottleneckScorer (类型检查 + 行为)",
             "pre": "FIX-004 (哑铃形单一刚体, 已知高 Bottleneck 但物理不可动)",
             "input": "完整 ingest+topology 链路",
             "op": "调用 + 字段检查",
             "expected": "bottleneck_score 高 (>0.7); 但 TopologyEvidence 与 Region Adjacency 中**不存在** is_joint/joint_type 字段 (编译期 + 序列化验证)",
             "mocks": "无",
             "covers": "UAI-FR-TOP-006 (强约束) ★ 关键集成点",
             "trace": "IP-02, UAI-BD-FUNC-002, UAI-§46.1 自审"},
            {"id": "UAI-IT-CASE-011", "name": "Geometry 与 Topology 真正分离 (可独立调用)", "category": "contract",
             "components": "Geometry Engine, Topology Engine",
             "pre": "FIX-001",
             "input": "(a) 仅 ingest → extract_geometry; (b) 仅 ingest → extract_topology",
             "op": "两轮独立调用",
             "expected": "两轮互不依赖 (无相互调用); 各自 Evidence 独立可消费",
             "mocks": "Spy on cross-call (应都为 0)",
             "covers": "UAI-§46.1 自审, UAI-BD-FUNC-001/002",
             "trace": "IP-02, UAI-§46.1"},
            {"id": "UAI-IT-CASE-012", "name": "Region Adjacency Graph 跨模块可消费", "category": "contract",
             "components": "RegionAdjacencyBuilder, Decomposition (下游消费者)",
             "pre": "FIX-001 (multi-region)",
             "input": "完整 ingest+topology → decomposition 串联",
             "op": "调用 + 检查 RegionGraph",
             "expected": "RegionAdjacencyGraph 节点数 = region 数; 边数 ≥ PART_OF 边数; 引用有效",
             "mocks": "无",
             "covers": "UAI-FR-TOP-005, UAI-DD-REL-001",
             "trace": "IP-02 + IP-04"},
            {"id": "UAI-IT-CASE-013", "name": "Topology 并行调用顺序约定", "category": "contract",
             "components": "Topology Engine (UAI-DD-NFR-001)",
             "pre": "FIX-001 (large multi-region)",
             "input": "extract_topology 并行模式",
             "op": "Spy + 输出比对",
             "expected": "并行调用不改变输出; 内部各 Estimator 互相独立",
             "mocks": "无",
             "covers": "UAI-NFR-PERF-003, UAI-DD-NFR-001",
             "trace": "IP-02"},
            {"id": "UAI-IT-CASE-014", "name": "Topology 失败不阻断链路其他阶段", "category": "error",
             "components": "Topology Engine (注入 Err)",
             "pre": "FIX-001 + 注入 partial fail",
             "input": "完整 ingest+topology+后续",
             "op": "调用",
             "expected": "失败 region: evidence_incomplete=true; 成功 region 继续; 后续 Decomposition 仍可基于 partial evidence 运行",
             "mocks": "无",
             "covers": "UAI-ERR-002, UAI-NFR-OBS-002",
             "trace": "IP-02, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-IT-CASE-015", "name": "Geometry + Topology 输出可被 Decomposition 同时消费", "category": "contract",
             "components": "Geometry + Topology outputs → Decomposition input",
             "pre": "FIX-001",
             "input": "ingest → (geometry || topology) → decomposition (实际是 002+003 同步输出供 004 消费)",
             "op": "调用 + 验证 decomposition 收到完整 evidence",
             "expected": "Decomposition 收到 (geometry_map, topology_map, region_adjacency); 三者都非空",
             "mocks": "无",
             "covers": "UAI-BD-FLOW-001, UAI-SEQ-§5.1",
             "trace": "IP-02 + IP-04"},
        ],
    },

    # ============================================================
    # IP-03: Geometry + Topology -> Decomposition
    # ============================================================
    {
        "id": "IP-03",
        "name": "Geometry + Topology → Structural Decomposition",
        "from": "UAI-DD-MOD-002/003",
        "to": "UAI-DD-MOD-004",
        "interface": "(GeometryEvidence, TopologyEvidence, RegionAdjacency) → Structural Part Graph",
        "contract_ref": "UAI-DD-IF-005 (Provider), UAI-DD-REL-001",
        "traces": ["UAI-FR-DEC-001~004", "UAI-FR-GRAM-001~003", "UAI-DD-ALG-002"],
        "objectives": [
            "Geometry/Topology 证据被 Decomposition 正确解读为规则触发",
            "Bottleneck 证据分数驱动 Bottleneck Rule 触发, 不直接产出 Joint 判定",
            "Structural Part Graph 满足层级树不变量",
            "拆分可追溯 (UAI-FR-GRAM-002)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-016", "name": "高 Bottleneck 证据触发拆分 (Bottleneck Rule)", "category": "contract",
             "components": "BottleneckScorer → Bottleneck Rule → DecompositionController",
             "pre": "FIX-004 (高 Bottleneck)",
             "input": "完整 ingest+geometry+topology+decomposition",
             "op": "调用 + 检查 PartGraph",
             "expected": "高 Bottleneck region 触发继续拆分; PartGraph 节点含 triggering_rules=[Bottleneck Rule]",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001, UAI-FR-GRAM-002, UAI-FR-TOP-006",
             "trace": "IP-03, UAI-DD-MOD-004"},
            {"id": "UAI-IT-CASE-017", "name": "Symmetry Rule 触发产生 SYMMETRIC_WITH 边", "category": "contract",
             "components": "SymmetryAnalyzer → Symmetry Rule",
             "pre": "edge_cases/symmetric_arms.obj (symmetry_score=0.9)",
             "input": "完整链路",
             "op": "调用",
             "expected": "PartGraph 节点间含 SYMMETRIC_WITH 边; 边携带 symmetry_score 引用",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001, UAI-FR-GEO-004",
             "trace": "IP-03"},
            {"id": "UAI-IT-CASE-018", "name": "未知类别 (FIX-003) 仍产出非空 PartGraph", "category": "happy-path",
             "components": "Decomposition Controller",
             "pre": "FIX-003 (未知/虚构类别, 训练库外)",
             "input": "完整 ingest+geometry+topology+decomposition",
             "op": "调用",
             "expected": "PartGraph 非空; 不抛 'unknown category' 异常; 至少 1 个 Part 节点",
             "mocks": "无",
             "covers": "UAI-FR-DEC-003, UAI-FR-DEC-004 ★ 核心 KPI",
             "trace": "IP-03, UAI-FR-DEC-004"},
            {"id": "UAI-IT-CASE-019", "name": "PartGraph 层级树不变量", "category": "property",
             "components": "PartGraphBuilder",
             "pre": "30 组随机 evidence 上下文",
             "input": "decomposition 串联",
             "op": "属性测试: 验证 PartGraph 结构",
             "expected": "(1) 严格层级树 (除 PART_OF 边外无环); (2) 根唯一 (asset 节点); (3) 每节点有 triggering_rules 字段非空",
             "mocks": "无",
             "covers": "UAI-FR-DEC-001, UAI-FR-GRAM-002",
             "trace": "IP-03"},
            {"id": "UAI-IT-CASE-020", "name": "THRESHOLD_CONTINUE 配置跨模块生效", "category": "config",
             "components": "DecompositionController (config 注入)",
             "pre": "FIX-001 with thresholds.continue_decompose=0.9 (高阈值)",
             "input": "完整链路",
             "op": "对比默认阈值 vs 自定义阈值",
             "expected": "默认阈值下 PartGraph 节点数 = N1; 自定义 0.9 下 N2 <= N1 (拆分更保守)",
             "mocks": "无",
             "covers": "UAI-FR-DEC-002, UAI-DD-ALG-002",
             "trace": "IP-03"},
            {"id": "UAI-IT-CASE-021", "name": "evidence_incomplete 区域触发最少拆分", "category": "edge",
             "components": "DecompositionController (handling incomplete evidence)",
             "pre": "FIX-001 + 注入 1 个 region evidence_incomplete=true",
             "input": "完整链路",
             "op": "调用",
             "expected": "incomplete region 仍参与拆分, 但拆分保守 (terminate early); warnings 记录",
             "mocks": "无",
             "covers": "UAI-ERR-002",
             "trace": "IP-03, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-IT-CASE-022", "name": "Chain Rule 触发产生 CHAIN_OF 关系", "category": "contract",
             "components": "Chain Rule (GrammarRuleEngine)",
             "pre": "edge_cases/chain_structure.obj (明显链式结构)",
             "input": "完整链路",
             "op": "调用",
             "expected": "Chain Rule 触发; PartGraph 中相邻 part 间产生 CHAIN_OF 边",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001",
             "trace": "IP-03"},
            {"id": "UAI-IT-CASE-023", "name": "Hub Rule 触发识别 hub 节点", "category": "contract",
             "components": "Hub Rule",
             "pre": "edge_cases/hub_structure.obj (一个中心多分支结构)",
             "input": "完整链路",
             "op": "调用",
             "expected": "Hub Rule 触发; 识别出 hub 节点 (PART.role=hub)",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-001, UAI-BD-DSL-002",
             "trace": "IP-03"},
        ],
    },

    # ============================================================
    # IP-04: Decomposition -> Retrieval
    # ============================================================
    {
        "id": "IP-04",
        "name": "Structural Decomposition → Retrieval Coordinator",
        "from": "UAI-DD-MOD-004",
        "to": "UAI-DD-MOD-005",
        "interface": "Structural Part Graph → Region feature vectors → Similar Pattern candidates",
        "contract_ref": "UAI-DD-IF-005 (Vector/Graph Provider), UAI-BD-FUNC-004",
        "traces": ["UAI-FR-VEC-001~004", "UAI-FR-GRAPH-001~003", "UAI-BD-FLOW-001"],
        "objectives": [
            "Part Graph 的 Region 向量化后被 Vector Store 查询",
            "Vector → Graph 顺序约定 (Vector 先, Graph 后)",
            "Similar Pattern 候选含 pattern_ref/vector_similarity/graph_match_score",
            "Provider 切换集成 (UAI-NFR-EXT-001)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-024", "name": "Vector → Graph 调用顺序", "category": "contract",
             "components": "VectorQueryClient, GraphMatcher",
             "pre": "FIX-001 PartGraph 含 3 region",
             "input": "完整 retrieve() 调用",
             "op": "Spy 验证调用序列",
             "expected": "Vector 必先调用, Graph 调用次数 ≤ Vector 返回数; 顺序固定",
             "mocks": "Spy VectorStore/GraphStore",
             "covers": "UAI-FR-VEC-003 (Vector→Graph 顺序)",
             "trace": "IP-04, UAI-BD-FUNC-004"},
            {"id": "UAI-IT-CASE-025", "name": "Region Vector 字段被 Vector Store 正确接收", "category": "contract",
             "components": "PartGraph → vector conversion",
             "pre": "FIX-001 PartGraph",
             "input": "retrieve 完整链路",
             "op": "Spy 验证 vector payload",
             "expected": "vector 字段为 GeometryVector + TopologyVector 拼接; 维度符合 spec; 数值范围合理",
             "mocks": "Spy on VectorStore.query",
             "covers": "UAI-FR-VEC-001, UAI-FR-VEC-002",
             "trace": "IP-04"},
            {"id": "UAI-IT-CASE-026", "name": "Provider 切换: Mock ↔ Real 集成等价", "category": "contract",
             "components": "VectorQueryClient, GraphMatcher",
             "pre": "配置切换 VectorStore impl (Mock vs Real-Local)",
             "input": "同 retrieve 调用, 不同 impl",
             "op": "两轮调用",
             "expected": "返回结构一致; 调用方 (PartGraph → retrieve 链路) 无修改; 仅配置切换",
             "mocks": "两套 VectorStore impl (含 Local real impl)",
             "covers": "UAI-NFR-EXT-001, UAI-POC-EXIT-008",
             "trace": "IP-04, UAI-DEPLOY-CONF-001"},
            {"id": "UAI-IT-CASE-027", "name": "空 PartGraph 安全处理", "category": "edge",
             "components": "Retrieval Coordinator",
             "pre": "PartGraph = empty (无 region 拆分成功)",
             "input": "retrieve",
             "op": "调用",
             "expected": "Ok(List::new()); 后续 LLM Adapter 收到空候选仍可降级",
             "mocks": "无",
             "covers": "UAI-ERR-002",
             "trace": "IP-04"},
            {"id": "UAI-IT-CASE-028", "name": "候选排名稳定性 (Vector+Graph 联动)", "category": "property",
             "components": "PatternCandidateRanker",
             "pre": "20 组 PartGraph + Mock 候选",
             "input": "retrieve 完整",
             "op": "属性测试: final_score 一致性",
             "expected": "rank 严格降序; final_score = α·sim + β·match (α+β=1)",
             "mocks": "Mock Vector + Graph",
             "covers": "UAI-FR-VEC-003, UAI-FR-GRAPH-002",
             "trace": "IP-04"},
            {"id": "UAI-IT-CASE-029", "name": "Vector Store 不可用降级", "category": "error",
             "components": "VectorQueryClient (注入 unavailable)",
             "pre": "Mock Vector Store 不可达",
             "input": "retrieve",
             "op": "调用",
             "expected": "Err(ProviderUnavailable); ProcessingRun.degraded_mode_flags += RetrievalSkipped; 后续 LLM 假设基于规则驱动降级",
             "mocks": "Mock Vector Store 不可用",
             "covers": "UAI-ERR-002, UAI-NFR-EXT-001",
             "trace": "IP-04, UAI-DD-SEQ-§5.2"},
            {"id": "UAI-IT-CASE-030", "name": "K 参数 (top_k) 跨模块传递正确", "category": "contract",
             "components": "VectorQueryClient",
             "pre": "k=10 (config)",
             "input": "retrieve(k=10)",
             "op": "Spy on Vector query",
             "expected": "Mock VectorStore.query 收到 top_k=10; 返回最多 10 个",
             "mocks": "Spy Vector",
             "covers": "UAI-FR-VEC-002",
             "trace": "IP-04"},
            {"id": "UAI-IT-CASE-031", "name": "Graph Store 错误传播 (不中断整体)", "category": "error",
             "components": "GraphMatcher (注入 Err)",
             "pre": "Mock Graph Store 不可用, Vector 正常",
             "input": "retrieve",
             "op": "调用",
             "expected": "返回 Vector 候选 (无 graph_score); degraded_mode_flags += GraphMatchSkipped; 不 panic",
             "mocks": "Mock Graph Store 不可用",
             "covers": "UAI-ERR-002, UAI-NFR-EXT-001",
             "trace": "IP-04"},
        ],
    },

    # ============================================================
    # IP-05: Retrieval + LLM Adapter -> Hypothesis
    # ============================================================
    {
        "id": "IP-05",
        "name": "Retrieval + Evidence Summarizer → LLM Reasoning Adapter → DSL Hypotheses",
        "from": "UAI-DD-MOD-002/003/004/005",
        "to": "UAI-DD-MOD-007",
        "interface": "(GeometryTopologyEvidence, SimilarPattern) → StructuredEvidence summary → DSL Hypotheses list",
        "contract_ref": "UAI-DD-IF-005 (LLM Provider), UAI-BD-FUNC-005",
        "traces": ["UAI-FR-AI-001~006", "UAI-NFR-EXT-001", "UAI-DD-SEQ-§5.2"],
        "objectives": [
            "EvidenceSummarizer 压缩为 LLM 友好格式 (UAI-FR-AI-001 严禁原始几何)",
            "SimilarPattern 候选被注入 LLM 上下文",
            "LLM 输出主+备选假设 (UAI-FR-AI-003)",
            "降级路径: LLM 失败触发 GrammarRuleEngine 规则驱动假设",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-032", "name": "EvidenceSummarizer 跨模块字段正确压缩", "category": "contract",
             "components": "EvidenceSummarizer (MOD-007 内部)",
             "pre": "FIX-001 完整 evidence (30+ 字段)",
             "input": "summary = summarize(geometry, topology, similar_patterns)",
             "op": "调用 + token 计数",
             "expected": "summary 字符串不含 vertices/faces 数组; token 数 < 2000 (建议阈值); 关键统计字段保留",
             "mocks": "无",
             "covers": "UAI-FR-AI-001 (严禁原始数据)",
             "trace": "IP-05, UAI-FR-AI-001"},
            {"id": "UAI-IT-CASE-033", "name": "SimilarPattern 候选注入 LLM prompt", "category": "contract",
             "components": "PromptComposer",
             "pre": "SimilarPattern 候选 3 个",
             "input": "compose_prompt(evidence_summary, similar_patterns)",
             "op": "调用 + 检查 prompt",
             "expected": "prompt 含 similar_patterns 字段; 序列化格式稳定",
             "mocks": "无",
             "covers": "UAI-FR-AI-002, UAI-FR-VEC-002",
             "trace": "IP-05"},
            {"id": "UAI-IT-CASE-034", "name": "LLM 返回主+备选假设 (UAI-FR-AI-003)", "category": "happy-path",
             "components": "LlmProviderClient, DslResponseParser, HypothesisRanker",
             "pre": "Mock LLM 预设 1 主 + 2 备选 (UAI-MOCK-001 Part C.1 mode=Normal)",
             "input": "完整 invoke → parse → rank",
             "op": "调用",
             "expected": "List<DslCandidate> 长度 ≥ 2; is_alternative 字段至少 1 个 true; rank 填充 0..N-1",
             "mocks": "Mock LLM Provider",
             "covers": "UAI-FR-AI-003 ★ 核心",
             "trace": "IP-05"},
            {"id": "UAI-IT-CASE-035", "name": "LLM 超时降级路径", "category": "error",
             "components": "LlmProviderClient (timeout), UAI-DD-MOD-007-FALLBACK",
             "pre": "Mock LLM 阻塞 timeout_ms=200ms",
             "input": "完整 invoke (timeout=200ms)",
             "op": "调用",
             "expected": "Err(Timeout); Fallback 路径生成规则驱动假设 (基于 GrammarRuleEngine 现有 rules); degraded_mode_flags += LlmDegraded",
             "mocks": "Mock LLM 阻塞",
             "covers": "UAI-ERR-002, UAI-DD-SEQ-§5.2, UAI-BD-RISK-001",
             "trace": "IP-05, UAI-BD-FUNC-005"},
            {"id": "UAI-IT-CASE-036", "name": "LLM 返回不可解析 DSL 降级", "category": "error",
             "components": "DslResponseParser, DslValidator, Fallback",
             "pre": "Mock LLM 返回非 JSON / 截断字符串 (UAI-MOCK-001 Part C.1 mode=UnparsableDsl)",
             "input": "完整 invoke → parse → validate",
             "op": "调用",
             "expected": "parse/validate 失败 → Fallback 路径生成规则驱动假设; degraded_mode_flags += LlmDegraded + DslUnparsable",
             "mocks": "Mock LLM 不可解析",
             "covers": "UAI-ERR-002, UAI-DD-SEQ-§5.2, UAI-POC-EXIT-003",
             "trace": "IP-05, UAI-POC-EXIT-003"},
            {"id": "UAI-IT-CASE-037", "name": "Provider 切换 (Mock → Local 真实 LLM)", "category": "contract",
             "components": "LlmProviderClient",
             "pre": "config 切换 LlmProvider (Mock vs Local-GPT4All)",
             "input": "同 invoke, 不同 impl",
             "op": "两轮调用",
             "expected": "调用方无修改; 输出结构 (List<DslCandidate>) 一致; 仅 timeout 行为可能因真实模型推理时间不同",
             "mocks": "Mock + Local impl",
             "covers": "UAI-NFR-EXT-001, UAI-POC-EXIT-008",
             "trace": "IP-05"},
            {"id": "UAI-IT-CASE-038", "name": "每假设附触发规则引用 (UAI-FR-AI-004)", "category": "contract",
             "components": "DslResponseParser, HypothesisRanker",
             "pre": "Mock LLM 返回含 triggering_rules 的 dsl candidates",
             "input": "完整 invoke → parse",
             "op": "调用 + 检查字段",
             "expected": "每个 DslCandidate 含 triggering_rules 字段; 字段非空; 与 UAI-FR-GRAM-002 兼容",
             "mocks": "无",
             "covers": "UAI-FR-AI-004, UAI-FR-GRAM-002",
             "trace": "IP-05"},
            {"id": "UAI-IT-CASE-039", "name": "LLM 假设含 source_rule_refs (DSL 端到端可解释)", "category": "contract",
             "components": "DslSerializer, GrammarRuleEngine",
             "pre": "完整链路",
             "input": "decomposition → retrieve → invoke",
             "op": "调用 + 检查 dsl.source_rule_refs",
             "expected": "DslCandidate 序列化时携带 source_rule_refs; 可追溯到 GrammarRuleEngine 触发规则",
             "mocks": "Mock LLM",
             "covers": "UAI-FR-GRAM-002, UAI-DD-DSL-005",
             "trace": "IP-05, UAI-DD-DSL-005"},
        ],
    },

    # ============================================================
    # IP-06: Hypothesis -> Rig Compiler
    # ============================================================
    {
        "id": "IP-06",
        "name": "DSL Hypothesis → Rig Compiler",
        "from": "UAI-DD-MOD-007",
        "to": "UAI-DD-MOD-008",
        "interface": "DslCandidate → DSL text → Structural Graph → Articulation Graph → Universal Rig Graph → Skeleton/Skinning/Constraints",
        "contract_ref": "UAI-DD-IF-005 (Provider), UAI-BD-FUNC-006, UAI-DD-MOD-008",
        "traces": ["UAI-FR-DSL-003~004", "UAI-FR-RIG-001~006", "UAI-DD-MOD-008"],
        "objectives": [
            "DslValidator 校验过的 DSL 被 Compiler 四段链正确处理",
            "每段编译可独立失败并报告 stage",
            "Universal Rig Graph 与 DslCandidate 字段对应 (Round-trip)",
            "Snapshot 一致性 (相同 DSL 输入相同输出)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-040", "name": "DSL 四段编译链完整", "category": "happy-path",
             "components": "DslToStructuralGraph → StructuralToArticulation → ArticulationToRig → Exporter",
             "pre": "valid_simple.dsl (含 hinge+ball joint)",
             "input": "完整 compile()",
             "op": "调用",
             "expected": "每段产出对应结构; 最终含 Skeleton + Joints + Skinning; 节点数 > 0",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001~003, UAI-FR-DSL-003",
             "trace": "IP-06, UAI-DD-MOD-008"},
            {"id": "UAI-IT-CASE-041", "name": "编译失败不产出部分 Rig (UAI-FR-DSL-003 确定性)", "category": "error",
             "components": "ArticulationToRigCompiler (注入 Err)",
             "pre": "valid dsl + 注入第 3 段失败",
             "input": "完整 compile",
             "op": "调用",
             "expected": "Err(CompileError{stage: 'ArticulationToRig', reason, dsl_fragment_ref}); **不返回** partial_rig",
             "mocks": "无 (内部故障)",
             "covers": "UAI-FR-DSL-003 (确定性) ★ 强约束",
             "trace": "IP-06, UAI-BD-FUNC-006"},
            {"id": "UAI-IT-CASE-042", "name": "Snapshot 一致性 (黄金主测试)", "category": "property",
             "components": "Compiler 全链",
             "pre": "50 个 dsl 输入 (含正常/边界)",
             "input": "compile 多次",
             "op": "属性测试: 跨运行一致性",
             "expected": "相同输入跨运行输出字节级一致 (浮点 deterministic mode)",
             "mocks": "无",
             "covers": "UAI-FR-DSL-003",
             "trace": "IP-06"},
            {"id": "UAI-IT-CASE-043", "name": "source_rule_refs 端到端保留 (UAI-FR-GRAM-002)", "category": "contract",
             "components": "全部 Compiler",
             "pre": "dsl with source_rule_refs=[BottleneckRule, SymmetryRule]",
             "input": "完整 compile",
             "op": "调用 + 字段追踪",
             "expected": "UniversalRigGraph 每个节点保留 source_rule_refs; SkeletonExporter 输出仍可追溯",
             "mocks": "无",
             "covers": "UAI-FR-GRAM-002, UAI-BD-DSL-004",
             "trace": "IP-06"},
            {"id": "UAI-IT-CASE-044", "name": "Skinning 区域完整覆盖 mesh", "category": "property",
             "components": "SkinningRegionEstimator",
             "pre": "FIX-001 mesh + 编译输出",
             "input": "estimate",
             "op": "属性测试: 覆盖度",
             "expected": "所有 mesh 顶点至少被 1 个 region 覆盖; 无 orphan vertex; Σ weight = 1.0 (容差)",
             "mocks": "无",
             "covers": "UAI-FR-RIG-004, UAI-FR-PHY-006 (weight discontinuity)",
             "trace": "IP-06"},
            {"id": "UAI-IT-CASE-045", "name": "V1+ Soft 原语编译 (Muscle/Tendon)", "category": "v1+",
             "components": "V1+ Exporter (MuscleExporter, TendonExporter)",
             "pre": "dsl with muscle+tendon declaration",
             "input": "完整 compile",
             "op": "调用",
             "expected": "UniversalRigGraph 含 Muscle + Tendon 原语; 与 Hinge/Ball 并存",
             "mocks": "无",
             "covers": "UAI-FR-RIG-001, UAI-REQ-附录A.2 (V1+)",
             "trace": "IP-06 (V1+), UAI-UT-CASE-151"},
            {"id": "UAI-IT-CASE-046", "name": "DslValidator 拒绝后 Compiler 不被调用", "category": "error",
             "components": "DslValidator, Compiler (spy)",
             "pre": "故意非法 dsl (语义错误)",
             "input": "validate → compile",
             "op": "调用 + spy",
             "expected": "validate 拒绝; Compiler 完全不被调用; error 传递到上层",
             "mocks": "Spy Compiler",
             "covers": "UAI-ERR-001, UAI-DD-DSL-006",
             "trace": "IP-06, UAI-UT-CASE-052"},
            {"id": "UAI-IT-CASE-047", "name": "CompileError 错误码体系 (UAI-ERRC-2002)", "category": "contract",
             "components": "CompileError 结构",
             "pre": "故意非法 dsl",
             "input": "compile",
             "op": "调用",
             "expected": "Err 携带 error_code = UAI-ERRC-2002 (DSL 编译失败); 含 stage + reason + dsl_fragment_ref",
             "mocks": "无",
             "covers": "UAI-ERR-002, UAI-ERRC-§9",
             "trace": "IP-06, UAI-DD-ERRCODE-§9"},
        ],
    },

    # ============================================================
    # IP-07: Rig -> Physics Validation
    # ============================================================
    {
        "id": "IP-07",
        "name": "Rig Hypothesis → Physics Validation Coordinator",
        "from": "UAI-DD-MOD-008",
        "to": "UAI-DD-MOD-009",
        "interface": "UniversalRigGraph + MotionProbe → ValidationReport",
        "contract_ref": "UAI-DD-IF-005 (Physics Provider), UAI-BD-FUNC-007, UAI-DD-MOD-009",
        "traces": ["UAI-FR-PHY-001~009", "UAI-NFR-EXT-001", "UAI-DD-DATA-§3.4"],
        "objectives": [
            "Rig Graph 被正确转换为 Physics Engine 仿真输入",
            "MotionProbeGenerator 对每个 Joint 独立探测",
            "Physics MVP 三项 (Penetration/Stretching/Joint Instability) 必填",
            "降级路径: Physics 不可用 validation_skipped=true",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-048", "name": "MotionProbeGenerator 对每 Joint 独立探测", "category": "happy-path",
             "components": "MotionProbeGenerator (MOD-009 内部)",
             "pre": "RigGraph 含 3 Joints (Hinge/Ball/Fixed)",
             "input": "generate(rig, config)",
             "op": "调用 + 检查 probes",
             "expected": "MotionProbe 数 ≥ 3; 每个 Joint 至少 1 个 Probe",
             "mocks": "无",
             "covers": "UAI-FR-PHY-001",
             "trace": "IP-07, UAI-DD-MOD-009"},
            {"id": "UAI-IT-CASE-049", "name": "ValidationReport MVP 三项必填", "category": "contract",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics 返回完整 metrics",
             "input": "完整 simulate → build_report",
             "op": "调用",
             "expected": "Report 含 penetration_detected (Bool), stretching_score (Float32), joint_instability_score (Float32); 三项均非 null",
             "mocks": "Mock Physics (preset)",
             "covers": "UAI-FR-PHY-002~004, UAI-REQ-§39 (MVP)",
             "trace": "IP-07, UAI-UT-CASE-083"},
            {"id": "UAI-IT-CASE-050", "name": "Provider 切换: Mock ↔ Local Physics (Rapier)", "category": "contract",
             "components": "PhysicsEngineClient",
             "pre": "config 切换 Physics impl",
             "input": "同 simulate, 不同 impl",
             "op": "两轮调用",
             "expected": "调用方无修改; Report 结构一致; 仅物理仿真行为可能不同 (真实仿真 vs 预置)",
             "mocks": "Mock + Real-Local impl",
             "covers": "UAI-NFR-EXT-001, UAI-POC-EXIT-008",
             "trace": "IP-07, UAI-DEPLOY-CONF-001"},
            {"id": "UAI-IT-CASE-051", "name": "物理引擎不可用降级", "category": "error",
             "components": "PhysicsEngineClient (注入 unavailable)",
             "pre": "Mock Physics 不可用",
             "input": "完整 simulate",
             "op": "调用",
             "expected": "Report.validation_skipped=true; overall_pass=null (非 false!); degraded_mode_flags += PhysicsSkipped",
             "mocks": "Mock Physics 不可达",
             "covers": "UAI-DD-SEQ-§5.2, UAI-ERR-002, UAI-BD-RISK-001",
             "trace": "IP-07, UAI-POC-EXIT-004"},
            {"id": "UAI-IT-CASE-052", "name": "物理仿真超时", "category": "error",
             "components": "PhysicsEngineClient (timeout)",
             "pre": "Mock Physics 阻塞 timeout_ms",
             "input": "simulate 设置 timeout=100ms",
             "op": "调用",
             "expected": "Err(PhysicsError::Timeout) 接近 timeout; 不挂起; 假设进入降级处理",
             "mocks": "Mock Physics 阻塞",
             "covers": "UAI-ERR-002, UAI-DD-IF-005",
             "trace": "IP-07"},
            {"id": "UAI-IT-CASE-053", "name": "多假设独立验证 (并行)", "category": "performance",
             "components": "ValidationMetricsCollector (并行)",
             "pre": "3 个 hypotheses (主+2 备选)",
             "input": "simulate all 3",
             "op": "Spy + 验证并行",
             "expected": "3 个 ValidationReport (各对应 1 假设); 可并行执行; 报告 schema_version 一致",
             "mocks": "Mock Physics",
             "covers": "UAI-FR-PHY-008 (驱动修正/重排序), UAI-NFR-PERF-003",
             "trace": "IP-07, UAI-UT-CASE-082"},
            {"id": "UAI-IT-CASE-054", "name": "Penetration 检出触发 UAI-ERRC-3001 报告", "category": "happy-path",
             "components": "ValidationReportBuilder",
             "pre": "Mock Physics preset: penetration=true",
             "input": "simulate + build",
             "op": "调用",
             "expected": "Report.penetration_detected=true; error_code 关联 UAI-ERRC-3001; overall_pass=false",
             "mocks": "Mock Physics (preset)",
             "covers": "UAI-FR-PHY-002, UAI-ERRC-§9, UAI-UT-CASE-085",
             "trace": "IP-07, UAI-UT-CASE-085"},
            {"id": "UAI-IT-CASE-055", "name": "V1+ Volume Loss 验证 (Research)", "category": "v1+",
             "components": "ValidationMetricsCollector (V1+ 扩展)",
             "pre": "Mock Physics V1+ preset: volume_loss_score > 0.5",
             "input": "simulate",
             "op": "调用",
             "expected": "Report.volume_loss_score = 0.6; V1+ 字段填充; 仍与 MVP 三项共存",
             "mocks": "Mock Physics (V1+ preset)",
             "covers": "UAI-FR-PHY-003 (V1), UAI-REQ-附录A.2",
             "trace": "IP-07 (V1+)"},
        ],
    },

    # ============================================================
    # IP-08: Physics + Rule + LLM -> Confidence
    # ============================================================
    {
        "id": "IP-08",
        "name": "Validation Report + LLM Self-Conf + Retrieval + Rule → Confidence",
        "from": "UAI-DD-MOD-004/005/007/009",
        "to": "UAI-DD-MOD-010",
        "interface": "(rule_evidence, retrieval_similarity, llm_conf, physics_score) → ConfidenceData + Explanation",
        "contract_ref": "UAI-BD-FUNC-008, UAI-DD-MOD-010-A, UAI-DD-ALG-003",
        "traces": ["UAI-FR-CONF-001~003", "UAI-DD-MOD-010"],
        "objectives": [
            "ConfidenceCalculator 跨 4 个数据源加权计算",
            "降级模式下对应分量降权 (不虚报)",
            "正负证据分别记录 (UAI-FR-CONF-002)",
            "rank 排序影响后续 HIL 流程",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-056", "name": "ConfidenceCalculator 加权跨模块数据源", "category": "happy-path",
             "components": "EvidenceAggregator, ConfidenceCalculator",
             "pre": "4 源数据: rule=0.8, retrieval=0.6, llm=0.7, physics=0.9",
             "input": "calculate(weights=[0.3, 0.2, 0.2, 0.3])",
             "op": "调用",
             "expected": "final = 0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78 (容差 ±0.01)",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001, UAI-DD-MOD-010-A",
             "trace": "IP-08, UAI-UT-CASE-091"},
            {"id": "UAI-IT-CASE-057", "name": "LlmDegraded 跨模块传播降权", "category": "error",
             "components": "ConfidenceCalculator (handling LlmDegraded)",
             "pre": "上游 LLM Timeout 降级 → hypothesis.llm_self_confidence=null",
             "input": "完整链路 → calculate",
             "op": "调用",
             "expected": "llm 分量权重降低 (建议 0.5x); 其他分量归一化; final 仍 ∈ [0, 1]; 不虚报高置信度",
             "mocks": "无",
             "covers": "UAI-DD-SEQ-§5.2, UAI-BD-RISK-001",
             "trace": "IP-08, UAI-UT-CASE-092"},
            {"id": "UAI-IT-CASE-058", "name": "PhysicsSkipped 跨模块传播降权", "category": "error",
             "components": "ConfidenceCalculator (handling PhysicsSkipped)",
             "pre": "上游 Physics 不可用 → validation_skipped=true",
             "input": "完整链路",
             "op": "调用",
             "expected": "physics 分量降权 (0.5x); final ∈ [0, 1]; 不虚报",
             "mocks": "无",
             "covers": "UAI-DD-SEQ-§5.2",
             "trace": "IP-08, UAI-UT-CASE-093"},
            {"id": "UAI-IT-CASE-059", "name": "正负证据区分 (UAI-FR-CONF-002)", "category": "contract",
             "components": "EvidenceAggregator",
             "pre": "hypothesis h 含 positive=[rule_evidence, retrieval_match], negative=[no_motion_data, low_symmetry]",
             "input": "完整链路",
             "op": "调用 + 字段检查",
             "expected": "Explanation.positive_evidence / .negative_evidence 分别填充; 互不混合",
             "mocks": "无",
             "covers": "UAI-FR-CONF-002",
             "trace": "IP-08, UAI-UT-CASE-094"},
            {"id": "UAI-IT-CASE-060", "name": "多假设排序跨模块生效 (HIL 焦点)", "category": "happy-path",
             "components": "ConfidenceCalculator, MOD-011 (下游消费者)",
             "pre": "3 假设, 不同 (rule, llm, physics) 组合",
             "input": "完整链路",
             "op": "调用 + 验证 rank 与 HIL 焦点",
             "expected": "rank 严格降序; list_low_confidence_hypotheses 正确标记 < 0.5 假设",
             "mocks": "无",
             "covers": "UAI-FR-CONF-001, UAI-FR-HIL-005",
             "trace": "IP-08, IP-10"},
            {"id": "UAI-IT-CASE-061", "name": "Validation 失败驱动假设重排序 (UAI-FR-PHY-008)", "category": "happy-path",
             "components": "Physics → Confidence 联动",
             "pre": "h1: physics_pass=true, h2: physics_pass=false",
             "input": "完整 simulate → calculate → rank",
             "op": "调用",
             "expected": "h1 rank 优于 h2 (即使 h2 其他证据更好); validation 失败确实驱动排序",
             "mocks": "Mock Physics (pass/fail)",
             "covers": "UAI-FR-PHY-008 ★ 闭环",
             "trace": "IP-08, UAI-UT-CASE-100"},
            {"id": "UAI-IT-CASE-062", "name": "V1+ Confidence Calibration 评估 (UAI-FR-CONF-003)", "category": "v1+",
             "components": "calibration export (V1+ 离线工具)",
             "pre": "100 对 (predicted, actual) 校准数据",
             "input": "export_calibration_data",
             "op": "调用 + 计算 ECE/Brier",
             "expected": "可计算 ECE / Brier Score; JSON 序列化可读",
             "mocks": "无",
             "covers": "UAI-FR-CONF-003, UAI-REQ-OI-02",
             "trace": "IP-08, UAI-UT-CASE-099"},
        ],
    },

    # ============================================================
    # IP-09: Confidence -> CLI (MOD-013)
    # ============================================================
    {
        "id": "IP-09",
        "name": "Confidence + Validation → CLI/API Response",
        "from": "UAI-DD-MOD-010/009/008",
        "to": "UAI-DD-MOD-013",
        "interface": "ConfidenceData + ValidationReport + UniversalRigGraph → CLI Response / HTTP Response",
        "contract_ref": "UAI-DD-IF-001~004, UAI-§8.0 统一响应封装",
        "traces": ["UAI-API-001~004", "UAI-NFR-OBS-001~003", "UAI-BD-FLOW-001"],
        "objectives": [
            "CLI/API Response 字段映射完整",
            "三段式封装 (status/data/error) 跨模块一致",
            "ProcessingRun.stage_timeline 完整记录跨模块轨迹",
            "degraded_mode_flags 在 Response 中可见",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-063", "name": "CLI submit → result 完整链路", "category": "happy-path",
             "components": "MOD-013 (CLI), MOD-001~010 (下游)",
             "pre": "FIX-001",
             "input": "uai submit test.obj → uai result <run_id>",
             "op": "CLI 执行",
             "expected": "result 输出含 structural_part_graph, hypotheses 摘要, validation_reports, confidence_data, degraded_mode_flags (空), processing_run.stage_timeline 完整",
             "mocks": "Mock Provider (UAI-MOCK-001)",
             "covers": "UAI-API-001~004, UAI-NFR-OBS-002",
             "trace": "IP-09, UAI-DD-IF-§8.0"},
            {"id": "UAI-IT-CASE-064", "name": "ProcessingRun 状态机跨模块转移", "category": "contract",
             "components": "ProcessingRun (跨模块共享)",
             "pre": "FIX-001",
             "input": "完整 CLI submit → result",
             "op": "调用 + 检查状态",
             "expected": "状态序列: Accepted → Running → Completed; stage_timeline 阶段 1-10 全部记录 (实际参与的)",
             "mocks": "无",
             "covers": "UAI-NFR-OBS-002, UAI-DD-NFR-002",
             "trace": "IP-09, UAI-UT-CASE-121"},
            {"id": "UAI-IT-CASE-065", "name": "degraded_mode_flags 跨模块聚合", "category": "error",
             "components": "degraded_mode_flags (跨模块聚合)",
             "pre": "FIX-001 + Mock LLM Timeout + Mock Physics 不可用",
             "input": "完整 CLI submit → result",
             "op": "调用 + 检查 flags",
             "expected": "degraded_mode_flags 含 [LlmDegraded, PhysicsSkipped]; CLI 输出显示",
             "mocks": "Mock LLM (timeout) + Mock Physics (unavailable)",
             "covers": "UAI-NFR-OBS-001, UAI-REQ-§46 验证",
             "trace": "IP-09, UAI-POC-EXIT-003/004"},
            {"id": "UAI-IT-CASE-066", "name": "CLI correct 写入 Experience Graph", "category": "happy-path",
             "components": "MOD-013, MOD-011, ExperienceGraphStore",
             "pre": "已有 run_id 与 hypothesis_id",
             "input": "uai correct <hypothesis_id> --value <...>",
             "op": "CLI 执行",
             "expected": "CorrectionRecord 写入 ExperienceGraph; CLI 返回 correction_id; 后续可查询",
             "mocks": "In-memory ExperienceGraphStore",
             "covers": "UAI-FR-HIL-001, UAI-FR-HIL-004",
             "trace": "IP-09 + IP-10"},
            {"id": "UAI-IT-CASE-067", "name": "CLI batch-submit 异步队列", "category": "performance",
             "components": "MOD-013 (batch), MOD-001~010",
             "pre": "10 个 .obj fixture",
             "input": "uai batch-submit <dir>",
             "op": "CLI 执行",
             "expected": "10 个 run_id; 不阻塞; 总耗时 < 60s (PoC Mock 模式)",
             "mocks": "Mock Provider",
             "covers": "UAI-NFR-PERF-002, UAI-PERF-批量",
             "trace": "IP-09, UAI-UT-CASE-124"},
            {"id": "UAI-IT-CASE-068", "name": "CLI export 跨模块导出", "category": "happy-path",
             "components": "MOD-013, MOD-008 (Exporter)",
             "pre": "已有 run_id (Completed)",
             "input": "uai export <run_id> --format skeleton",
             "op": "CLI 执行",
             "expected": "本地文件 skeleton.fbx; 含 MVP 子集 (Bone/Hinge/Ball); 可被外部工具读取 (Maya/Blender)",
             "mocks": "无 (本地导出)",
             "covers": "UAI-FR-RIG-003, UAI-UT-CASE-125",
             "trace": "IP-09, UAI-UT-CASE-125"},
            {"id": "UAI-IT-CASE-069", "name": "CLI 错误传播 (UAI-ERRC-* 完整链路)", "category": "error",
             "components": "MOD-013, ResponseSerializer",
             "pre": "提交不存在的文件",
             "input": "uai submit nonexistent.obj",
             "op": "CLI 执行",
             "expected": "stderr 友好错误 (e.g. 'Error: file not found: nonexistent.obj'); 退出码非 0; 不 panic",
             "mocks": "无",
             "covers": "UAI-ERR-001, UAI-NFR-OBS-001, UAI-UT-CASE-129",
             "trace": "IP-09, UAI-UT-CASE-129"},
            {"id": "UAI-IT-CASE-070", "name": "V1+ HTTP API 完整链路", "category": "v1+",
             "components": "MOD-013 (HTTP), MOD-001~010",
             "pre": "HTTP server 启动 (V1+ axum/actix)",
             "input": "POST /v1/assets → GET /v1/runs/{id}",
             "op": "HTTP test client",
             "expected": "字段映射与 CLI 一致; 状态码 200/202/4xx/5xx 与 status 对应",
             "mocks": "Mock Provider",
             "covers": "UAI-API-001~005, UAI-UT-CASE-161",
             "trace": "IP-09 (V1+), UAI-UT-CASE-161"},
        ],
    },

    # ============================================================
    # IP-10: HIL Correction -> Experience Graph -> Learning Loop
    # ============================================================
    {
        "id": "IP-10",
        "name": "HIL Correction → Experience Graph → Learning Loop",
        "from": "UAI-DD-MOD-011/013",
        "to": "UAI-DD-MOD-012",
        "interface": "CorrectionRecord → ExperienceGraphStore → Pattern Mining (asynchronous)",
        "contract_ref": "UAI-DD-DATA-§3.5, UAI-DD-DATA-§3.6",
        "traces": ["UAI-FR-HIL-001~005", "UAI-FR-LEARN-001~003", "UAI-FR-GRAPH-003"],
        "objectives": [
            "CorrectionRecord 完整可写入 Experience Graph",
            "Pattern Mining Worker 异步消费 Experience Graph",
            "失败案例保留并参与挖掘 (UAI-FR-LEARN-002)",
            "Pattern 版本管理 (UAI-FR-LEARN-003)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-071", "name": "CorrectionRecord 写入 Experience Graph", "category": "happy-path",
             "components": "MOD-011 (CorrectionPersister), ExperienceGraphStore",
             "pre": "已有 hypothesis_id",
             "input": "submit_correction",
             "op": "调用",
             "expected": "Experience Graph 含 CorrectionRecord; 字段完整 (original_snapshot, corrected_value, reason, physics_score, final_accepted)",
             "mocks": "In-memory ExperienceGraphStore",
             "covers": "UAI-FR-HIL-001, UAI-FR-HIL-003",
             "trace": "IP-10, UAI-UT-CASE-101"},
            {"id": "UAI-IT-CASE-072", "name": "原始 AI 快照完整保留 (回溯)", "category": "contract",
             "components": "CorrectionSnapshotBuilder",
             "pre": "hypothesis 含 dsl/structural_graph/rig_graph/confidence",
             "input": "build_snapshot",
             "op": "调用 + 字段检查",
             "expected": "snapshot 完整可独立反序列化; Pattern Mining 离线可消费",
             "mocks": "无",
             "covers": "UAI-FR-HIL-003, UAI-FR-LEARN-001",
             "trace": "IP-10, UAI-UT-CASE-103"},
            {"id": "UAI-IT-CASE-073", "name": "Pattern Mining Worker 异步消费", "category": "happy-path",
             "components": "MOD-012 (Worker), ExperienceGraphStore",
             "pre": "Experience Graph 含 20 条 CorrectionRecord (相似 signature)",
             "input": "start worker → wait 一次扫描",
             "op": "调用 + 验证 Pattern Graph",
             "expected": "Worker 扫描成功; Pattern Graph 新增 Pattern; version 递增",
             "mocks": "In-memory ExperienceGraph + PatternGraph",
             "covers": "UAI-FR-LEARN-001, UAI-FR-LEARN-003",
             "trace": "IP-10, UAI-UT-CASE-111"},
            {"id": "UAI-IT-CASE-074", "name": "失败案例保留参与挖掘 (UAI-FR-LEARN-002)", "category": "contract",
             "components": "MOD-012",
             "pre": "Experience Graph 含 5 条 failed_validation + 5 条 corrected_by_human",
             "input": "worker 扫描",
             "op": "调用",
             "expected": "失败/修正案例被纳入聚类; 不被静默丢弃",
             "mocks": "In-memory",
             "covers": "UAI-FR-LEARN-002",
             "trace": "IP-10, UAI-UT-CASE-115"},
            {"id": "UAI-IT-CASE-075", "name": "Pattern 版本递增 (UAI-FR-LEARN-003)", "category": "contract",
             "components": "MOD-012 (PatternGraphWriter)",
             "pre": "已有 Pattern X (version=3)",
             "input": "update_pattern(new_cluster)",
             "op": "调用",
             "expected": "Pattern X.version=4; 旧版本仍可查询 (不覆盖)",
             "mocks": "In-memory",
             "covers": "UAI-FR-LEARN-003, UAI-DATA-003",
             "trace": "IP-10, UAI-UT-CASE-114"},
            {"id": "UAI-IT-CASE-076", "name": "Counterexample 关联写入", "category": "happy-path",
             "components": "MOD-012",
             "pre": "Pattern A 含 counterexample 1 条",
             "input": "abstract",
             "op": "调用",
             "expected": "Pattern A.counterexample_refs 含该条引用",
             "mocks": "无",
             "covers": "UAI-FR-GRAPH-003",
             "trace": "IP-10, UAI-UT-CASE-116"},
            {"id": "UAI-IT-CASE-077", "name": "user_id 脱敏端到端", "category": "security",
             "components": "MOD-011 (Persister), ExperienceGraphStore",
             "pre": "corrected_by = 'user@example.com'",
             "input": "submit_correction",
             "op": "调用 + 验证存储",
             "expected": "存储为脱敏值 (e.g. hash); 不存明文邮箱",
             "mocks": "Spy on Store",
             "covers": "UAI-NFR-SEC-002, UAI-UT-CASE-106",
             "trace": "IP-10, UAI-UT-CASE-106"},
            {"id": "UAI-IT-CASE-078", "name": "Worker 异步不阻塞主流程", "category": "contract",
             "components": "MOD-012 (Worker spawn)",
             "pre": "后台 Worker 已启动",
             "input": "submit 新 CorrectionRecord",
             "op": "调用 + 验证非阻塞",
             "expected": "submit 立即返回; Worker 在后台异步处理; 主流程不被 Worker 阻塞",
             "mocks": "Spy on Worker",
             "covers": "UAI-NFR-PERF-002, UAI-FR-LEARN-001",
             "trace": "IP-10, UAI-UT-CASE-119"},
        ],
    },

    # ============================================================
    # IP-11: V1+ DCC 集成 (5 类 Provider 第 5 类)
    # ============================================================
    {
        "id": "IP-11",
        "name": "DCC 集成层 (UAI-DD-DCC-*) — 双通道适配",
        "from": "UAI-DD-MOD-008/013",
        "to": "UAI-DD-DCC-001~004",
        "interface": "UniversalRigGraph + Skeleton → USOP sequence → Native Scripting OR RPA Channel → DCC session",
        "contract_ref": "UAI-DD-§11.5, UAI-API-005",
        "traces": ["UAI-API-005 (DCC 集成预留)", "UAI-DD-DCC-000~004", "OI-06"],
        "objectives": [
            "USOP 抽象层与 Provider 接口一致",
            "能力探测优先 Native, 失败回退 RPA (UAI-DD-DCC-000)",
            "RPA 默认禁用, 显式启用",
            "失败/超时计入既有 degraded_mode_flags (DccRpaFallbackUsed/DccRpaOperationFailed)",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-079", "name": "USOP 序列经 Native channel 到达 DCC", "category": "happy-path",
             "components": "NativeBindingRegistry, DccSession",
             "pre": "目标 DCC=Blender; Native 通道启用",
             "input": "apply_usops(usops, session=blender)",
             "op": "调用",
             "expected": "USOP 序列被 Native channel 翻译为 Blender Python API 调用; DccSession 验证后导出; 不调用 RPA",
             "mocks": "Mock DCC session",
             "covers": "UAI-DD-DCC-001, UAI-DD-DCC-002",
             "trace": "IP-11, UAI-UT-CASE-131"},
            {"id": "UAI-IT-CASE-080", "name": "Native 缺失回退 RPA", "category": "happy-path",
             "components": "select_channel (RPA fallback)",
             "pre": "目标 DCC=Legacy (无 Native 绑定, 有 RPA profile)",
             "input": "select_channel('Legacy', 'CreateJoint')",
             "op": "调用",
             "expected": "返回 RpaChannel; degraded_mode_flags += DccRpaFallbackUsed",
             "mocks": "Mock DCC session (UI automation only)",
             "covers": "UAI-DD-DCC-000, UAI-DD-DCC-002",
             "trace": "IP-11, UAI-UT-CASE-133"},
            {"id": "UAI-IT-CASE-081", "name": "RPA 状态验证 (闭环)", "category": "happy-path",
             "components": "StateVerifier",
             "pre": "执行 CreateJoint 后",
             "input": "verify_state",
             "op": "调用",
             "expected": "读取场景大纲/属性面板; 匹配即 Ok; 不匹配则 Err + DccRpaOperationFailed",
             "mocks": "Mock DCC state",
             "covers": "UAI-DD-DCC-003 (闭环)",
             "trace": "IP-11, UAI-UT-CASE-136"},
            {"id": "UAI-IT-CASE-082", "name": "RPA 默认禁用 (安全)", "category": "security",
             "components": "select_channel (RPA gating)",
             "pre": "RPA 未在 config 启用",
             "input": "select_channel (尝试 RPA 路径)",
             "op": "调用",
             "expected": "返回 Unsupported(reason: 'rpa_disabled'); 不静默激活; 不弹 UI",
             "mocks": "无",
             "covers": "UAI-DD-DCC-004 (默认禁用)",
             "trace": "IP-11, UAI-UT-CASE-134"},
            {"id": "UAI-IT-CASE-083", "name": "USOP 编译可逆性 (USOP ⇄ Rig Graph)", "category": "property",
             "components": "USOPCompiler + Rig Compiler",
             "pre": "50 个 Universal Rig Graph (含 Rigid + Soft)",
             "input": "rig → usops → applied → verify state",
             "op": "属性测试",
             "expected": "应用后 DCC 内状态与导出时一致 (rig graph 字段可在 DCC 中检索)",
             "mocks": "Mock DCC session",
             "covers": "UAI-FR-RIG-001 + UAI-DD-DCC-001",
             "trace": "IP-11, UAI-UT-CASE-160"},
            {"id": "UAI-IT-CASE-084", "name": "DCC 进程隔离 (UAI-NFR-RUST-003)", "category": "security",
             "components": "DCC Runtime (独立进程)",
             "pre": "DCC Provider 进程与 Rust Core 进程分离",
             "input": "IPC 调用",
             "op": "跨进程",
             "expected": "通信仅序列化数据; 不共享 Core 内存; 进程崩溃不污染 Core",
             "mocks": "无 (OS 进程隔离)",
             "covers": "UAI-NFR-RUST-003, UAI-DD-DCC-004",
             "trace": "IP-11, UAI-UT-CASE-140"},
            {"id": "UAI-IT-CASE-085", "name": "DCC 操作回滚检查点", "category": "security",
             "components": "RPA 沙箱 (V1+ 设计方向)",
             "pre": "DCC 支持场景快照",
             "input": "execute_with_checkpoint",
             "op": "执行",
             "expected": "先 snapshot; 失败 rollback; 成功 commit",
             "mocks": "无",
             "covers": "UAI-DD-DCC-004 (可回滚)",
             "trace": "IP-11"},
            {"id": "UAI-IT-CASE-086", "name": "V1+ 软原语 (Muscle/Tendon) 经 DCC 导出", "category": "v1+",
             "components": "V1+ Exporter + DCC",
             "pre": "rig 含 Muscle + Hinge",
             "input": "export_via_dcc(rig, dcc='Maya')",
             "op": "调用",
             "expected": "USOP 含 CreateMuscle 等; DCC 端正确建模; 验证状态",
             "mocks": "Mock DCC session",
             "covers": "UAI-FR-RIG-001 + UAI-DD-DCC-001 + UAI-REQ-附录A.2",
             "trace": "IP-11 (V1+)"},
        ],
    },

    # ============================================================
    # IP-12: V1+ 新输入 + 新输出 跨模块
    # ============================================================
    {
        "id": "IP-12",
        "name": "V1+ 新输入类型 + 新输出原语 跨模块集成",
        "from": "UAI-DD-MOD-001/008 (V1+)",
        "to": "UAI-DD-MOD-001/008 (V1+)",
        "interface": "Point Cloud / 3DGS / Video / Mocap → Universal Rig (含 Muscle/Tendon/Cable/Soft)",
        "contract_ref": "UAI-REQ-附录A.1, A.2",
        "traces": ["UAI-REQ-§13, §14", "UAI-FR-RIG-001"],
        "objectives": [
            "新输入类型经适配后能被既有模块消费",
            "新输出原语与既有原语并存",
            "跨模块数据流不破坏既有集成点",
        ],
        "cases": [
            {"id": "UAI-IT-CASE-087", "name": "Point Cloud → Universal Rig (含 Soft)", "category": "v1+",
             "components": "PointCloudAdapter, 全模块, V1+ Soft Exporter",
             "pre": "fixture: pointcloud/v1/organic.ply",
             "input": "完整链路",
             "op": "调用",
             "expected": "PC → Mesh → Evidence → PartGraph → Hypothesis → Rig (含 SoftStructure)",
             "mocks": "Mock Provider",
             "covers": "UAI-REQ-附录A.1, A.2 (V1+)",
             "trace": "IP-12, UAI-UT-CASE-141/151"},
            {"id": "UAI-IT-CASE-088", "name": "Video → Motion Evidence → Soft Rig", "category": "v1+",
             "components": "VideoAdapter, MotionEvidence, CableExporter",
             "pre": "fixture: video/v1/tentacle.mp4",
             "input": "完整链路 (含 motion evidence)",
             "op": "调用",
             "expected": "Motion Evidence 注入; Cable/Tendon 原语被正确建模",
             "mocks": "Mock LLM/Physics",
             "covers": "UAI-REQ-附录A.1, A.2 (V1+)",
             "trace": "IP-12"},
            {"id": "UAI-IT-CASE-089", "name": "3DGS → Universal Rig 全链路", "category": "v1+",
             "components": "ThreeDGSAdapter, 全模块",
             "pre": "fixture: 3dgs/v1/scene.ply",
             "input": "完整链路",
             "op": "调用",
             "expected": "3DGS → Mesh 重建 → 全链路产出 Rig",
             "mocks": "Mock Provider",
             "covers": "UAI-REQ-附录A.1 (Research)",
             "trace": "IP-12"},
            {"id": "UAI-IT-CASE-090", "name": "Mocap 跨骨架映射 (Retarget)", "category": "v1+",
             "components": "MocapAdapter, RetargetMappingExporter",
             "pre": "fixture: mocap/v1/walk.bvh + target_skeleton.json",
             "input": "mocap_ingest + retarget_map",
             "op": "调用",
             "expected": "Mocap 解析; Retarget Map 产出; 跨骨架 mapping 字段完整",
             "mocks": "无",
             "covers": "UAI-REQ-附录A.1, A.2, UAI-FR-RIG-006",
             "trace": "IP-12, UAI-UT-CASE-156"},
            {"id": "UAI-IT-CASE-091", "name": "新输入类型 + 旧输出原语 兼容", "category": "v1+",
             "components": "PointCloudAdapter, Rigid Exporter (既有)",
             "pre": "PC + DSL (含 hinge joint)",
             "input": "完整链路",
             "op": "调用",
             "expected": "PC → Mesh → Rigid Skeleton 正常导出; 旧原语工作流不受新输入影响",
             "mocks": "Mock",
             "covers": "UAI-REQ-附录A.1, A.2 (V1+ 兼容)",
             "trace": "IP-12"},
            {"id": "UAI-IT-CASE-092", "name": "Dynamic 3DGS 时序 Motion Evidence 跨模块", "category": "v1+",
             "components": "ThreeDGSAdapter (Dynamic), MotionEvidence, 全模块",
             "pre": "fixture: 3dgs_dynamic/v1/anim.ply",
             "input": "完整链路",
             "op": "调用",
             "expected": "Dynamic Gaussian → Motion Evidence → 高置信度假设 (因有时序证据)",
             "mocks": "Mock",
             "covers": "UAI-REQ-附录A.1 (Research)",
             "trace": "IP-12"},
        ],
    },
]


# ============================================================
# 追踪矩阵
# ============================================================
TRACE_MATRIX = {
    "purpose": "将 IT-CASE 与集成点/需求/基本设计/详细设计追踪, 用于覆盖审计与集成点完整性验证。",
    "by_integration_point": [
        ("IP-01 Ingestion→Geometry", "UAI-IT-CASE-001~008"),
        ("IP-02 Ingestion→Topology", "UAI-IT-CASE-009~015"),
        ("IP-03 Geometry+Topology→Decomposition", "UAI-IT-CASE-016~023"),
        ("IP-04 Decomposition→Retrieval", "UAI-IT-CASE-024~031"),
        ("IP-05 Retrieval+LLM→Hypothesis", "UAI-IT-CASE-032~039"),
        ("IP-06 Hypothesis→Compiler", "UAI-IT-CASE-040~047"),
        ("IP-07 Compiler→Physics", "UAI-IT-CASE-048~055"),
        ("IP-08 Physics+LLM+Rule→Confidence", "UAI-IT-CASE-056~062"),
        ("IP-09 Confidence→CLI", "UAI-IT-CASE-063~070"),
        ("IP-10 HIL→Experience→Learning", "UAI-IT-CASE-071~078"),
        ("IP-11 DCC 集成层 (V1+)", "UAI-IT-CASE-079~086"),
        ("IP-12 V1+ 新输入 + 新输出", "UAI-IT-CASE-087~092"),
    ],
    "by_requirement": [
        ("UAI-FR-GEO-001~006", "IT-001~008, IT-016"),
        ("UAI-FR-TOP-001~006", "IT-009~015 (含 IT-010 ★ Bottleneck≠Joint 强约束集成验证)"),
        ("UAI-FR-DEC-001~004", "IT-016~023"),
        ("UAI-FR-GRAM-001~003", "IT-016, IT-022, IT-023"),
        ("UAI-FR-DSL-001~004", "IT-040~047 (含 IT-041 强约束)"),
        ("UAI-FR-VEC-001~004", "IT-024~031"),
        ("UAI-FR-GRAPH-001~005", "IT-024~031, IT-073~076"),
        ("UAI-FR-AI-001~006", "IT-032~039 (含 IT-032 ★ 严禁原始数据集成验证)"),
        ("UAI-FR-PHY-001~009", "IT-048~055 (含 IT-061 闭环驱动排序)"),
        ("UAI-FR-RIG-001~006", "IT-040~047, IT-079~086 (V1+ Soft)"),
        ("UAI-FR-CONF-001~003", "IT-056~062"),
        ("UAI-FR-HIL-001~005", "IT-071~078"),
        ("UAI-FR-LEARN-001~003", "IT-073~078"),
        ("UAI-NFR-EXT-001", "IT-026, IT-037, IT-050 (Provider 切换集成验证)"),
        ("UAI-NFR-PERF-002", "IT-067 (batch 集成)"),
        ("UAI-NFR-PERF-003", "IT-005, IT-013, IT-053 (并行集成)"),
        ("UAI-NFR-SEC-002", "IT-077 (user_id 脱敏集成)"),
        ("UAI-NFR-RUST-003", "IT-084 (DCC 进程隔离)"),
        ("UAI-NFR-OBS-002", "IT-003, IT-007, IT-015, IT-021, IT-064 (可追溯集成)"),
        ("UAI-DATA-001~004", "IT-001, IT-009, IT-063 (schema_version 集成)"),
        ("UAI-API-001~005", "IT-063~070, IT-070 (V1+ HTTP)"),
        ("UAI-ERR-001~003", "IT-004, IT-007, IT-014, IT-021, IT-027, IT-029, IT-031, IT-035, IT-036, IT-046, IT-051, IT-052, IT-065, IT-069"),
        ("UAI-ERRC-§9", "IT-047, IT-054 (错误码跨模块)"),
        ("UAI-DD-DCC-000~004", "IT-079~086"),
        ("UAI-POC-EXIT-003", "IT-036 (LLM 降级)"),
        ("UAI-POC-EXIT-004", "IT-051 (Physics 降级)"),
        ("UAI-POC-EXIT-008", "IT-026, IT-037, IT-050 (Provider 切换)"),
    ],
}


# ============================================================
# 渲染
# ============================================================
def render_strategy_section(s):
    out = []
    out.append("### 2.1 总体测试方法")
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
    out.append(f"| **philosophy** | {s['mock_strategy']['philosophy']} |")
    for layer in s["mock_strategy"]["mock_layers"]:
        out.append(f"| **mock_layer** | {layer} |")
    out.append(f"| **fixture** | {s['mock_strategy']['fixture']} |")
    out.append(f"| **determinism** | {s['mock_strategy']['determinism']} |")
    out.append(f"| **isolation** | {s['mock_strategy']['isolation']} |")
    out.append("")
    out.append("### 2.4 覆盖目标")
    out.append("")
    out.append("| 指标 | 目标值 |")
    out.append("|---|---|")
    for k, v in s["coverage_targets"].items():
        out.append(f"| **{k}** | {v} |")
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
    out = ["### 测试设施架构", "", s["test_harness_dir"], ""]
    out.append("### 各组件")
    out.append("")
    out.append("| 设施 | 描述 |")
    out.append("|---|---|")
    for k, v in s.items():
        if k == "test_harness_dir":
            continue
        if isinstance(v, list):
            v = "; ".join(v)
        out.append(f"| **{k}** | {v} |")
    out.append("")
    return "\n".join(out)


def render_quality_gates(q):
    out = []
    out.append("### 7.1 CI 必过门禁")
    out.append("")
    for item in q["ci_required"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.2 CI Nightly")
    out.append("")
    for item in q["ci_nightly"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.3 发布前门禁")
    out.append("")
    for item in q["pre_release"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.4 度量采集")
    out.append("")
    out.append("| 指标 | 用途 |")
    out.append("|---|---|")
    for m in q["metrics_collected"]:
        out.append(f"| `{m}` | 持续观察 |")
    out.append("")
    return "\n".join(out)


def render_ip_section(ip):
    out = []
    out.append(f"### {ip['id']}: {ip['name']}")
    out.append("")
    out.append(f"**集成方向**: `{ip['from']}` → `{ip['to']}`")
    out.append("")
    out.append(f"**接口契约**: {ip['interface']}")
    out.append("")
    out.append(f"**契约引用**: {ip['contract_ref']}")
    out.append("")
    out.append(f"**关联追踪**: {', '.join(ip['traces'])}")
    out.append("")
    out.append("**测试目标**:")
    for obj in ip["objectives"]:
        out.append(f"- {obj}")
    out.append("")
    out.append("**测试用例**:")
    out.append("")
    for case in ip["cases"]:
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


def render_trace_matrix(t):
    out = []
    out.append("### 10.1 按集成点追踪")
    out.append("")
    out.append(t["purpose"])
    out.append("")
    out.append("| 集成点 | 覆盖用例 |")
    out.append("|---|---|")
    for ip, cases in t["by_integration_point"]:
        out.append(f"| {ip} | {cases} |")
    out.append("")
    out.append("### 10.2 按需求追踪")
    out.append("")
    out.append("| 需求 ID | 覆盖用例 |")
    out.append("|---|---|")
    for req, cases in t["by_requirement"]:
        out.append(f"| `{req}` | {cases} |")
    out.append("")
    out.append("### 10.3 覆盖审计")
    out.append("")
    out.append("- 12 个集成点对应 92 条用例")
    out.append("- 每个集成点至少 6 条用例覆盖 (含 happy-path / error / contract / property / v1+ 多个维度)")
    out.append("- 强约束项 (UAI-FR-TOP-006 / UAI-FR-DSL-003 / UAI-FR-AI-001) 在集成层级有专门用例")
    out.append("")
    return "\n".join(out)


def build_document():
    """按 IPA 共通フレーム2013 結合テスト过程 (4.7) 编制文档结构。"""
    parts = []

    # === § 文档头部 ===
    parts.append(render_doc_header(
        doc_id="UAI-IT-001",
        version=META['version'],
        status=META['status'],
        date=META['date'],
    ))

    # === §0 文档管理信息 ===
    parts.append(render_section_zero(
        doc_id="UAI-IT-001",
        version=META['version'],
        upstream_docs=META['upstream_docs'],
        terms=False,
        author=META['author'],
    ))

    # === §1 目的 ===
    parts.append("## 1. 目的\n")
    parts.append(f"{META['purpose']}\n")
    parts.append("本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「結合テスト过程」编制, "
                 "不描述测试代码实现, 只定义\"模块间如何协作测试、合格标准\"。\n")
    parts.append("---\n")

    # === §2 对象范围 ===
    parts.append(render_scope_section(
        scope_in=META['scope_in'],
        scope_out=META['scope_out'],
        non_goals=META['non_goals'],
    ))

    # === §3 用语定义 ===
    IT_TERMS = [
        {"term": "集成点 (Integration Point)", "def": "两个相邻模块之间的接口与数据流, 是集成测试的核心组织单元。"},
        {"term": "接口契约 (Interface Contract)", "def": "模块间数据对象的 Schema (字段/类型/不变量), 是契约测试的验证目标。"},
        {"term": "数据流追踪 (Data Flow Tracing)", "def": "对跨模块传递的关键对象, 在源/中/汇三处断言 schema_version/字段非空/引用有效。"},
        {"term": "降级路径传播 (Degraded Path)", "def": "LlmDegraded/PhysicsSkipped 等降级标志在下游模块须被正确识别, 不虚报高置信度。"},
        {"term": "Provider 切换 (Provider Swap)", "def": "同集成点切换 Mock/Real Provider, 调用方代码无修改, 验证 UAI-NFR-EXT-001。"},
        {"term": "In-Memory Store", "def": "集成测试用的图/向量/经验存储的内存实现, 与生产接口一致 (UAI-NFR-EXT-001)。"},
    ]
    parts.append(render_terms_section(IT_TERMS))

    # === §4 前提条件·制约条件 ===
    parts.append(render_assumptions_constraints(
        preconditions=[
            "上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認。",
            "UAI-UT-001 单体测试已验证各模块内部行为, 为集成测试提供基础。",
            "UAI-MOCK-001 Mock Provider 实现完成且可注入 (UAI-MOCK-001 Part C.1~C.3)。",
            "In-Memory Store (Instance/Experience/Pattern Graph) 与生产接口一致, 可在测试中替换。",
        ],
        constraints=[
            "集成测试不得在测试间共享真实文件系统状态; 每次用例初始化独立 in-memory store。",
            "Mock Provider 调用次数/超时/分支条件须可通过配置预设, 不允许不可控的随机行为。",
            "集成测试的 LLM/Physics/Vector/Graph 行为须与 UAI-MOCK-001 Part C 完全一致, 真实 Provider 接入后行为不可漂移 (UAI-POC-EXIT-008 验证)。",
            "并行执行的集成测试须使用 --test-threads=N 控制, 避免共享资源竞争。",
        ],
        assumptions=[
            "A-IT-01: 集成测试可在单进程内完成 12 个集成点的全部覆盖, 无需多进程编排。",
            "A-IT-02: In-Memory Store 的行为与生产 Persistent Store 在数据语义层等价, 集成层验证可代表生产路径。",
        ],
    ))

    # === §5 测试策略 (结合) ===
    parts.append("## 5. 测试策略 (结合)\n")
    parts.append(render_strategy_section(TEST_STRATEGY))
    parts.append("\n---\n")

    # === §6 结合对象与集成点 ===
    parts.append("## 6. 结合对象与集成点\n")
    parts.append("### 6.1 与 UT/ST 的分工")
    parts.append("")
    parts.append("| 维度 | 单元测试 (UAI-UT-001) | 集成测试 (本文档) | 系统测试 (UAI-ST-001) |")
    parts.append("|---|---|---|---|")
    parts.append("| 测试对象 | 模块内部函数 | 模块间接口 + 数据流 | 端到端业务场景 |")
    parts.append("| Mock 范围 | 外部 Provider + 跨模块依赖 | 跨模块真实调用, 仅 Mock 外部 Provider | 全部真实 (含真实 Provider) |")
    parts.append("| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |")
    parts.append("| 数量 | 170 条 | 92 条 | 38 场景 |")
    parts.append("| 执行时间 | < 5 min (fast) | < 30 min | 小时级 |")
    parts.append("")
    parts.append("### 6.2 集成点清单")
    parts.append("")
    parts.append("| 编号 | 集成方向 | 接口契约 |")
    parts.append("|---|---|---|")
    parts.append("| IP-01 | Ingestion → Geometry | InternalMesh → GeometryEvidence |")
    parts.append("| IP-02 | Ingestion → Topology | InternalMesh → TopologyEvidence + RegionAdjacency |")
    parts.append("| IP-03 | Geometry+Topology → Decomposition | Evidence → Structural Part Graph |")
    parts.append("| IP-04 | Decomposition → Retrieval | Region Vector → Similar Pattern |")
    parts.append("| IP-05 | Retrieval + LLM Adapter → Hypothesis | Evidence + Pattern → DSL Hypotheses |")
    parts.append("| IP-06 | Hypothesis → Rig Compiler | DSL → Universal Rig Graph |")
    parts.append("| IP-07 | Rig → Physics | Universal Rig → ValidationReport |")
    parts.append("| IP-08 | Physics + Rule + LLM → Confidence | 4 源 → ConfidenceData |")
    parts.append("| IP-09 | Confidence → CLI | Data → CLI/HTTP Response |")
    parts.append("| IP-10 | HIL → Experience → Learning | Correction → Experience → Pattern |")
    parts.append("| IP-11 | DCC 集成层 (V1+) | USOP → DCC session |")
    parts.append("| IP-12 | V1+ 新输入/输出 | Multi-type → Universal Rig (含 Soft) |")
    parts.append("")
    parts.append("**关键集成点约束 (强)**:")
    parts.append("- UAI-FR-TOP-006 (Bottleneck≠Joint) — IT-CASE-010 专门验证 (集成层级)")
    parts.append("- UAI-FR-DSL-003 (编译确定性) — IT-CASE-041 专门验证 (编译失败不产部分 Rig)")
    parts.append("- UAI-FR-AI-001 (严禁原始数据) — IT-CASE-032 专门验证 (EvidenceSummarizer 跨模块压缩)")
    parts.append("- UAI-FR-PHY-008 (验证驱动修正) — IT-CASE-061 专门验证 (失败假设降权)")
    parts.append("- UAI-FR-LEARN-002 (失败不丢弃) — IT-CASE-074 专门验证 (失败案例参与挖掘)")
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
    parts.append("| 集成测试 fixture | 完整证据上下文 (含已计算 Geometry/Topology) | `tests/integration/fixtures/` |")
    parts.append("| Mock Provider 行为预设 | UAI-MOCK-001 Part C.1~C.3 | `tests/test_doubles/` |")
    parts.append("| V1+ 集成 fixture | 新输入类型 + 新输出原语组合 | `tests/integration/v1_plus/` |")
    parts.append("| In-memory store 实例 | 运行时构造 | 进程内 |")
    parts.append("\n---\n")

    # === §10 测试用例 (按集成点) ===
    parts.append("## 10. 测试用例 (按集成点)\n")
    parts.append("本节针对 12 个核心集成点逐一定义测试设计。每个集成点独立一节, 含集成方向、接口契约、用例清单。")
    parts.append("")
    total_cases = sum(len(ip["cases"]) for ip in INTEGRATION_POINTS)
    parts.append(f"**总用例数**: {total_cases} 条 (12 集成点), 编号 UAI-IT-CASE-001~{total_cases:03d}。")
    parts.append("")
    for ip in INTEGRATION_POINTS:
        parts.append(render_ip_section(ip))
        parts.append("\n---\n")

    # === §11 错误传播专题 ===
    parts.append("## 11. 错误传播专题\n")
    parts.append("错误传播是集成测试的核心场景之一, 以下专题矩阵梳理模块间错误的传播路径。\n")
    parts.append("")
    parts.append("| 源模块 | 触发条件 | 中间模块 | 终端表现 | 关联用例 |")
    parts.append("|---|---|---|---|---|")
    parts.append("| MOD-001 Ingestion | 完整性校验失败 | — | Err(IntegrityViolation) | IT-004 |")
    parts.append("| MOD-002/003 | 单 region 特征失败 | MOD-004 | evidence_incomplete=true | IT-007, IT-015, IT-021 |")
    parts.append("| MOD-004 | 规则触发不足, 终止拆分 | MOD-005 | PartGraph 空 → retrieve 空 | IT-027 |")
    parts.append("| MOD-005 (Vector) | 不可用 | MOD-007 | RetrievalSkipped → LLM 降级 | IT-029 |")
    parts.append("| MOD-005 (Graph) | 不可用 | MOD-007 | GraphMatchSkipped | IT-031 |")
    parts.append("| MOD-006 (DSL) | 语法/语义错误 | MOD-008 | DslError 拒绝 | IT-046 |")
    parts.append("| MOD-007 (LLM) | 超时/不可解析 | MOD-008/009/010 | LlmDegraded 传播 | IT-035, IT-036, IT-057 |")
    parts.append("| MOD-008 (Compiler) | 编译失败 | MOD-009/010 | CompileError, 不产部分 Rig | IT-041, IT-047 |")
    parts.append("| MOD-009 (Physics) | 不可用 | MOD-010 | PhysicsSkipped 降权 | IT-051, IT-058 |")
    parts.append("| MOD-013 (CLI) | 用户输入错误 | — | stderr 友好错误 | IT-069 |")
    parts.append("| MOD-011 (HIL) | target 不存在 | — | InvalidTarget | IT-071/102 (UT) |")
    parts.append("\n---\n")

    # === §12 完了基准 ===
    parts.append("## 12. 完了基准 (Acceptance Criteria)\n")
    parts.append(render_quality_gates(QUALITY_GATES))
    parts.append("\n---\n")

    # === §13 CI/CD 集成 ===
    parts.append("## 13. CI/CD 集成\n")
    parts.append("| 触发点 | 执行的测试 | 失败处理 |")
    parts.append("|---|---|---|")
    parts.append("| PR 推送 | integration fast (--test-threads=4) | 阻止 merge |")
    parts.append("| 合并到 main | integration full + Provider 切换回归 | 邮件告警 |")
    parts.append("| 每日 02:00 | 跨模块数据流 snapshot + 降级路径回归 | 周报汇总 |")
    parts.append("| 发布 tag | integration full + V1+ 集成 | 阻止发布 |")
    parts.append("")
    parts.append("CI 配置示例片段:")
    parts.append("```yaml")
    parts.append("integration:")
    parts.append("  runs-on: ubuntu-latest")
    parts.append("  steps:")
    parts.append("    - uses: actions/checkout@v4")
    parts.append("    - run: cargo test --test integration --features=test-fast -- --test-threads=4")
    parts.append("    - run: cargo test --test integration_provider_swap --features=test-real-providers")
    parts.append("    - run: cargo test --test integration_degraded_paths")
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
    parts.append("| 12 个集成点均覆盖 (相邻模块对) | ✅ | §10 共 92 用例 |")
    parts.append("| V1+ 集成点覆盖 (DCC/新输入/新输出) | ✅ | IP-11/12 共 14 用例 |")
    parts.append("| 强约束项 (Bottleneck≠Joint, 编译确定性, 严禁原始数据) 集成验证 | ✅ | IT-010, 041, 032 |")
    parts.append("| Provider 切换集成验证 (UAI-POC-EXIT-008) | ✅ | IT-026, 037, 050 |")
    parts.append("| 错误传播矩阵完整 | ✅ | §11 专题矩阵 |")
    parts.append("| Mock 边界符合 UAI-MOCK-001 契约 | ✅ | §5.3 |")
    parts.append("| 与 UT/ST 边界清晰 (不重复模块内/不抢端到端) | ✅ | §6.1 |")
    parts.append("| 数据流跨模块字段级追踪 | ✅ | 92 用例中大量含 schema_version / 字段非空断言 |")
    parts.append("| 用例 ID 唯一且可追踪 | ✅ | 92 条连续编号 + §14 矩阵 |")
    parts.append("| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§15 顺序对齐結合テスト过程 (4.7) 标准结构 |")
    parts.append("")
    parts.append("**遗留缺口**:")
    parts.append("- 92 条为设计基线, 实际工程化按 WBS 排期逐步落地")
    parts.append("- V1+ 集成 (DCC/新类型) 在 PoC 阶段不强制")
    parts.append("- 性能集成指标在 PoC 实测后调整\n")
    parts.append("---\n")
    parts.append("*本文档为结合测试设计阶段产出, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) 結合テスト过程编制; "
                 "模块内测试见 UAI-UT-001, 系统测试见 UAI-ST-001。*\n")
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
