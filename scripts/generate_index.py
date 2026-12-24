#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
为每个拆分目录生成 README.md 索引。
索引内容:
- 文档元信息
- §N ↔ 文件名 + 标题 映射表
- 跨节引用说明
"""

import re
from pathlib import Path

WORKSPACE = Path(r"D:\Rigin\docs")

# 与 split_docs.py 保持一致
SOURCES = [
    {
        "src": "01-requirements/UAI-Requirements-Definition.md",
        "out_dir": "01-requirements",
        "doc_title": "Universal Articulation Intelligence — 需求定义书",
        "doc_id": "UAI-REQ-001",
        "version": "v0.3",
        "purpose": "定义系统正式需求边界，提供完整、可追踪、可验收的需求基线。",
        "summary": {
            "0": "文档管理信息（改订履历/承認体系/参照文档/用語集位置/适用范围）",
            "1": "文档目的",
            "2": "项目背景",
            "3": "问题定义",
            "4": "产品愿景",
            "5": "术语定义",
            "6": "项目目标（G1~G8）",
            "7": "非目标（Non-Goals）",
            "8": "Stakeholder 利益相关方",
            "9": "核心用户",
            "10": "User Journey（示例 A/B）",
            "11": "Use Case 列表（UC-01~UC-09）",
            "12": "系统边界（系统内/外/排除）",
            "13": "输入数据需求（见附录 A.1）",
            "14": "输出数据需求（见附录 A.2）",
            "15": "Geometry Requirements（UAI-FR-GEO-001~006）",
            "16": "Topology Requirements（UAI-FR-TOP-001~006，含 Bottleneck≠Joint 约束）",
            "17": "Structural Decomposition & Grammar Requirements（UAI-FR-DEC/GRAM）",
            "18": "Structural DSL Requirements（UAI-FR-DSL-001~004）",
            "19": "Graph Knowledge Requirements（UAI-FR-GRAPH-001~005）",
            "20": "Vector Retrieval Requirements（UAI-FR-VEC-001~004）",
            "21": "LLM Reasoning Requirements（UAI-FR-AI-001~006）",
            "22": "Physics Validation Requirements（UAI-FR-PHY-001~009）",
            "23": "Rig Generation Requirements（UAI-FR-RIG-001~006）",
            "24": "Confidence Requirements（UAI-FR-CONF-001~003）",
            "25": "Human-in-the-loop Requirements（UAI-FR-HIL-001~005）",
            "26": "Learning Loop Requirements（UAI-FR-LEARN-001~003）",
            "27": "Functional Requirements 汇总（交叉索引）",
            "28": "Non-functional Requirements 通用/可扩展/部署（UAI-NFR-GEN/EXT/DEPLOY）",
            "29": "Performance Requirements（UAI-NFR-PERF-001~005）",
            "30": "Security Requirements（UAI-NFR-SEC-001~003）",
            "31": "Observability Requirements（UAI-NFR-OBS-001~003）",
            "32": "Rust Technical Constraints（UAI-NFR-RUST-001~003）",
            "33": "Deployment Constraints（UAI-NFR-DEPLOY-004）",
            "34": "Data Requirements（UAI-DATA-001~004）",
            "35": "API/Integration Requirements（UAI-API-001~005，含 DCC 预留）",
            "36": "Error Handling Requirements（UAI-ERR-001~003）",
            "37": "Acceptance Criteria 总体（AC-01~AC-08）",
            "38": "KPI（结构拆分/关节/物理/商业等 13 项）",
            "39": "MVP Scope（最小可释放范围）",
            "40": "Out of Scope（阶段/文档整体）",
            "41": "Risk（R-01~R-09）",
            "42": "Open Issues（OI-01~OI-05）",
            "43": "Assumptions（A-01~A-04）",
            "44": "Future Expansion",
            "附录A": "附录 A. 输入/输出范围分级（A.1 输入分级 / A.2 输出分级）",
            "45": "Requirement Traceability Matrix（需求 ↔ UC/KPI/Risk 追踪）",
            "46": "需求成熟度评估 Self-Review（含 IPA 标准符合性自审）",
            "47": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾避免破坏交叉引用）",
        },
    },
    {
        "src": "02-basic-design/UAI-Basic-Design.md",
        "out_dir": "02-basic-design",
        "doc_title": "Universal Articulation Intelligence — 基本设计书",
        "doc_id": "UAI-BD-001",
        "version": "v0.3",
        "purpose": "基于需求定义转化为系统基本设计（外部设计）：模块划分、数据概念模型、接口契约、核心处理流程、非功能设计方针。",
        "summary": {
            "0": "文档管理信息（改订履历/承认体系/参照文档）",
            "1": "文档目的",
            "2": "基本设计范围与非目标",
            "3": "系统概要",
            "4": "系统构成设计 UAI-BD-ARC-*（逻辑构成图 + 13 个模块一览 + 配置方针）",
            "5": "机能设计 UAI-BD-FUNC-*（13 个核心处理阶段：特征抽取/拆分/检索/推理/验证/解释/修正/学习/导出/校验等）",
            "6": "数据设计 UAI-BD-DATA-*（概念模型/ER/职责边界/版本化）",
            "7": "外部接口设计 UAI-BD-IF-*（资产提交/结果查询/修正提交/CLI/Provider 抽象）",
            "8": "处理流程设计 UAI-BD-FLOW-*（主时序 + 失败/降级路径）",
            "9": "非功能设计 UAI-BD-NFR-*（性能/可扩展/部署/安全/可观测）",
            "10": "Rust 技术约束落实 UAI-BD-RUST-*",
            "11": "Structural DSL 语法设计方针 UAI-BD-DSL-*",
            "12": "错误处理设计 UAI-BD-ERR-*",
            "13": "移行方针 Migration（Green-field）",
            "14": "测试方针 UAI-BD-TEST-*（含 Bottleneck 反例集要求）",
            "15": "风险与设计层应对 UAI-BD-RISK-*",
            "16": "用语表",
            "17": "需求-设计追踪矩阵",
            "18": "自审 Self-Review",
            "19": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾）",
        },
    },
    {
        "src": "03-detailed-design/UAI-Detailed-Design.md",
        "out_dir": "03-detailed-design",
        "doc_title": "Universal Articulation Intelligence — 详细设计书",
        "doc_id": "UAI-DD-001",
        "version": "v0.3",
        "purpose": "将基本设计的 13 个逻辑模块展开为内部构造、字段级数据结构、字段级接口契约、处理时序、算法方针、错误码体系。",
        "summary": {
            "0": "文档管理信息（改订履历/承认体系/参照文档）",
            "1": "文档目的与范围",
            "2": "模块内部设计 UAI-DD-MOD-001~013（13 个模块的内部组件/处理契约）",
            "3": "数据详细设计 UAI-DD-DATA-*（字段级逻辑结构：InternalMesh/Evidence/Hypothesis/Validation/Correction/Pattern/ProcessingRun）",
            "4": "数据关系详细设计 UAI-DD-REL-*",
            "5": "处理时序详细设计 UAI-DD-SEQ-*（主时序 + 降级路径）",
            "6": "Structural DSL 详细语法设计 UAI-DD-DSL-*（EBNF）",
            "7": "关键算法设计方针 UAI-DD-ALG-001~004（伪代码：Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象）",
            "8": "接口详细设计 UAI-DD-IF-*（字段级 Schema + Provider 抽象契约）",
            "9": "错误码体系 UAI-ERRC-*（输入错误/内部失败/验证结果/降级通知）",
            "10": "非功能详细设计 UAI-DD-NFR-*（并行/异步/可追溯/凭据隔离）",
            "11": "需求/设计/详细设计三级追踪矩阵",
            "11.5": "DCC 通用集成设计 UAI-DD-DCC-*（双通道：原生脚本 + RPA 兜底；USOP 抽象层）",
            "12": "用语表",
            "13": "自审与三级文档交叉审核（含两轮交叉审核记录）",
            "14": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾）",
        },
    },
    {
        "src": "04-poc-plan/UAI-PoC-Development-Plan.md",
        "out_dir": "04-poc-plan",
        "doc_title": "Universal Articulation Intelligence — PoC 最小闭环开发计划书",
        "doc_id": "UAI-POC-001",
        "version": "v0.1",
        "purpose": "定义 MVP 最小闭环的开发范围、任务分解、里程碑、退出准则，作为 PoC 阶段的执行依据。",
        "summary": {
            "0": "文档管理信息（改订履历/承认体系/参照文档）",
            "1": "目的与基本方针（最小闭环 ⊂ MVP）",
            "2": "最小闭环范围定义 UAI-POC-SCOPE-*（范围内/外，与 MVP 差异说明）",
            "3": "工作分解结构 WBS UAI-POC-WBS-001~015（含依赖与可并行段）",
            "4": "里程碑 M1~M6 UAI-POC-MS-*",
            "5": "退出准则 UAI-POC-EXIT-001~008（含 Bottleneck≠Joint 反例验证）",
            "6": "团队与资源假设 UAI-POC-RES-*",
            "7": "后续路线（真实 Provider 替换顺序等）",
            "8": "风险 UAI-POC-RISK-001~003",
            "9": "自审",
            "10": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾）",
        },
    },
    {
        "src": "05-deployment/UAI-Deployment-Plan.md",
        "out_dir": "05-deployment",
        "doc_title": "Universal Articulation Intelligence — 部署方案书",
        "doc_id": "UAI-DEPLOY-001",
        "version": "v0.1",
        "purpose": "定义 PoC/MVP 阶段的运行环境、进程拓扑、配置管理、构建发布、监控运维方针。",
        "summary": {
            "0": "文档管理信息（改订履历/参照文档）",
            "1": "部署范围与分级（PoC/MVP/V1+）",
            "2": "运行环境需求 UAI-DEPLOY-ENV-*（OS/Rust/GPU/存储/网络）",
            "3": "进程拓扑设计 UAI-DEPLOY-TOPO-*（PoC/MVP 拓扑图 + 数据存储简化）",
            "4": "构建与发布流程 UAI-DEPLOY-BUILD-*",
            "5": "配置管理 UAI-DEPLOY-CONF-*（Provider 切换 + 密钥隔离）",
            "6": "监控与运维方针 UAI-DEPLOY-OPS-*",
            "7": "V1+ 方向性预留（不展开设计）",
            "8": "自审",
            "9": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾）",
        },
    },
    {
        "src": "06-mock-testing/UAI-Mock-Test-Project-Design.md",
        "out_dir": "06-mock-testing",
        "doc_title": "UAI Mock 测试项目设计书",
        "doc_id": "UAI-MOCK-001",
        "version": "v0.1",
        "purpose": "为 PoC 最小闭环提供 Mock Provider（LLM/Physics/Vector/Graph）、测试资产集与集成测试规格的完整设计（需求/基本/详细三级合并为一份）。",
        "summary": {
            "0": "文档管理信息（改订履历 + 定位说明：非产品功能，真实 Provider 接入后应弃用）",
            "PartA": "Part A. 需求（UAI-MOCK-FR-001~006 + 验收标准）",
            "PartB": "Part B. 基本设计（系统构成 + 5 个模块 + 接口关系 + 测试资产规格 FIX-001~005）",
            "PartC": "Part C. 详细设计（MockLlmProvider/MockPhysicsProvider/MockVectorStore/ScenarioRunner + 错误码与断言区分）",
            "自审": "自审（含 PoC EXIT-001~006 覆盖确认）",
            "1": "IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾）",
        },
    },
    {
        "src": "07-ut-test-design/UAI-Unit-Test-Design.md",
        "out_dir": "07-ut-test-design",
        "doc_title": "Universal Articulation Intelligence — 单元测试设计书",
        "doc_id": "UAI-UT-001",
        "version": "v0.1",
        "purpose": "为 13 个核心模块 + V1+ 扩展层定义模块级单元测试设计基线：测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。",
        "summary": {
            "0": "文档管理信息（改订履历/承認体系/参照文档/用語集位置/适用范围）",
            "1": "目的",
            "2": "对象范围（in/out + Non-Goals）",
            "3": "用语定义（单体测试/Mock/Property/Snapshot/Mutation 等 7 条）",
            "4": "前提条件·制约条件（含假设）",
            "5": "测试策略（白盒/等价类/边界值/契约/属性测试/黄金主等）",
            "6": "测试对象与覆盖目标（含测试金字塔分工）",
            "7": "测试技法（7 种技术）",
            "8": "测试环境（Test Double/Fixture/Assertion/Snapshot/Coverage）",
            "9": "测试数据（fixture 分类 + fixtures.toml 规范）",
            "10": "测试用例 (模块单体) - UAI-UT-CASE-001~130",
            "11": "测试用例 (V1+ 扩展) - UAI-UT-CASE-131~170",
            "12": "完了基准 (Acceptance Criteria / CI 必过/nightly/pre-release)",
            "13": "CI/CD 集成（PR/nightly/release gate + .github/workflows/unit.yml）",
            "14": "需求追踪矩阵（按需求 + 按模块双向）",
            "15": "自评（IPA 合规检查 + 缺口登记）",
        },
    },
    {
        "src": "08-it-test-design/UAI-Integration-Test-Design.md",
        "out_dir": "08-it-test-design",
        "doc_title": "Universal Articulation Intelligence — 集成测试设计书",
        "doc_id": "UAI-IT-001",
        "version": "v0.1",
        "purpose": "为模块间接口契约、跨模块数据流、Provider 集成、知识库集成、错误传播、端到端链路（不含完整 E2E）定义集成测试设计基线。",
        "summary": {
            "0": "文档管理信息",
            "1": "目的",
            "2": "对象范围（in/out + Non-Goals）",
            "3": "用语定义（集成点/接口契约/数据流/降级传播/Provider 切换等 6 条）",
            "4": "前提条件·制约条件",
            "5": "测试策略 (结合)",
            "6": "结合对象与集成点（12 IP 清单 + UT/ST 分工）",
            "7": "测试技法（8 种）",
            "8": "测试环境（in-memory store / spy / schema 校验）",
            "9": "测试数据",
            "10": "测试用例 (按集成点) - UAI-IT-CASE-001~092",
            "11": "错误传播专题（11 条源-终端传播路径）",
            "12": "完了基准 (Acceptance Criteria / CI 必过/nightly/pre-release)",
            "13": "CI/CD 集成",
            "14": "需求追踪矩阵",
            "15": "自评（IPA 合规检查）",
        },
    },
    {
        "src": "09-st-test-design/UAI-System-Test-Design.md",
        "out_dir": "09-st-test-design",
        "doc_title": "Universal Articulation Intelligence — 系统测试设计书",
        "doc_id": "UAI-ST-001",
        "version": "v0.1",
        "purpose": "为端到端业务场景、验收标准（AC-01~08）、非功能需求（性能/安全/兼容性/可用性）、V1+ 扩展（DCC/新输入/新输出）定义系统级测试设计基线。",
        "summary": {
            "0": "文档管理信息",
            "1": "目的",
            "2": "对象范围（in/out + Non-Goals）",
            "3": "用语定义（业务场景/验收/KPI/降级/Soak/Chaos/Provider 切换回归等 7 条）",
            "4": "前提条件·制约条件",
            "5": "测试策略 (系统)",
            "6": "业务场景 (UC-01~09 + Journey A/B)",
            "7": "验收测试 (AC-01~08, ★ Bottleneck≠Joint AC-02)",
            "8": "非功能要件测试 (性能/安全/兼容性/可用性 4 子节)",
            "9": "降级路径 E2E (LLM/Physics/Retrieval/DCC RPA)",
            "10": "测试环境（含 UT/IT 分工 + 测试设施）",
            "11": "测试数据",
            "12": "完了基准 (Acceptance Criteria / KPI 集成)",
            "13": "CI/CD 集成（PR/nightly/weekly/release 4 档）",
            "14": "需求追踪矩阵（按场景类型/按需求/按 KPI）",
            "15": "自评（IPA 合规检查）",
        },
    },
    {
        "src": "02-basic-design/UAI-Technology-Selection.md",
        "out_dir": "02-basic-design/20-technology-selection",
        "doc_title": "Universal Articulation Intelligence — 技术选型书",
        "doc_id": "UAI-TECH-001",
        "version": "v0.1",
        "purpose": "为 UAI 项目补充独立的、可执行的技术选型基线：核心语言（Rust 主+Python 辅）、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档、依赖治理，配套 6 项 ADR。",
        "summary": {
            "0": "文档管理信息（改订履历/承認/参照/用語/读者）",
            "1": "目的（补足 REQ-001 §32 / BD-001 §10 的技术选定细节）",
            "2": "对象范围（V1+ 全范围 + PoC 优先 / 排除项 / Non-Goals）",
            "3": "用语定义（Crates.io / MSRV / Feature Flag / Provider 抽象 / PoC Mock / ADR / Cargo.lock 策略 / Snapshot / Mutation 等 9 条）",
            "4": "前提条件·制约条件（含 A-TECH-01~03 假设）",
            "5": "选型原则与评估方法（确定性 / 性能 / 可嵌入 / 生态 / 可验证 5 维评分）",
            "6": "核心语言选型（Rust + Python 边界, ADR-001/005）",
            "7": "运行时与基础库（tokio, serde, thiserror+anyhow, tracing, clap）",
            "8": "几何/拓扑/数学（nalgebra, parry3d, petgraph, rstar）",
            "9": "物理仿真 Provider（Mock PoC, Rapier3D V1+, ADR-002）",
            "10": "知识库与外部 Provider（Vector/Graph in-memory PoC, LanceDB/Neo4j V1+, ADR-003）",
            "11": "HTTP/RPC 与序列化（axum V1+, tonic optional, ADR-004）",
            "12": "并行与性能（rayon, ADR-006 异步 vs 并行决策）",
            "13": "测试工具链（cargo test, rstest, mockall, proptest, insta, cargo-tarpaulin, cargo-mutants, criterion）",
            "14": "CI/CD 与质量门禁（GitHub Actions, cargo clippy/fmt, pre-commit）",
            "15": "文档与示例（rustdoc, mdBook V1+）",
            "16": "依赖管理策略（Cargo.lock, cargo-audit, cargo-outdated, 季度 minor bump）",
            "17": "风险登记（R-TECH-01~06）",
            "18": "决策记录 ADR-001~006（不可变）",
            "19": "与既有设计文档的关联（追踪矩阵）",
            "20": "自评（IPA 合规检查 + PoC 可执行性自检）",
        },
    },
]


def make_filename(key: str, slug: str) -> str:
    """与 split_docs.py 保持一致"""
    if key.startswith("附录"):
        stripped = re.sub(r"^appendix-[a-z]-", "", slug)
        return f"appendix-{key[-1].lower()}-{stripped}.md"
    if key.startswith("Part"):
        stripped = re.sub(r"^part-[abc]-", "", slug)
        return f"part-{key[-1].lower()}-{stripped}.md"
    if key == "自审":
        return "zz-self-review.md"
    if "." in key:
        return f"{key}-{slug}.md"
    return f"{int(key):02d}-{slug}.md"


# slugs 字典（与 split_docs.py 保持一致）
SLUGS = {
    "01-requirements": {
        "0": "document-mgmt", "1": "purpose", "2": "background", "3": "problem-definition",
        "4": "vision", "5": "terms", "6": "goals", "7": "non-goals", "8": "stakeholders",
        "9": "core-users", "10": "user-journey", "11": "use-cases", "12": "system-boundary",
        "13": "input-requirements", "14": "output-requirements", "15": "geometry-requirements",
        "16": "topology-requirements", "17": "decomposition-requirements", "18": "dsl-requirements",
        "19": "graph-knowledge-requirements", "20": "vector-retrieval-requirements",
        "21": "llm-reasoning-requirements", "22": "physics-validation-requirements",
        "23": "rig-generation-requirements", "24": "confidence-requirements",
        "25": "human-in-loop-requirements", "26": "learning-loop-requirements",
        "27": "functional-summary", "28": "non-functional-requirements",
        "29": "performance-requirements", "30": "security-requirements",
        "31": "observability-requirements", "32": "rust-constraints",
        "33": "deployment-constraints", "34": "data-requirements",
        "35": "api-integration-requirements", "36": "error-handling-requirements",
        "37": "acceptance-criteria", "38": "kpi", "39": "mvp-scope", "40": "out-of-scope",
        "41": "risk", "42": "open-issues", "43": "assumptions", "44": "future-expansion",
        "附录A": "appendix-a-io-scope", "45": "traceability-matrix", "46": "self-review",
        "47": "ipa-supplement",
    },
    "02-basic-design": {
        "0": "document-mgmt", "1": "purpose", "2": "scope", "3": "system-summary",
        "4": "system-architecture", "5": "function-design", "6": "data-design",
        "7": "external-interface", "8": "processing-flow", "9": "non-functional-design",
        "10": "rust-constraints", "11": "dsl-syntax-design", "12": "error-handling-design",
        "13": "migration", "14": "test-policy", "15": "risk-design-response",
        "16": "terms", "17": "traceability-matrix", "18": "self-review",
        "19": "ipa-supplement",
    },
    "03-detailed-design": {
        "0": "document-mgmt", "1": "purpose-scope", "2": "module-internal-design",
        "3": "data-design", "4": "data-relations", "5": "processing-sequence",
        "6": "dsl-grammar", "7": "algorithm-design", "8": "interface-design",
        "9": "error-code-system", "10": "non-functional-design", "11": "traceability-matrix",
        "11.5": "dcc-integration-design", "12": "terms", "13": "self-review",
        "14": "ipa-supplement",
    },
    "04-poc-plan": {
        "0": "document-mgmt", "1": "purpose-policy", "2": "scope-definition",
        "3": "wbs", "4": "milestones", "5": "exit-criteria", "6": "team-resources",
        "7": "followup-roadmap", "8": "risk", "9": "self-review",
        "10": "ipa-supplement",
    },
    "05-deployment": {
        "0": "document-mgmt", "1": "deployment-scope", "2": "runtime-environment",
        "3": "process-topology", "4": "build-release", "5": "configuration",
        "6": "monitoring-ops", "7": "v1-reservation", "8": "self-review",
        "9": "ipa-supplement",
    },
    "06-mock-testing": {
        "0": "document-mgmt", "PartA": "part-a-requirements", "PartB": "part-b-basic-design",
        "PartC": "part-c-detailed-design", "自审": "self-review",
        "1": "ipa-supplement",
    },
    "07-ut-test-design": {
        "0": "document-mgmt", "1": "purpose", "2": "scope",
        "3": "terms", "4": "preconditions-constraints", "5": "strategy",
        "6": "test-targets-coverage", "7": "techniques", "8": "environment",
        "9": "data", "10": "test-cases-modules", "11": "test-cases-v1-plus",
        "12": "acceptance", "13": "cicd", "14": "traceability", "15": "self-review",
    },
    "08-it-test-design": {
        "0": "document-mgmt", "1": "purpose", "2": "scope",
        "3": "terms", "4": "preconditions-constraints", "5": "strategy",
        "6": "integration-targets", "7": "techniques", "8": "environment",
        "9": "data", "10": "test-cases", "11": "error-propagation",
        "12": "acceptance", "13": "cicd", "14": "traceability", "15": "self-review",
    },
    "09-st-test-design": {
        "0": "document-mgmt", "1": "purpose", "2": "scope",
        "3": "terms", "4": "preconditions-constraints", "5": "strategy",
        "6": "business-scenarios", "7": "acceptance", "8": "non-functional",
        "9": "degraded-paths", "10": "environment", "11": "data",
        "12": "acceptance-kpi", "13": "cicd", "14": "traceability", "15": "self-review",
    },
    "02-basic-design/20-technology-selection": {
        "0": "document-mgmt", "1": "purpose", "2": "scope", "3": "terms",
        "4": "preconditions-constraints", "5": "selection-principles",
        "6": "core-language", "7": "runtime-libraries", "8": "geometry-topology-math",
        "9": "physics-providers", "10": "knowledge-providers", "11": "http-rpc",
        "12": "parallelism", "13": "testing-toolchain", "14": "cicd-quality-gates",
        "15": "documentation-examples", "16": "dependency-management",
        "17": "risk-register", "18": "adr", "19": "cross-references", "20": "self-review",
    },
}


def section_ref(key: str) -> str:
    """生成显示用的章节引用"""
    if key.startswith("附录"):
        return f"附录 {key[-1]}"
    if key.startswith("Part"):
        return f"Part {key[-1]}"
    if key == "自审":
        return "自审"
    if "." in key:
        return f"§{key}"
    return f"§{int(key)}"


def generate_index(spec: dict) -> str:
    out_dir = spec["out_dir"]
    src = spec["src"]
    slugs = SLUGS[out_dir]
    summary = spec["summary"]
    primary_doc_name = src.split("/")[-1]  # e.g. "UAI-Basic-Design.md"

    lines = []
    lines.append(f"# {spec['doc_title']} — 拆分索引")
    lines.append("")
    lines.append(f"> 📄 **文档 ID**: `{spec['doc_id']}` &nbsp;|&nbsp; **版本**: {spec['version']}")
    lines.append(f"> 📁 **完整原文**: [`docs/{src}`](../{src})（保留，作为单文件总览/PDF 来源）")
    lines.append(f"> 📂 **本目录**: `{out_dir}/` — 按 §N / Part 拆分为独立 md 文件")
    lines.append("")
    lines.append(f"**文档目的**: {spec['purpose']}")
    lines.append("")

    # 扫描本目录的补充 UAI 文档 (除主文档外)
    out_path_obj = WORKSPACE / out_dir
    supp_docs = []
    if out_path_obj.exists():
        for f in sorted(out_path_obj.glob("UAI-*.md")):
            if f.name != primary_doc_name:
                # ⚠️ **大小按 LF 归一后的字节数计**（2026-12-23 第 31 轮）。
                # 原始字节数是**平台相关**的：Windows 工作树（autocrlf=true）里是
                # CRLF、Linux 检出里是 LF ⇒ 同一个文件在两个平台给出两个数
                # ⇒ 索引无法跨平台校验（`generate_index.ps1 -Check` 在 Linux CI
                # 必然报漂移）。归一到 LF 口径后与平台无关。
                # 等价实现见 `scripts/generate_index.ps1`（本机无 Python 解释器，
                # 故该 .py 的改动**无法执行验证** ⇒ 登记为 ⏳）。
                raw = f.read_bytes()
                lf_size = raw.replace(b"\r\n", b"\n").__len__()
                size_kb = round(lf_size / 1024, 1)
                supp_docs.append((f.name, size_kb))

    if supp_docs:
        lines.append("## 本目录的补充 UAI 文档")
        lines.append("")
        lines.append("| 文档 | 大小 | 说明 |")
        lines.append("|---|---|---|")
        for name, size in supp_docs:
            lines.append(f"| [`{name}`]({name}) | {size} KB | 补充文档 |")
        lines.append("")

    lines.append("## 章节索引")
    lines.append("")
    lines.append("| 章节引用 | 文件 | 摘要 |")
    lines.append("|---|---|---|")

    for key, slug in slugs.items():
        fname = make_filename(key, slug)
        ref = section_ref(key)
        desc = summary.get(key, "—")
        lines.append(f"| {ref} | [`{fname}`]({fname}) | {desc} |")

    lines.append("")
    lines.append("## 使用说明")
    lines.append("")
    lines.append(f"- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。")
    lines.append(f"- 若需查阅完整上下文，请打开 [`../{src}`](../{src}) 原文。")
    lines.append(f"- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。")
    lines.append("")
    return "\n".join(lines)


def main():
    import sys
    if hasattr(sys.stdout, "reconfigure"):
        try:
            sys.stdout.reconfigure(encoding="utf-8")
        except Exception:
            pass

    for spec in SOURCES:
        out_path = WORKSPACE / spec["out_dir"] / "README.md"
        content = generate_index(spec)
        out_path.write_text(content, encoding="utf-8")
        print(f"  ✓ {spec['out_dir']}/README.md  ({len(content):,} bytes)")

    print("\nAll indexes generated.")


if __name__ == "__main__":
    main()
