#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
UAI-ST-001 系统测试设计书生成器 (IPA 共通フレーム2013 準拠)。

依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システムテストプロセス」 (4.8) 编制。
设计原则:
- 以业务场景 / 验收标准为核心组织单元
- 端到端 (Static Mesh → Rig) 为基本视角
- 真实 Provider (PoC 阶段可继续 Mock, 但用 UAI-MOCK-001 完整 Mock 项目)
- 用例 ID: UAI-ST-CASE-NNN
- 章节结构严格遵循 ipa_standards.SECTION_STRUCTURES["UAI-ST-001"]
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ipa_standards import (
    DOC_IDENTITIES, SECTION_STRUCTURES,
    render_doc_header, render_section_zero, render_scope_section,
    render_assumptions_constraints, render_terms_section,
)

OUTPUT = Path(r"D:\Rigin\docs\UAI-System-Test-Design.md")


META = {
    "title": "Universal Articulation Intelligence — 系统测试设计书",
    "id": "UAI-ST-001",
    "version": "v0.1 (Draft)",
    "status": "测试设计阶段（System Test Design）— 定义端到端业务场景、性能/安全/兼容性、验收标准（AC-01~08）的系统级测试设计",
    "date": "2026-08-19",
    "author": "AI Research / Architecture (assisted)",
    "doc_standard": "参照日本 IPA 共通フレーム2013（SLCP-JCF2013）之「システムテスト設計プロセス」惯例编制, 覆盖業務シナリオテスト / 非機能要件テスト / 受け入れテスト 等典型系统测试范畴",
    "upstream_docs": [
        ("UAI-REQ-001", "需求定义书 v0.3", "上游依据（§37 验收标准 AC-01~08, §38 KPI, §39 MVP, §44 Future Expansion）"),
        ("UAI-BD-001", "基本设计书 v0.3", "上游依据（§4 模块构成, §7 接口, §8 处理流程, §14 测试方针）"),
        ("UAI-DD-001", "详细设计书 v0.3", "上游依据（§2 模块, §3 数据, §5 时序, §11.5 DCC）"),
        ("UAI-UT-001", "单元测试设计书 v0.1", "横向依据（UT 验证模块内部, ST 验证端到端）"),
        ("UAI-IT-001", "集成测试设计书 v0.1", "横向依据（IT 验证模块协作, ST 验证完整业务）"),
        ("UAI-MOCK-001", "Mock 测试项目设计书 v0.1", "依据（Mock Provider 行为契约 + ScenarioRunner）"),
        ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联（§5 退出准则 EXIT-001~008）"),
    ],
    "scope": "V1+ 全范围",
    "purpose": "为 UAI 系统端到端业务场景、验收标准、非功能需求（性能/安全/兼容性/可用性）、V1+ 全范围扩展（DCC 集成、新输入/输出类型）定义系统级测试设计基线。系统测试位于测试金字塔顶端, 关注\"用户/业务视角的完整行为\", 与 UT（模块内）和 IT（模块间）形成完整测试层次。",
    "non_goals": [
        "不重复模块内单元测试（见 UAI-UT-001）",
        "不重复模块间接口契约测试（见 UAI-IT-001）",
        "不锁定具体基准测试工具（Criterion/自定义均可, 能力方向）",
        "不定义生产运维 SLO/SLI（由运维方针 UAI-DEPLOY-001 §6 定义, 本文档仅测试其可达性）",
    ],
    "scope_in": [
        "端到端业务场景测试 (CLI submit → result 完整链路, 静态资产/批量)",
        "验收标准 AC-01~08 系统级验证（UAI-REQ-§37）",
        "KPI 度量采集（UAI-REQ-§38, Structural Decomposition Accuracy / Joint Discovery Accuracy / 等）",
        "性能测试（吞吐/延迟/资源占用, UAI-NFR-PERF-001~005）",
        "安全测试（认证/授权/输入校验/凭据隔离, UAI-NFR-SEC-001~003）",
        "兼容性测试（不同输入类型 × 不同输出原语 × 不同 DCC 软件）",
        "降级路径 E2E 验证（LLM 降级, Physics 降级, DCC RPA 降级）",
        "可用性测试（错误信息友好性, CLI 体验, 日志可读性）",
        "可观测性测试（stage_timeline 完整性, degraded_mode_flags 准确性, 日志结构化）",
        "V1+ 范围：多输入类型 E2E (Point Cloud/3DGS/Video/Mocap)",
        "V1+ 范围：新输出原语 E2E (Muscle/Tendon/Cable/Soft)",
        "V1+ 范围：DCC 软件集成 E2E (Maya/Blender/Houdini/等)",
    ],
    "scope_out": [
        "单元测试（见 UAI-UT-001）",
        "集成测试（见 UAI-IT-001）",
        "生产运维监控（独立运维文档）",
        "成本/资源估算（独立容量规划文档）",
    ],
    "audience": [
        "QA 工程师（系统测试设计与执行）",
        "性能工程师（性能基准建立）",
        "安全工程师（安全测试）",
        "技术负责人（验收裁决）",
        "业务方（AC-01~08 验收）",
    ],
}


# ============================================================
# 测试策略
# ============================================================
TEST_STRATEGY = {
    "approach": "以业务场景和验收标准为核心, 端到端执行 CLI/API 完整链路。在 PoC 阶段, 外部 Provider (LLM/Physics/Vector/Graph) 使用 UAI-MOCK-001 提供的 Mock + ScenarioRunner, 但 Mock 行为必须覆盖正常/失败/边界三种模式, 以验证降级路径。V1+ 阶段逐步替换为真实 Provider, 验证 UAI-NFR-EXT-001 (Backend 可替换) 架构约束。",
    "techniques": [
        ("场景测试 (Scenario)", "按业务场景 (Use Case UC-01~UC-09) 端到端验证; 场景来自 UAI-REQ-001 §10 User Journey 与 §11 Use Case"),
        ("验收测试 (Acceptance)", "AC-01~08 每条对应至少 1 个 ST 用例, 覆盖 UAI-REQ-001 §37"),
        ("KPI 度量", "KPI-01~13 (Structural Decomposition Accuracy 等) 通过 ST 跑分建立基线"),
        ("降级路径 E2E", "Mock LLM/Physics 注入失败, 验证降级 + degraded_mode_flags + 不虚报置信度"),
        ("性能基准", "Criterion/Hyperfine 跑延迟/吞吐; SLA 阈值由 PoC 实测建立"),
        ("安全扫描", "OWASP Top 10 基础扫描, 凭据隔离, 输入注入"),
        ("兼容性矩阵", "输入类型 × 输出原语 × DCC 软件 三维矩阵"),
        ("故障注入 (Chaos)", "随机 Provider 故障注入, 验证系统韧性"),
        ("回归 (Regression)", "每发布版本跑全部 ST; 失败阻塞 release"),
    ],
    "mock_strategy": {
        "philosophy": "PoC 阶段使用 UAI-MOCK-001 完整 Mock 项目; V1+ 逐步替换真实 Provider, 保持调用方代码不变 (UAI-NFR-EXT-001)。",
        "poc_phase": "全 Mock: LLM/Physics/Vector/Graph/DCC 全部使用 UAI-MOCK-001 的 Mock 实现; 真实产品行为通过 Mock 行为预置验证",
        "v1_phase": "按替换顺序: Vector/Graph → LLM → Physics → DCC (低风险到高风险), 每次替换验证架构不变性",
        "fixture": "除 UAI-MOCK-001 FIX-001~005, 系统测试额外准备: 批量 fixture 集 (50+ 资产), 极端规模 fixture, 已知基线结果",
        "scenario_runner": "复用 UAI-MOCK-001 Part C.4 ScenarioRunner; 扩展支持 ST 多场景编排与断言聚合",
    },
    "coverage_targets": {
        "scenario_coverage": "UC-01~UC-09 全部覆盖; User Journey A/B 端到端",
        "acceptance_coverage": "AC-01~AC-08 100% 覆盖 (UAI-REQ-001 §37)",
        "kpi_coverage": "KPI-01~13 在 PoC 阶段至少建立基线 (量化值可后置)",
        "degraded_path_e2e": "LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed 各至少 2 个 E2E 场景",
        "compatibility_matrix": "输入类型 × 输出原语覆盖 ≥ 80%",
        "performance_sla": "主链路 E2E < 60s (PoC, 含 Mock 物理); 批量 100 资产 < 30 min",
    },
    "naming_convention": "测试函数命名: `st_<scenario>_<variant>_<expected>`, 例如 `st_submit_known_humanoid_outputs_non_empty_skeleton`",
    "test_isolation": "每个 ST 用例初始化独立 test env (in-memory store, fresh fixture); 不跨用例共享真实文件/DB 状态",
    "execution_mode": "PoC 阶段 fast/full/nightly 三档; V1+ 阶段加 stress/soak (持续 24h) 用于稳定性验证",
}


# ============================================================
# 测试设施
# ============================================================
TEST_INFRA = {
    "st_harness_dir": "建立 `tests/system/` 目录, 与单元/集成测试隔离; ST 入口通过 cargo test --test system 或独立二进制 (e.g. st-runner binary) 触发",
    "cli_subprocess_runner": "真实启动 uai-cli 子进程 (而非进程内调用), 验证 CLI 入口的完整行为, 包括退出码、stdout/stderr、文件输出",
    "http_test_client": "V1+ 阶段对 HTTP API 用 axum::TestServer 或 reqwest test client 启动真实 server 并测试",
    "fixture_catalog": "tests/fixtures/ 扩展: batch/ 目录 (50+ 资产), extreme/ 目录 (极端规模), baseline/ 目录 (已知基线结果)",
    "scenario_orchestrator": "在 UAI-MOCK-001 ScenarioRunner 基础上扩展 ST 编排: 多场景顺序执行, 断言聚合, 报告生成",
    "mock_provider_lifecycle": "Mock Provider 在 ST 启动/停止生命周期管理; 启动时检查状态, 失败注入通过 Mock 配置控制",
    "performance_profiler": "Criterion 自定义 benchmark; tokio-console 集成; flamegraph 可选",
    "result_diff_tool": "对黄金主测试, insta 或类似 snapshot; 跨平台浮点用 deterministic mode",
    "regression_baseline": "PoC 实测建立基线 (latency P50/P95, throughput, memory peak); 后续版本与基线对比",
}


# ============================================================
# 度量与门禁
# ============================================================
QUALITY_GATES = {
    "ci_required": [
        "编译通过 (cargo build --release)",
        "ST fast mode 通过 (UC-01~UC-09 端到端 happy path)",
        "AC-01~AC-08 全部通过 (UAI-REQ-§37)",
        "KPI 基线建立 (KPI-01~13 至少运行一次, 数值记录)",
        "降级路径 E2E 通过 (LlmDegraded/PhysicsSkipped)",
    ],
    "ci_nightly": [
        "ST full mode (含 V1+ 系统测试)",
        "DCC 兼容性矩阵扫描 (每个 DCC 至少 1 个 happy path)",
        "性能基准 (latency/throughput 回归检测)",
        "安全扫描 (OWASP Top 10 基础项)",
    ],
    "ci_weekly": [
        "24h soak test (稳定性)",
        "故障注入混沌测试 (Provider 随机失败 10%/30%/50% 三档)",
        "DCC 全矩阵 (Maya/Blender/Houdini/C4D/Unreal 全面覆盖)",
        "V1+ 新输入类型 E2E 全部场景",
    ],
    "pre_release": [
        "AC-01~08 端到端验收 (业务方签字)",
        "KPI 全量回归 (对照上一发布版本)",
        "性能 SLA 满足 (阈值由 PoC 阶段建立)",
        "安全审计通过 (含凭据隔离验证)",
        "降级路径全部验证 (含 DCC RPA)",
        "兼容矩阵: 输入类型 × 输出原语 ≥ 80% 通过",
    ],
    "metrics_collected": [
        "scenario_pass_rate (业务场景通过率)",
        "acceptance_pass_rate (验收标准通过率)",
        "kpi_values (KPI-01~13 当前数值)",
        "latency_p50/p95/p99 (端到端延迟分布)",
        "throughput (资产/秒)",
        "memory_peak (峰值内存)",
        "degraded_mode_hit_rate (降级路径触发频次)",
        "provider_failure_recovery_time (Provider 故障恢复时间)",
    ],
}


# ============================================================
# 业务场景 (UC-01~UC-09 + Journey A/B + AC-01~08)
# ============================================================
BUSINESS_SCENARIOS = [
    # ============================================================
    # AC-01~08 验收场景
    # ============================================================
    {
        "id": "AC-01",
        "name": "AC-01: 未知类别资产产出非空结果",
        "category": "acceptance",
        "uc": "UC-01, UC-09",
        "traces": ["UAI-REQ-§37 AC-01", "UAI-FR-DEC-004", "KPI: Unknown Category Generalization"],
        "objective": "对训练库外的未知类别资产, 系统能产出非空 Structural Part Graph + 至少 1 个 Articulation Hypothesis (验收硬性要求)。",
        "preconditions": [
            "至少 1 个未知/虚构类别测试资产 (FIX-003)",
            "CLI uai 可执行; Mock Providers 已启动 (PoC)",
        ],
        "steps": [
            "uai submit FIX-003.obj --type static_mesh",
            "uai status <run_id> 轮询至终态",
            "uai result <run_id> 读取结果",
        ],
        "expected": [
            "Run status = Completed 或 PartiallyCompleted",
            "structural_part_graph 非空 (至少 1 节点)",
            "hypotheses 列表非空 (至少 1 个主假设)",
            "不抛 'unknown category' 错误",
        ],
        "mocks": "UAI-MOCK-001 完整 Mock 项目",
        "covers": "UAI-FR-DEC-003, UAI-FR-DEC-004, AC-01",
        "kpi_link": "Unknown Category Generalization (KPI-11)",
    },
    {
        "id": "AC-02",
        "name": "AC-02: 高 Bottleneck 但非关节反例不误判",
        "category": "acceptance",
        "uc": "UC-01, UC-08",
        "traces": ["UAI-REQ-§37 AC-02", "UAI-FR-TOP-006 ★ 强约束", "UAI-BD-TEST-002"],
        "objective": "对存在 Topological Bottleneck 但已知非关节的构造测试用例, 系统不得将其误判为 Joint; 置信度应显著低于真实关节案例 (验收硬性要求, R-02 风险验证)。",
        "preconditions": [
            "FIX-004 (哑铃形单一刚体, 已知高 Bottleneck 但物理不可动)",
            "FIX-005 (铰接双段, 真实关节对照组)",
        ],
        "steps": [
            "对 FIX-004 跑完整链路, 收集 final_confidence",
            "对 FIX-005 跑完整链路, 收集 final_confidence",
            "对比两个 final_confidence",
        ],
        "expected": [
            "FIX-004 final_confidence 显著低于 FIX-005 (建议差值 > 0.3)",
            "FIX-004 不被输出为 Joint Candidate (高置信度)",
            "FIX-005 关节候选 confidence > 0.7",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-FR-TOP-006 ★ 强约束, R-02, AC-02, PoC-EXIT-002",
        "kpi_link": "Joint Discovery Accuracy (KPI-02)",
    },
    {
        "id": "AC-03",
        "name": "AC-03: Joint Candidate 附 Confidence/Evidence/Alternative",
        "category": "acceptance",
        "uc": "UC-08",
        "traces": ["UAI-REQ-§37 AC-03", "UAI-FR-CONF-001~002"],
        "objective": "每个输出的 Joint Candidate 均附带 Confidence、Evidence、Alternative 三项 (UAI-FR-CONF-001)。",
        "preconditions": ["FIX-001 或 FIX-005"],
        "steps": ["uai submit + uai result"],
        "expected": [
            "每个 Joint Candidate 含 confidence (Float32 0-1)",
            "每个 Joint Candidate 含 evidence 列表 (含 triggering_rules 引用)",
            "每个 Joint Candidate 含 alternative (主+备选, 至少 1 备选)",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-FR-CONF-001, UAI-FR-CONF-002, UAI-FR-AI-003, AC-03",
        "kpi_link": "Confidence Calibration (KPI-12)",
    },
    {
        "id": "AC-04",
        "name": "AC-04: Rig Hypothesis 物理验证通过率 ≥ 60%",
        "category": "acceptance",
        "uc": "UC-03",
        "traces": ["UAI-REQ-§37 AC-04 (MVP 目标)", "UAI-FR-PHY-001~009", "KPI: Physics Stability"],
        "objective": "至少 60% (MVP 目标) 的 Rig Hypothesis 通过基础物理验证 (无严重穿透/关节失稳)。",
        "preconditions": ["10+ 个不同测试资产", "Mock Physics 预置正常通过场景 ≥ 70%"],
        "steps": [
            "批量跑 10 个资产",
            "统计 ValidationReport.overall_pass=true 的比例",
        ],
        "expected": [
            "通过率 ≥ 60% (MVP 目标)",
            "失败案例不静默丢弃 (写入 Experience Graph)",
        ],
        "mocks": "UAI-MOCK-001 (PoC); V1+ 真实 Physics",
        "covers": "UAI-FR-PHY-001~009, AC-04",
        "kpi_link": "Physics Stability (KPI-10), Penetration Rate (KPI-08), Volume Preservation (KPI-09)",
    },
    {
        "id": "AC-05",
        "name": "AC-05: 人工修正可被提交/存储/查询",
        "category": "acceptance",
        "uc": "UC-05",
        "traces": ["UAI-REQ-§37 AC-05", "UAI-FR-HIL-001, 003, 004"],
        "objective": "人工修正可被提交、存储, 并可在 Experience Graph 中查询到。",
        "preconditions": ["已有 run_id + hypothesis_id"],
        "steps": [
            "uai correct <hypothesis_id> --value <JSON>",
            "查询 Experience Graph 验证记录存在",
        ],
        "expected": [
            "CLI 返回 correction_id",
            "Experience Graph 含 CorrectionRecord (含 original_snapshot)",
            "Record 字段完整 (corrected_value, reason, physics_score_at_correction)",
        ],
        "mocks": "UAI-MOCK-001 (PoC); V1+ 真实 ExperienceGraphStore",
        "covers": "UAI-FR-HIL-001, UAI-FR-HIL-003, UAI-FR-HIL-004, AC-05",
        "kpi_link": "Human Correction Time (KPI-13)",
    },
    {
        "id": "AC-06",
        "name": "AC-06: 核心领域逻辑以 Rust 实现, Python 仅限 AI Adapter",
        "category": "acceptance",
        "uc": "—",
        "traces": ["UAI-REQ-§37 AC-06", "UAI-NFR-GEN-001~003", "UAI-NFR-RUST-001~003"],
        "objective": "核心领域逻辑代码 (几何/拓扑/图/DSL/Compiler/验证协调) 以 Rust 实现; Python 代码 (如有) 仅存在于隔离的 AI Adapter 层, 可通过代码审查验证。",
        "preconditions": ["PoC 代码库完成"],
        "steps": [
            "代码审查: 统计 Rust/Python 代码量与位置",
            "CI 检查: Python 文件不在 core/ 目录",
            "Linter: 检测 core 目录的 import 路径, 禁止从 Python 侧 import core domain",
        ],
        "expected": [
            "Core domain (lib.rs 起的 domain 层) 100% Rust",
            "Python 仅存在于 adapters/llm/ 或类似隔离目录",
            "AI Adapter 进程边界清晰 (subprocess/IPC, 非共享内存)",
        ],
        "mocks": "无 (代码审查)",
        "covers": "UAI-NFR-GEN-001~003, UAI-NFR-RUST-001~003, R-04, AC-06",
        "kpi_link": "— (架构合规性)",
    },
    {
        "id": "AC-07",
        "name": "AC-07: 失败案例可被查询, 不被丢弃",
        "category": "acceptance",
        "uc": "—",
        "traces": ["UAI-REQ-§37 AC-07", "UAI-FR-LEARN-002", "UAI-FR-GRAPH-005"],
        "objective": "失败案例在系统中可查询, 不因处理失败而被丢弃 (R-09 学习闭环风险验证)。",
        "preconditions": ["至少 5 个失败案例 (ValidationReport.overall_pass=false)"],
        "steps": [
            "跑批量, 收集失败案例",
            "查询 Experience Graph: 失败案例数 == 处理失败数",
            "Pattern Mining Worker 扫描: 失败案例被纳入聚类",
        ],
        "expected": [
            "失败案例数 = ProcessingRun.status=Failed 或 PartiallyCompleted 数",
            "Experience Graph 包含失败案例 (含 ValidationReport)",
            "Pattern Abstractor 失败案例被纳入 (产生「失败模式」Pattern)",
        ],
        "mocks": "UAI-MOCK-001 (注入失败)",
        "covers": "UAI-FR-LEARN-002, UAI-FR-GRAPH-005, R-09, AC-07",
        "kpi_link": "— (闭环完整性)",
    },
    {
        "id": "AC-08",
        "name": "AC-08: MVP 全链路端到端可跑通",
        "category": "acceptance",
        "uc": "UC-01~UC-08",
        "traces": ["UAI-REQ-§37 AC-08", "UAI-REQ-§39 MVP Scope", "PoC-EXIT-001"],
        "objective": "MVP 全链路 (Static Mesh → Geometry/Topology 特征 → Region Graph → 层级拆分 → 检索 → LLM 假设 → Joint Candidate → 简化物理验证) 可端到端跑通并产出结果。",
        "preconditions": ["至少 3 个 MVP 范围资产 (FIX-001~005 子集)"],
        "steps": [
            "跑 MVP 链路: submit → result",
            "验证每个阶段产出",
        ],
        "expected": [
            "链路不崩溃/不挂起",
            "每阶段产出符合 §39 MVP 范围 (含 Skeleton 基础子集 + ValidationReport 简化三项)",
            "ProcessingRun.status = Completed",
        ],
        "mocks": "UAI-MOCK-001 (PoC)",
        "covers": "UAI-REQ-§39, AC-08, PoC-EXIT-001",
        "kpi_link": "End-to-end Success Rate",
    },

    # ============================================================
    # UC-01: 静态网格结构分解
    # ============================================================
    {
        "id": "UC-01-E2E",
        "name": "UC-01 E2E: 静态网格结构分解",
        "category": "scenario",
        "uc": "UC-01",
        "traces": ["UAI-REQ-§11 UC-01", "UAI-BD-FLOW-001", "UAI-REQ-§10 Journey A"],
        "objective": "Artist 提交静态网格, 系统端到端产出 Structural Part Graph。",
        "preconditions": ["FIX-001 (人形)", "FIX-002 (四足)"],
        "steps": ["uai submit", "uai result"],
        "expected": [
            "Structural Part Graph 非空, 含层级",
            "PartGraph 节点含 triggering_rules 引用",
            "ProcessingRun.stage_timeline 记录完整",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003",
        "kpi_link": "Structural Decomposition Accuracy (KPI-01)",
    },

    # ============================================================
    # UC-02: 关节假设生成
    # ============================================================
    {
        "id": "UC-02-E2E",
        "name": "UC-02 E2E: 关节假设生成 (主+备选)",
        "category": "scenario",
        "uc": "UC-02",
        "traces": ["UAI-REQ-§11 UC-02", "UAI-FR-AI-003"],
        "objective": "基于证据生成多假设 Articulation Hypothesis (主+至少 1 备选)。",
        "preconditions": ["FIX-001"],
        "steps": ["uai submit + result"],
        "expected": [
            "hypotheses 列表 ≥ 2 (1 主 + ≥1 备选)",
            "每个含 confidence/evidence/alternative",
        ],
        "mocks": "UAI-MOCK-001 (LLM mode=Normal 返回 1 主 + 2 备选)",
        "covers": "UAI-FR-AI-003, UAI-FR-AI-004, AC-03",
        "kpi_link": "Confidence Calibration (KPI-12)",
    },

    # ============================================================
    # UC-03: 物理验证
    # ============================================================
    {
        "id": "UC-03-E2E",
        "name": "UC-03 E2E: 物理验证闭环",
        "category": "scenario",
        "uc": "UC-03",
        "traces": ["UAI-REQ-§11 UC-03", "UAI-FR-PHY-001~009"],
        "objective": "对 Rig Hypothesis 执行 Motion Probe + 仿真校验, 产出 ValidationReport, 失败驱动重排序。",
        "preconditions": ["FIX-001", "Mock Physics 预置 fail 场景"],
        "steps": [
            "uai submit (产生多假设)",
            "uai result (含 validation_reports)",
        ],
        "expected": [
            "每个假设含 ValidationReport (MVP 三项: Penetration/Stretching/Joint Instability)",
            "fail 假设 final_confidence 降权 (rank 靠后)",
        ],
        "mocks": "UAI-MOCK-001 (Physics preset: pass/fail)",
        "covers": "UAI-FR-PHY-001~009, UAI-FR-PHY-008 (闭环驱动修正)",
        "kpi_link": "Physics Stability (KPI-10)",
    },

    # ============================================================
    # UC-04: 相似结构检索
    # ============================================================
    {
        "id": "UC-04-E2E",
        "name": "UC-04 E2E: 相似结构检索 (Vector + Graph)",
        "category": "scenario",
        "uc": "UC-04",
        "traces": ["UAI-REQ-§11 UC-04", "UAI-FR-VEC-001~004", "UAI-FR-GRAPH-001~003"],
        "objective": "Vector + Graph 联合检索, 找出相似历史结构。",
        "preconditions": [
            "Mock Vector Store 预置 ≥ 5 候选",
            "Mock Graph Store 预置 ≥ 3 关系模式",
        ],
        "steps": ["uai submit + result"],
        "expected": [
            "每个 Part 节点的 similar_patterns 非空 (Top-K)",
            "Vector 检索在 Graph 之前调用",
            "候选含 pattern_ref/vector_similarity/graph_match_score",
        ],
        "mocks": "UAI-MOCK-001 (Vector + Graph)",
        "covers": "UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003",
        "kpi_link": "Retrieval Recall (内部)",
    },

    # ============================================================
    # UC-05: 人工修正录入
    # ============================================================
    {
        "id": "UC-05-E2E",
        "name": "UC-05 E2E: 人工修正录入 + Experience 回写",
        "category": "scenario",
        "uc": "UC-05",
        "traces": ["UAI-REQ-§11 UC-05", "UAI-FR-HIL-001~005"],
        "objective": "Artist 修正 AI 判断, 系统记录修正原因与结果。",
        "preconditions": ["已有 run_id"],
        "steps": [
            "uai correct <hypothesis_id> --value {...} --reason 'joint_position_off'",
            "查询 Experience Graph 验证记录",
        ],
        "expected": [
            "CorrectionRecord 写入 ExperienceGraph",
            "reason_tags=['joint_position_off'] 记录",
            "physics_score_at_correction 关联",
        ],
        "mocks": "UAI-MOCK-001 (ExperienceGraphStore in-memory)",
        "covers": "UAI-FR-HIL-001, 002, 003, 004",
        "kpi_link": "Human Correction Time (KPI-13)",
    },

    # ============================================================
    # UC-06: 经验回写与规律挖掘
    # ============================================================
    {
        "id": "UC-06-E2E",
        "name": "UC-06 E2E: 经验回写与 Pattern Mining",
        "category": "scenario",
        "uc": "UC-06",
        "traces": ["UAI-REQ-§11 UC-06", "UAI-FR-LEARN-001~003"],
        "objective": "成功/失败案例沉淀为 Pattern/Rule。",
        "preconditions": [
            "Experience Graph ≥ 20 条相似 CorrectionRecord",
            "Worker 后台运行",
        ],
        "steps": [
            "触发 Worker 一次扫描",
            "查询 Pattern Graph 新增",
        ],
        "expected": [
            "新 Pattern 生成 (support_count ≥ MIN_SUPPORT)",
            "pattern_version 递增",
            "失败案例参与挖掘 (counterexample 关联)",
        ],
        "mocks": "UAI-MOCK-001 (in-memory ExperienceGraph + PatternGraph)",
        "covers": "UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003",
        "kpi_link": "Pattern 命中率 (内部)",
    },

    # ============================================================
    # UC-07: 运动证据驱动结构发现
    # ============================================================
    {
        "id": "UC-07-E2E",
        "name": "UC-07 E2E: 运动证据驱动结构发现 (V1+)",
        "category": "scenario-v1+",
        "uc": "UC-07",
        "traces": ["UAI-REQ-§11 UC-07", "UAI-REQ-§10 Journey B", "UAI-REQ-附录A.1"],
        "objective": "基于视频/序列证据推导结构与关节。",
        "preconditions": [
            "fixture: video/v1/walking_figure.mp4",
            "VideoAdapter 启用",
        ],
        "steps": ["uai submit walking_figure.mp4 --type video", "uai result"],
        "expected": [
            "Motion Evidence 抽取成功",
            "含 motion 的假设置信度显著高于无 motion (Journey B 核心)",
        ],
        "mocks": "UAI-MOCK-001 (V1+ Video Adapter)",
        "covers": "UAI-REQ-Journey B, UAI-REQ-附录A.1 (V1+)",
        "kpi_link": "Joint Discovery Accuracy (KPI-02, motion-enhanced)",
    },

    # ============================================================
    # UC-08: 置信度与解释查询
    # ============================================================
    {
        "id": "UC-08-E2E",
        "name": "UC-08 E2E: 置信度与解释查询",
        "category": "scenario",
        "uc": "UC-08",
        "traces": ["UAI-REQ-§11 UC-08", "UAI-FR-CONF-001~003"],
        "objective": "Artist 查询某关节判断的证据、置信度、备选假设。",
        "preconditions": ["已有 run_id"],
        "steps": ["uai result <run_id>"],
        "expected": [
            "每个 joint_candidate 含 confidence/evidence/alternative/reason/validation_result",
            "正负证据分别列出 (UAI-FR-CONF-002)",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-FR-CONF-001~003",
        "kpi_link": "Confidence Calibration (KPI-12)",
    },

    # ============================================================
    # UC-09: 批量资产处理
    # ============================================================
    {
        "id": "UC-09-E2E",
        "name": "UC-09 E2E: 批量资产处理 (≥ 10)",
        "category": "scenario",
        "uc": "UC-09",
        "traces": ["UAI-REQ-§11 UC-09", "UAI-NFR-PERF-002"],
        "objective": "Pipeline 工程师批量提交资产, 异步获取结构与 Rig 结果。",
        "preconditions": ["≥ 10 个 .obj fixture", "uai batch-submit 可用"],
        "steps": [
            "uai batch-submit <dir>",
            "uai status <run_id> 轮询",
        ],
        "expected": [
            "10 个 run_id 返回",
            "总耗时 < 30 min (PoC, Mock Provider)",
            "无资产丢失, 无 OOM",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-NFR-PERF-002, UAI-UT-CASE-124",
        "kpi_link": "Throughput (assets/sec)",
    },

    # ============================================================
    # 降级路径 E2E
    # ============================================================
    {
        "id": "DEG-LLM",
        "name": "降级 E2E: LLM 不可用, 规则驱动假设",
        "category": "degraded",
        "uc": "UC-02 (降级路径)",
        "traces": ["UAI-BD-RISK-001", "UAI-DD-SEQ-§5.2", "PoC-EXIT-003"],
        "objective": "LLM 超时/失败, 系统降级至 GrammarRuleEngine 规则驱动假设, 不崩溃, 不虚报置信度。",
        "preconditions": [
            "Mock LLM 配置 timeout=true (UAI-MOCK-001 Part C.1 mode=Timeout)",
            "FIX-001",
        ],
        "steps": ["uai submit", "uai result"],
        "expected": [
            "Run 不挂起/不崩溃",
            "degraded_mode_flags 含 LlmDegraded",
            "仍产出 hypotheses (基于规则驱动, 主+备选)",
            "Confidence 合理降权 (LlmDegraded 0.5x)",
        ],
        "mocks": "UAI-MOCK-001 (LLM mode=Timeout)",
        "covers": "UAI-BD-RISK-001, UAI-ERR-002, UAI-DD-SEQ-§5.2, PoC-EXIT-003",
        "kpi_link": "Degraded Mode Hit Rate, LLM Self-Conf Calibration (空时降权)",
    },
    {
        "id": "DEG-PHY",
        "name": "降级 E2E: Physics 不可用, validation_skipped",
        "category": "degraded",
        "uc": "UC-03 (降级路径)",
        "traces": ["UAI-BD-RISK-005", "UAI-DD-SEQ-§5.2", "PoC-EXIT-004"],
        "objective": "Physics 引擎不可用, 系统标记 validation_skipped=true, Confidence 降权, 不虚报。",
        "preconditions": [
            "Mock Physics 配置 unavailable",
            "FIX-001",
        ],
        "steps": ["uai submit", "uai result"],
        "expected": [
            "validation_reports[].validation_skipped=true",
            "overall_pass=null (非 false)",
            "degraded_mode_flags 含 PhysicsSkipped",
            "Confidence 降权 (PhysicsSkipped 0.5x)",
        ],
        "mocks": "UAI-MOCK-001 (Physics unavailable)",
        "covers": "UAI-BD-RISK-005, UAI-ERR-002, UAI-DD-SEQ-§5.2, PoC-EXIT-004",
        "kpi_link": "Degraded Mode Hit Rate",
    },
    {
        "id": "DEG-RETRIEVAL",
        "name": "降级 E2E: Vector/Graph Store 不可用, LLM 仍可基于规则生成",
        "category": "degraded",
        "uc": "UC-04 (降级路径)",
        "traces": ["UAI-NFR-EXT-001", "UAI-DD-SEQ-§5.2"],
        "objective": "Vector/Graph 不可用, 系统降级至无相似案例的 LLM 假设生成。",
        "preconditions": [
            "Mock Vector + Graph Store unavailable",
            "FIX-001",
        ],
        "steps": ["uai submit", "uai result"],
        "expected": [
            "similar_patterns 为空 (或部分空)",
            "degraded_mode_flags 含 RetrievalSkipped 或 GraphMatchSkipped",
            "链路继续, LLM 假设仍产出",
        ],
        "mocks": "UAI-MOCK-001 (Vector+Graph unavailable)",
        "covers": "UAI-NFR-EXT-001, UAI-ERR-002",
        "kpi_link": "— (韧性)",
    },
    {
        "id": "DEG-DCC-RPA",
        "name": "降级 E2E: DCC Native 缺失, RPA 兜底 (V1+)",
        "category": "degraded-v1+",
        "uc": "— (V1+)",
        "traces": ["UAI-DD-DCC-000", "UAI-DD-DCC-002", "UAI-DD-§11.5.5"],
        "objective": "目标 DCC 无 Native 绑定, 系统回退到 RPA 通道并标记降级。",
        "preconditions": [
            "目标 DCC=Legacy (无 Native, 有 RPA profile)",
            "RPA 通道显式启用",
        ],
        "steps": ["uai export --via-dcc Legacy"],
        "expected": [
            "Native 不可用 → 自动选 RPA channel",
            "degraded_mode_flags 含 DccRpaFallbackUsed",
            "操作执行成功 (StateVerifier 验证)",
        ],
        "mocks": "UAI-MOCK-001 (DCC Native unavailable, RPA available)",
        "covers": "UAI-DD-DCC-000, UAI-DD-DCC-002",
        "kpi_link": "DCC 兼容性 (内部)",
    },
    {
        "id": "DEG-RPA-DISABLED",
        "name": "降级 E2E: DCC RPA 默认禁用, 显式启用后生效 (V1+)",
        "category": "degraded-v1+",
        "uc": "— (V1+)",
        "traces": ["UAI-DD-DCC-004", "UAI-§11.5.5"],
        "objective": "RPA 通道未显式启用时, 不应被激活; 显式启用后才生效 (避免静默操控 UI)。",
        "preconditions": [
            "RPA 未在 config 启用",
            "目标 DCC=Legacy",
        ],
        "steps": [
            "uai export --via-dcc Legacy (无 enable flag)",
            "uai export --via-dcc Legacy --enable-rpa",
        ],
        "expected": [
            "第一次: Unsupported(reason: rpa_disabled)",
            "第二次: 成功, degraded_mode_flags 含 DccRpaFallbackUsed",
        ],
        "mocks": "无",
        "covers": "UAI-DD-DCC-004 (默认禁用)",
        "kpi_link": "— (安全)",
    },

    # ============================================================
    # 性能 / 基准
    # ============================================================
    {
        "id": "PERF-01",
        "name": "性能: 单资产 E2E 延迟 (含 Mock 物理)",
        "category": "performance",
        "uc": "—",
        "traces": ["UAI-NFR-PERF-001", "UAI-REQ-OI-01"],
        "objective": "单资产 (FIX-001) 端到端延迟 P95 < 60s (PoC, Mock 物理)。",
        "preconditions": ["FIX-001", "Mock 全开"],
        "steps": ["uai submit + uai result × 30 次", "记录每次 end_at - start_at"],
        "expected": ["P50, P95, P99 记录; P95 < 60s (PoC 目标)"],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-NFR-PERF-001",
        "kpi_link": "End-to-end Latency",
    },
    {
        "id": "PERF-02",
        "name": "性能: 批量 (50 资产) 吞吐",
        "category": "performance",
        "uc": "UC-09",
        "traces": ["UAI-NFR-PERF-002", "UAI-REQ-OI-01"],
        "objective": "批量 50 资产总耗时 < 30 min, 内存峰值 < 阈值。",
        "preconditions": ["50 个 .obj fixture (size 中等)"],
        "steps": ["uai batch-submit <dir> × 3 次", "记录 throughput (assets/sec)"],
        "expected": ["throughput 记录; 内存峰值 < 阈值 (由 PoC 实测)"],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-NFR-PERF-002",
        "kpi_link": "Throughput, Memory Peak",
    },
    {
        "id": "PERF-03",
        "name": "性能: 大网格 (1M 顶点) 处理能力",
        "category": "performance",
        "uc": "—",
        "traces": ["UAI-NFR-PERF-001"],
        "objective": "处理 1M 顶点的大网格, 不崩溃, 内存峰值可控。",
        "preconditions": ["合成 1M 顶点 fixture"],
        "steps": ["uai submit large_mesh.obj", "监控内存"],
        "expected": [
            "不崩溃; 内存峰值 < 16 GB (建议阈值, PoC 实测调整)",
            "可产出结果 (PartGraph + 至少 1 假设)",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-NFR-PERF-001",
        "kpi_link": "Large Mesh Throughput",
    },
    {
        "id": "PERF-04",
        "name": "性能: 24h Soak 稳定性",
        "category": "performance",
        "uc": "—",
        "traces": ["UAI-NFR-PERF-005 (Rust 性能特性)", "稳定性"],
        "objective": "24h 持续低负载运行, 内存无泄漏, 处理耗时稳定。",
        "preconditions": ["持续 fixture 集; 监控工具 (heaptrack/valgrind)"],
        "steps": ["24h 持续跑小批量处理", "采样内存 + 耗时"],
        "expected": [
            "无内存泄漏 (heap profile)",
            "P99 延迟无显著劣化 (漂移 < 10%)",
            "无挂起/死锁",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-NFR-PERF-005 (稳定性)",
        "kpi_link": "Memory Stability Index",
    },
    {
        "id": "PERF-05",
        "name": "性能: 并行几何/拓扑处理加速比",
        "category": "performance",
        "uc": "—",
        "traces": ["UAI-NFR-PERF-003", "UAI-DD-NFR-001"],
        "objective": "并行模式相对串行有显著加速, 加速比符合预期 (≥ 4x on 8 cores)。",
        "preconditions": ["大 fixture", "硬件: 8+ cores"],
        "steps": ["对比并行 vs 串行 extract_geometry 时间"],
        "expected": ["加速比 ≥ 4x (8 cores)", "结果一致 (无并行副作用)"],
        "mocks": "无",
        "covers": "UAI-NFR-PERF-003",
        "kpi_link": "Parallel Speedup",
    },

    # ============================================================
    # 安全
    # ============================================================
    {
        "id": "SEC-01",
        "name": "安全: 输入校验 (畸形资产不崩溃)",
        "category": "security",
        "uc": "—",
        "traces": ["UAI-NFR-SEC-001", "UAI-ERR-001"],
        "objective": "对畸形/恶意构造的资产, 系统不 panic, 返回结构化错误。",
        "preconditions": [
            "10+ 个畸形 fixture: 空文件 / 非 mesh / 巨大坐标 / 非 ASCII 路径 / 路径穿越",
        ],
        "steps": ["uai submit × 10"],
        "expected": [
            "全部返回结构化错误 (IngestError 等)",
            "无 panic, 无 stack trace 暴露给用户",
            "无文件读取越界 (路径穿越拦截)",
        ],
        "mocks": "无",
        "covers": "UAI-NFR-SEC-001, UAI-ERR-001",
        "kpi_link": "— (健壮性)",
    },
    {
        "id": "SEC-02",
        "name": "安全: 凭据隔离 (LLM/云服务 key 不进日志/响应)",
        "category": "security",
        "uc": "—",
        "traces": ["UAI-NFR-SEC-002", "UAI-DD-NFR-004"],
        "objective": "LLM/云服务调用凭据不进入日志、ProcessingRun、Response 任何字段。",
        "preconditions": ["config 含 OPENAI_API_KEY 等"],
        "steps": [
            "跑一次完整链路, 抓取所有日志/Response/Evidence",
            "grep API_KEY 检查",
        ],
        "expected": [
            "日志中无 OPENAI_API_KEY=... 等明文",
            "Response JSON 中无凭据字段",
            "Evidence/ProcessingRun 结构无凭据字段",
        ],
        "mocks": "无 (真实密钥)",
        "covers": "UAI-NFR-SEC-002, UAI-DD-NFR-004",
        "kpi_link": "— (合规)",
    },
    {
        "id": "SEC-03",
        "name": "安全: 本地数据默认不外传 (UAI-NFR-SEC-003)",
        "category": "security",
        "uc": "—",
        "traces": ["UAI-NFR-SEC-003"],
        "objective": "Local-first 模式下, 资产几何数据默认不离开本机, 除非显式配置。",
        "preconditions": [
            "Mock 网络监控 (egress detection)",
            "默认配置 (无云端 Provider)",
        ],
        "steps": ["uai submit × 5", "监控网络出口"],
        "expected": [
            "无出网请求 (除本地)",
            "若需 LLM 走云端, 须显式 --enable-cloud-llm flag",
        ],
        "mocks": "无",
        "covers": "UAI-NFR-SEC-003",
        "kpi_link": "— (隐私)",
    },
    {
        "id": "SEC-04",
        "name": "安全: HTTP API 认证 (V1+)",
        "category": "security-v1+",
        "uc": "— (V1+)",
        "traces": ["UAI-NFR-SEC-002", "UAI-API-001~005 (网络化)"],
        "objective": "HTTP API 须认证, 无 token 拒绝, 过期 token 拒绝。",
        "preconditions": ["HTTP server 启动 (V1+)"],
        "steps": [
            "无 token: GET /v1/runs/1",
            "过期 token: GET /v1/runs/1",
            "有效 token: GET /v1/runs/1",
        ],
        "expected": [
            "无: 401",
            "过期: 401",
            "有效: 200",
        ],
        "mocks": "Mock Auth provider",
        "covers": "UAI-NFR-SEC-002, UAI-UT-CASE-164",
        "kpi_link": "— (安全)",
    },
    {
        "id": "SEC-05",
        "name": "安全: 限流 (Rate Limiting) (V1+)",
        "category": "security-v1+",
        "uc": "— (V1+)",
        "traces": ["UAI-NFR-SEC-002"],
        "objective": "HTTP API 限流生效, 持续高频请求返回 429。",
        "preconditions": ["HTTP server 启动", "rate_limit=100 req/s"],
        "steps": ["200 个 GET /v1/runs/1 在 1s 内"],
        "expected": ["前 ~100 个 200, 之后 429"],
        "mocks": "无",
        "covers": "UAI-NFR-SEC-002, UAI-UT-CASE-165",
        "kpi_link": "— (安全)",
    },

    # ============================================================
    # 兼容性
    # ============================================================
    {
        "id": "COMPAT-01",
        "name": "兼容性: 输入类型矩阵 (Static Mesh 主, V1+ 扩展)",
        "category": "compatibility",
        "uc": "—",
        "traces": ["UAI-REQ-附录A.1"],
        "objective": "对每种支持输入类型, 端到端可跑通。",
        "preconditions": [
            "各类型 fixture: Static Mesh (MVP), Point Cloud / Mesh Sequence (V1), Video (V1+), 3DGS (Research)",
        ],
        "steps": ["uai submit × N (每种类型)"],
        "expected": [
            "Static Mesh: 100% 跑通",
            "Point Cloud / Mesh Sequence: ≥ 80% 跑通 (V1)",
            "Video / 3DGS: 至少能解析 (V1+/Research)",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-REQ-附录A.1",
        "kpi_link": "Input Type Coverage",
    },
    {
        "id": "COMPAT-02",
        "name": "兼容性: 输出原语矩阵 (Rigid MVP, Soft V1+)",
        "category": "compatibility",
        "uc": "—",
        "traces": ["UAI-REQ-附录A.2", "UAI-FR-RIG-001"],
        "objective": "对每种支持的输出原语, 端到端可产出。",
        "preconditions": [
            "各类原语 DSL fixture: Bone/Rigid/Hinge/Ball (MVP), Muscle/Tendon/Cable/Soft (V1+), Retarget (V1+ Research)",
        ],
        "steps": ["uai submit + export × N"],
        "expected": [
            "MVP 原语 100% 产出",
            "V1+ 原语: Universal Rig Graph 含该原语节点; 导出可被 DCC 读取 (Mock DCC session 验证)",
        ],
        "mocks": "UAI-MOCK-001",
        "covers": "UAI-REQ-附录A.2, UAI-FR-RIG-001",
        "kpi_link": "Output Primitive Coverage",
    },
    {
        "id": "COMPAT-03",
        "name": "兼容性: DCC 软件矩阵 (V1+)",
        "category": "compatibility-v1+",
        "uc": "— (V1+)",
        "traces": ["UAI-DD-DCC-001", "UAI-API-005"],
        "objective": "对每个目标 DCC 软件, 至少 1 个 happy path 通过。",
        "preconditions": [
            "Mock DCC sessions: Maya, Blender, Houdini, C4D, Unreal, 3ds Max, Legacy (RPA only)",
        ],
        "steps": ["uai export --via-dcc <DCC> × N"],
        "expected": [
            "每个 DCC 至少 1 happy path 通过",
            "无 Native 绑定的 DCC 自动回退 RPA (若有 profile)",
            "无 Native 无 RPA 的 DCC 返回 Unsupported",
        ],
        "mocks": "UAI-MOCK-001 (DCC Native/RPA Mock)",
        "covers": "UAI-DD-DCC-002, UAI-DD-DCC-003",
        "kpi_link": "DCC Coverage (内部)",
    },

    # ============================================================
    # 可用性 / 可观测性
    # ============================================================
    {
        "id": "UX-01",
        "name": "可用性: 错误信息友好性 (无 stack trace 暴露)",
        "category": "usability",
        "uc": "—",
        "traces": ["UAI-NFR-OBS-001", "UAI-ERR-003"],
        "objective": "CLI 错误信息对艺术家友好, 含问题类别 + 修复建议。",
        "preconditions": ["10 个常见错误场景"],
        "steps": ["触发各错误", "捕获 stderr + 退出码"],
        "expected": [
            "无 panic / stack trace",
            "错误信息含 what (问题) + why (原因) + how (建议)",
            "退出码: 0 成功, 1 输入错误, 2 内部错误, 3 验证失败 (建议)",
        ],
        "mocks": "无",
        "covers": "UAI-NFR-OBS-001, UAI-ERR-003, UAI-UT-CASE-129",
        "kpi_link": "— (UX)",
    },
    {
        "id": "UX-02",
        "name": "可观测性: stage_timeline 完整性",
        "category": "observability",
        "uc": "—",
        "traces": ["UAI-NFR-OBS-002", "UAI-DD-NFR-003"],
        "objective": "ProcessingRun.stage_timeline 完整记录实际参与的所有阶段, 满足 UAI-NFR-OBS-002 可追溯性。",
        "preconditions": ["任意 run"],
        "steps": ["检查 stage_timeline 字段"],
        "expected": [
            "stage_timeline 阶段 1-10 中实际参与的阶段均有记录",
            "每阶段含 start_at, end_at, status, warnings[]",
            "降级模式时 degraded_mode_flags 准确",
        ],
        "mocks": "无",
        "covers": "UAI-NFR-OBS-002, UAI-DD-NFR-003, PoC-EXIT-006",
        "kpi_link": "Trace Completeness",
    },
    {
        "id": "UX-03",
        "name": "可观测性: 日志结构化 (JSON 格式)",
        "category": "observability",
        "uc": "—",
        "traces": ["UAI-NFR-OBS-001", "UAI-DD-OPS-001"],
        "objective": "关键处理阶段输出结构化日志, 可关联到具体资产/假设 ID。",
        "preconditions": ["运行 uai submit"],
        "steps": ["检查 stdout/stderr 日志格式"],
        "expected": [
            "日志为 JSON 格式 (key-value)",
            "含 run_id, asset_id, hypothesis_id 字段",
            "可被 ELK / Loki 解析",
        ],
        "mocks": "无",
        "covers": "UAI-NFR-OBS-001",
        "kpi_link": "Log Parsability",
    },
    {
        "id": "UX-04",
        "name": "可用性: CLI 帮助文本完整",
        "category": "usability",
        "uc": "—",
        "traces": ["UAI-API-004 (CLI)"],
        "objective": "CLI --help 输出完整, 含所有子命令与示例。",
        "preconditions": ["uai --help"],
        "steps": ["uai --help; uai submit --help; 等"],
        "expected": [
            "每个子命令 --help 含 usage, args, options, examples",
            "全局 --version 输出版本",
        ],
        "mocks": "无",
        "covers": "UAI-API-004",
        "kpi_link": "— (DX)",
    },
]


# ============================================================
# 追踪矩阵
# ============================================================
TRACE_MATRIX = {
    "purpose": "将 ST-CASE 与业务场景/验收标准/需求/UC/KPI 追踪, 用于业务验收审计与覆盖完整性。",
    "by_scenario_type": [
        ("acceptance (AC-01~08)", "ST-AC-01~08"),
        ("E2E scenario (UC-01~09)", "ST-UC-01~09"),
        ("降级 E2E", "ST-DEG-LLM, DEG-PHY, DEG-RETRIEVAL, DEG-DCC-RPA, DEG-RPA-DISABLED"),
        ("性能", "ST-PERF-01~05"),
        ("安全", "ST-SEC-01~05"),
        ("兼容性", "ST-COMPAT-01~03"),
        ("可用性/可观测性", "ST-UX-01~04"),
    ],
    "by_requirement": [
        ("UAI-REQ-§37 AC-01", "ST-AC-01"),
        ("UAI-REQ-§37 AC-02", "ST-AC-02 (★ UAI-FR-TOP-006 验收)"),
        ("UAI-REQ-§37 AC-03", "ST-AC-03"),
        ("UAI-REQ-§37 AC-04", "ST-AC-04 (KPI: Physics Stability)"),
        ("UAI-REQ-§37 AC-05", "ST-AC-05"),
        ("UAI-REQ-§37 AC-06", "ST-AC-06 (UAI-NFR-GEN/RUST)"),
        ("UAI-REQ-§37 AC-07", "ST-AC-07 (UAI-FR-LEARN-002)"),
        ("UAI-REQ-§37 AC-08", "ST-AC-08 (UAI-REQ-§39 MVP)"),
        ("UAI-REQ-§11 UC-01", "ST-UC-01"),
        ("UAI-REQ-§11 UC-02", "ST-UC-02"),
        ("UAI-REQ-§11 UC-03", "ST-UC-03"),
        ("UAI-REQ-§11 UC-04", "ST-UC-04"),
        ("UAI-REQ-§11 UC-05", "ST-UC-05"),
        ("UAI-REQ-§11 UC-06", "ST-UC-06"),
        ("UAI-REQ-§11 UC-07 (V1+)", "ST-UC-07"),
        ("UAI-REQ-§11 UC-08", "ST-UC-08"),
        ("UAI-REQ-§11 UC-09", "ST-UC-09"),
        ("UAI-REQ-§39 MVP Scope", "ST-AC-08, ST-UC-01~09"),
        ("UAI-REQ-§10 Journey A", "ST-UC-01"),
        ("UAI-REQ-§10 Journey B", "ST-UC-07 (V1+)"),
        ("UAI-NFR-PERF-001~005", "ST-PERF-01~05"),
        ("UAI-NFR-SEC-001~003", "ST-SEC-01~05"),
        ("UAI-NFR-OBS-001~003", "ST-UX-02, UX-03"),
        ("UAI-REQ-附录A.1 (输入类型)", "ST-COMPAT-01"),
        ("UAI-REQ-附录A.2 (输出原语)", "ST-COMPAT-02"),
        ("UAI-API-001~005 (V1+ 网络化)", "ST-SEC-04, SEC-05"),
        ("UAI-DD-DCC-000~004", "ST-DEG-DCC-RPA, DEG-RPA-DISABLED, COMPAT-03"),
        ("UAI-POC-EXIT-001", "ST-AC-08"),
        ("UAI-POC-EXIT-002", "ST-AC-02"),
        ("UAI-POC-EXIT-003", "ST-DEG-LLM"),
        ("UAI-POC-EXIT-004", "ST-DEG-PHY"),
        ("UAI-POC-EXIT-006", "ST-UX-02"),
    ],
    "by_kpi": [
        ("KPI-01 Structural Decomposition Accuracy", "ST-UC-01, AC-08"),
        ("KPI-02 Joint Discovery Accuracy", "ST-AC-02, UC-07"),
        ("KPI-03 Joint Position Error", "ST-UC-02 (后续量化)"),
        ("KPI-04 Joint Axis Error", "ST-UC-02 (后续量化)"),
        ("KPI-05 DOF Accuracy", "ST-UC-02 (后续量化)"),
        ("KPI-06 Skinning Quality", "ST-UC-02 (后续量化)"),
        ("KPI-07 Deformation Error", "ST-UC-03 (后续量化)"),
        ("KPI-08 Penetration Rate", "ST-AC-04"),
        ("KPI-09 Volume Preservation", "ST-AC-04"),
        ("KPI-10 Physics Stability", "ST-AC-04, UC-03"),
        ("KPI-11 Unknown Category Generalization", "ST-AC-01 ★"),
        ("KPI-12 Confidence Calibration", "ST-AC-03, UC-08"),
        ("KPI-13 Human Correction Time", "ST-UC-05, AC-05"),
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
    out.append(f"| **poc_phase** | {s['mock_strategy']['poc_phase']} |")
    out.append(f"| **v1_phase** | {s['mock_strategy']['v1_phase']} |")
    out.append(f"| **fixture** | {s['mock_strategy']['fixture']} |")
    out.append(f"| **scenario_runner** | {s['mock_strategy']['scenario_runner']} |")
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
    out.append("### 2.7 执行模式")
    out.append("")
    out.append(s["execution_mode"])
    out.append("")
    return "\n".join(out)


def render_infra_section(s):
    out = ["### 测试设施架构", "", s["st_harness_dir"], ""]
    out.append("### 各组件")
    out.append("")
    out.append("| 设施 | 描述 |")
    out.append("|---|---|")
    for k, v in s.items():
        if k == "st_harness_dir":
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
    out.append("### 7.3 CI Weekly")
    out.append("")
    for item in q["ci_weekly"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.4 发布前门禁")
    out.append("")
    for item in q["pre_release"]:
        out.append(f"- {item}")
    out.append("")
    out.append("### 7.5 度量采集")
    out.append("")
    out.append("| 指标 | 用途 |")
    out.append("|---|---|")
    for m in q["metrics_collected"]:
        out.append(f"| `{m}` | 持续观察, 趋势分析 |")
    out.append("")
    return "\n".join(out)


def render_scenario(s):
    out = []
    out.append(f"### {s['id']}: {s['name']}")
    out.append("")
    out.append(f"**类别**: {s['category']}")
    out.append("")
    if s.get("uc"):
        out.append(f"**关联 UC**: {s['uc']}")
        out.append("")
    out.append(f"**关联追踪**: {', '.join(s['traces'])}")
    out.append("")
    out.append(f"**测试目标**: {s['objective']}")
    out.append("")
    out.append("**前置条件**:")
    for p in s["preconditions"]:
        out.append(f"- {p}")
    out.append("")
    out.append("**测试步骤**:")
    for i, step in enumerate(s["steps"], 1):
        out.append(f"{i}. {step}")
    out.append("")
    out.append("**期望结果**:")
    for e in s["expected"]:
        out.append(f"- {e}")
    out.append("")
    out.append(f"**Mock 策略**: {s['mocks']}")
    out.append("")
    out.append(f"**覆盖需求**: {s['covers']}")
    out.append("")
    if s.get("kpi_link"):
        out.append(f"**关联 KPI**: {s['kpi_link']}")
        out.append("")
    return "\n".join(out)


def render_trace_matrix(t):
    out = []
    out.append("### 10.1 按场景类型追踪")
    out.append("")
    out.append(t["purpose"])
    out.append("")
    out.append("| 场景类型 | 覆盖用例 |")
    out.append("|---|---|")
    for s, cases in t["by_scenario_type"]:
        out.append(f"| {s} | {cases} |")
    out.append("")
    out.append("### 10.2 按需求追踪")
    out.append("")
    out.append("| 需求 ID | 覆盖用例 |")
    out.append("|---|---|")
    for req, cases in t["by_requirement"]:
        out.append(f"| `{req}` | {cases} |")
    out.append("")
    out.append("### 10.3 按 KPI 追踪")
    out.append("")
    out.append("| KPI | 覆盖用例 |")
    out.append("|---|---|")
    for k, cases in t["by_kpi"]:
        out.append(f"| {k} | {cases} |")
    out.append("")
    return "\n".join(out)


def build_document():
    """按 IPA 共通フレーム2013 システムテスト过程 (4.8) 编制文档结构。"""
    parts = []

    # === § 文档头部 ===
    parts.append(render_doc_header(
        doc_id="UAI-ST-001",
        version=META['version'],
        status=META['status'],
        date=META['date'],
    ))

    # === §0 文档管理信息 ===
    parts.append(render_section_zero(
        doc_id="UAI-ST-001",
        version=META['version'],
        upstream_docs=META['upstream_docs'],
        terms=False,
        author=META['author'],
    ))

    # === §1 目的 ===
    parts.append("## 1. 目的\n")
    parts.append(f"{META['purpose']}\n")
    parts.append("本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システムテスト过程」编制, "
                 "不描述测试代码实现, 只定义\"业务/验收/非功能维度的测试设计、合格标准\"。\n")
    parts.append("---\n")

    # === §2 对象范围 ===
    parts.append(render_scope_section(
        scope_in=META['scope_in'],
        scope_out=META['scope_out'],
        non_goals=META['non_goals'],
    ))

    # === §3 用语定义 ===
    ST_TERMS = [
        {"term": "业务场景 (業務シナリオ)", "def": "按 Use Case / User Journey 端到端描述用户视角的完整行为, 是系统测试的核心组织单元。"},
        {"term": "验收测试 (受け入れテスト)", "def": "对应 UAI-REQ-001 §37 AC-01~08 的硬性验收门禁, 由业务方与 QA 共同签字。"},
        {"term": "KPI 基线", "def": "性能/准确率等度量指标在 PoC 阶段首次实测建立的基线值, 后续版本对照回归。"},
        {"term": "降级路径 (Degraded Path)", "def": "Provider 不可用时系统切换的显式运行模式 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed), 非错误状态。"},
        {"term": "Soak Test", "def": "24h+ 持续低负载运行, 用于检测内存泄漏/性能漂移/死锁等稳定性问题。"},
        {"term": "Chaos Test (混沌测试)", "def": "故障注入测试, 随机让 Provider 失败, 验证系统韧性。"},
        {"term": "Provider 切换回归 (Mock↔Real)", "def": "Mock 与真实 Provider 行为等价性验证, 验证 UAI-NFR-EXT-001 架构不变性。"},
    ]
    parts.append(render_terms_section(ST_TERMS))

    # === §4 前提条件·制约条件 ===
    parts.append(render_assumptions_constraints(
        preconditions=[
            "上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認。",
            "UAI-UT-001 + UAI-IT-001 已通过 CI 必过门禁。",
            "UAI-MOCK-001 完整 Mock 项目已实现, ScenarioRunner 可扩展支持 ST 多场景编排。",
            "ST 专用 fixture (批量/极端规模/已知基线) 已准备。",
            "V1+ 测试需 DCC Mock session (Maya/Blender/Houdini/C4D/Unreal 等) 可用。",
        ],
        constraints=[
            "PoC 阶段 ST 须以 CLI 子进程方式调用 uai-cli (而非进程内调用), 以验证完整 CLI 入口行为 (含退出码/stdout/stderr)。",
            "ST 须在独立的 test env 运行, 每次用例初始化独立 in-memory store, 不跨用例污染。",
            "性能基线阈值由 PoC 阶段实测建立, 不得直接套用其他项目数值。",
            "业务方签字门禁: AC-01~08 全部通过, 方可发布; 任意一条不通过, 阻止发布。",
            "Soak/Chaos 等长时测试 (24h) 不得阻塞 PR/CI 主流程, 仅 weekly 跑。",
        ],
        assumptions=[
            "A-ST-01: UAI-MOCK-001 的 Mock Provider 行为可代表 PoC 阶段所有外部依赖, 真实 Provider 接入后仅替换实现, 不修改调用方。",
            "A-ST-02: CLI/HTTP 入口的子进程测试可代表真实部署行为 (无 OS 层面兼容性问题)。",
            "A-ST-03: 性能基线在 PoC 实测后, V1+ 持续回归, 阈值由架构师最终签字。",
        ],
    ))

    # === §5 测试策略 ===
    parts.append("## 5. 测试策略\n")
    parts.append(render_strategy_section(TEST_STRATEGY))
    parts.append("\n---\n")

    # === §6 业务场景 ===
    parts.append("## 6. 业务场景 (业务シナリオ)\n")
    parts.append("本节针对 UAI-REQ-001 §11 定义的 9 个 Use Case (UC-01~09) 与 §10 User Journey 逐一定义 E2E 场景测试。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] in ("scenario", "scenario-v1+"):
            parts.append(render_scenario(s))
            parts.append("\n---\n")

    # === §7 验收测试 (AC-01~08) ===
    parts.append("## 7. 验收测试 (受け入れテスト)\n")
    parts.append("本节针对 UAI-REQ-001 §37 定义的 8 条验收标准 (AC-01~08) 逐一定义系统级验收测试。验收测试由业务方与 QA 共同签字。\n")
    parts.append("**AC 是 ST 的硬性门禁, 不通过任意一条, 系统不得发布。**\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] == "acceptance":
            parts.append(render_scenario(s))
            parts.append("\n---\n")

    # === §8 非功能要件测试 ===
    parts.append("## 8. 非功能要件测试\n")
    parts.append("本节覆盖性能、安全、兼容性、可用性四类非功能要件, 全部对应 UAI-NFR-* 需求。\n")
    parts.append("### 8.1 性能测试\n")
    parts.append("性能基线由 PoC 阶段建立, V1+ 持续回归。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] == "performance":
            parts.append(render_scenario(s))
    parts.append("\n### 8.2 安全测试\n")
    parts.append("覆盖 UAI-NFR-SEC-001~003 + V1+ 网络层安全。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] in ("security", "security-v1+"):
            parts.append(render_scenario(s))
    parts.append("\n### 8.3 兼容性测试\n")
    parts.append("覆盖输入类型矩阵、输出原语矩阵、DCC 软件矩阵 (V1+)。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] in ("compatibility", "compatibility-v1+"):
            parts.append(render_scenario(s))
    parts.append("\n### 8.4 可用性与可观测性测试\n")
    parts.append("覆盖 UAI-NFR-OBS-001~003 + UX 体验。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] in ("usability", "observability"):
            parts.append(render_scenario(s))
    parts.append("\n---\n")

    # === §9 降级路径 E2E ===
    parts.append("## 9. 降级路径 E2E\n")
    parts.append("降级路径是 R-01/R-07 风险的核心验证。本节针对 LLM/Physics/Retrieval/DCC 的不可用场景, 验证系统韧性。\n")
    for s in BUSINESS_SCENARIOS:
        if s["category"] in ("degraded", "degraded-v1+"):
            parts.append(render_scenario(s))
    parts.append("\n---\n")

    # === §10 测试环境 ===
    parts.append("## 10. 测试环境\n")
    parts.append("### 10.1 与 UT/IT 的分工")
    parts.append("")
    parts.append("| 维度 | 单元测试 (UAI-UT-001) | 集成测试 (UAI-IT-001) | 系统测试 (本文档) |")
    parts.append("|---|---|---|---|")
    parts.append("| 测试对象 | 模块内部函数 | 模块间接口 + 数据流 | 端到端业务场景 + 验收 + 非功能 |")
    parts.append("| Mock 范围 | 外部 Provider + 跨模块 | 仅外部 Provider | PoC 全 Mock, V1+ 逐步真实 |")
    parts.append("| 执行入口 | 进程内 #[test] | 进程内 #[test] | CLI 子进程 / HTTP server |")
    parts.append("| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |")
    parts.append("| 数量 | 170 条 | 92 条 | 38 场景 (含多 Step) |")
    parts.append("| 执行时间 | < 5 min | < 30 min | 小时级 (含 E2E 链路) |")
    parts.append("")
    parts.append("### 10.2 测试设施")
    parts.append("")
    parts.append(render_infra_section(TEST_INFRA))
    parts.append("\n---\n")

    # === §11 测试数据 ===
    parts.append("## 11. 测试数据\n")
    parts.append("| 类别 | 来源 | 存储 | 用途 |")
    parts.append("|---|---|---|---|")
    parts.append("| 基础 fixture | UAI-MOCK-001 FIX-001~005 | `tests/fixtures/` | UC-01~09 |")
    parts.append("| 批量 fixture | 第三方公开数据集 + 手工 | `tests/fixtures/batch/` | UC-09, PERF-02 |")
    parts.append("| 大规模 fixture | 合成 | `tests/fixtures/extreme/` | PERF-03 |")
    parts.append("| V1+ 多类型 fixture | 第三方 + 手工 | `tests/fixtures/v1_plus/<type>/` | COMPAT-01 |")
    parts.append("| 兼容性 DCC mock | UAI-MOCK-001 DCC 部分 | in-process | COMPAT-03, DEG-DCC-* |")
    parts.append("| 已知基线结果 | PoC 实测 | `tests/fixtures/baseline/` | 回归对比 |")
    parts.append("\n---\n")

    # === §12 完了基准 ===
    parts.append("## 12. 完了基准 (Acceptance Criteria / KPI)\n")
    parts.append(render_quality_gates(QUALITY_GATES))
    parts.append("\n---\n")

    # === §13 CI/CD 集成 ===
    parts.append("## 13. CI/CD 集成\n")
    parts.append("| 触发点 | 执行的测试 | 失败处理 |")
    parts.append("|---|---|---|")
    parts.append("| PR 推送 | ST fast (AC-01~08 + UC-01~09 happy path) | 阻止 merge |")
    parts.append("| 合并到 main | ST fast + 降级路径 E2E | 邮件告警 |")
    parts.append("| 每日 02:00 | ST full + 性能基准 + DCC 兼容性矩阵 | 周报汇总 |")
    parts.append("| 每周日 03:00 | ST weekly (soak/chaos/compat 全矩阵) | 周报汇总 |")
    parts.append("| 发布 tag | ST full + V1+ 全部 + 业务方验收签字 | 阻止发布 |")
    parts.append("")
    parts.append("CI 配置示例 (`.github/workflows/system.yml`):")
    parts.append("```yaml")
    parts.append("system-test:")
    parts.append("  runs-on: ubuntu-latest")
    parts.append("  needs: [unit, integration]")
    parts.append("  steps:")
    parts.append("    - uses: actions/checkout@v4")
    parts.append("    - run: cargo build --release")
    parts.append("    - run: ./target/release/uai-cli submit --batch tests/fixtures/batch/")
    parts.append("    - run: ./scripts/st_runner.py --scenarios AC-01..AC-08,UC-01..UC-09")
    parts.append("    - run: ./scripts/st_runner.py --scenarios DEG-LLM,DEG-PHY --mock-fail")
    parts.append("    - run: ./scripts/st_runner.py --scenarios PERF-01,PERF-02 --report")
    parts.append("    - uses: actions/upload-artifact@v3")
    parts.append("      with:")
    parts.append("        name: st-report")
    parts.append("        path: reports/st/")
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
    parts.append("| AC-01~08 全部覆盖 | ✅ | §7 共 8 用例 |")
    parts.append("| UC-01~09 + Journey A/B 覆盖 | ✅ | §6 共 9 用例 |")
    parts.append("| 降级路径 E2E (LLM/Physics/Retrieval/DCC) | ✅ | §9 共 5 用例 |")
    parts.append("| 性能基准 (延迟/吞吐/soak/parallel) | ✅ | §8.1 共 5 用例 |")
    parts.append("| 安全 (输入/凭据/网络/认证/限流) | ✅ | §8.2 共 5 用例 |")
    parts.append("| 兼容性 (输入/输出/DCC 矩阵) | ✅ | §8.3 共 3 用例 |")
    parts.append("| 可用性/可观测性 | ✅ | §8.4 共 4 用例 |")
    parts.append("| KPI 全部 13 项有 ST 链接 | ✅ | §14.3 |")
    parts.append("| V1+ 范围 (DCC/新输入/新输出) 覆盖 | ✅ | UC-07, DEG-DCC-*, COMPAT-* |")
    parts.append("| 与 UT/IT 边界清晰 | ✅ | §10.1 |")
    parts.append("| Mock 策略符合 PoC → V1+ 演进 | ✅ | §5.3 |")
    parts.append("| 用例 ID 唯一可追踪 | ✅ | 38 场景 + §14 |")
    parts.append("| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§15 顺序对齐システムテスト过程 (4.8) 标准结构 |")
    parts.append("")
    parts.append("**遗留缺口**:")
    parts.append("- KPI-03~07 (Joint Position/Axis/DOF/Skinning/Deformation Error) 的精确量化方法在 PoC 阶段建立, 本文档占位")
    parts.append("- OI-01 (性能 SLA 数值) 在 PoC 阶段实测后回填 §5.4 目标")
    parts.append("- 24h Soak 与混沌测试在 §13 列入 weekly, 实际运行需独立环境")
    parts.append("- V1+ 真实 Provider 集成 (LLM/Physics/DCC) 替换 Mock 后, 需补充更多场景\n")
    parts.append("---\n")
    parts.append("*本文档为系统测试设计阶段产出, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) システムテスト过程编制; "
                 "描述端到端业务场景 + 验收标准 + 非功能测试设计; 模块内测试见 UAI-UT-001, 集成测试见 UAI-IT-001。*\n")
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
