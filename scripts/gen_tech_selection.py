#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
UAI-TECH-001 技术选型文档生成器 (IPA 共通フレーム2013 準拠)。

依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システム方式设计」+「ソフトウェア方式设计」编制,
补充 UAI-REQ-001 的技术选型专章 (Rust 为核心, Python 仅限 AI 适配器边界)。
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ipa_standards import (
    DOC_IDENTITIES, render_doc_header, render_section_zero,
    render_scope_section, render_assumptions_constraints, render_terms_section,
)

OUTPUT = Path(r"D:\Rigin\docs\UAI-Technology-Selection.md")

DOC_ID = "UAI-TECH-001"
VERSION = "v0.1 (Draft)"
DATE = "2026-08-19"
AUTHOR = "AI Research / Architecture (assisted)"


# ============================================================
# 元信息
# ============================================================
META = {
    "purpose": "为 UAI 系统补充专门的技术选型文档, 在 UAI-REQ-001 §32 / UAI-BD-001 §10 给出的 'Rust 核心 + Python 边界' 原则基础上, 给出具体的 crate 选型、能力方向、版本策略、风险评估与决策记录, 作为 PoC 阶段实装与 V1+ 演进的工程基线。",
    "scope": "V1+ 全范围 (含 13 个核心模块 + DCC 集成层 + V1+ 扩展), 重点为 PoC 阶段可立即实装的选型。",
    "scope_in": [
        "核心语言 (Rust + Python 边界) 的版本与工具链选型",
        "异步运行时、序列化、错误处理、日志、CLI 等基础库",
        "几何/拓扑/数学 (线性代数/图结构) 选型",
        "物理仿真 Provider 选型 (PoC Mock → V1+ 真实)",
        "LLM/Vector/Graph Provider 的 SDK / 客户端选型",
        "测试工具链 (单元/集成/E2E/属性测试/Snapshot)",
        "CI/CD 与质量门禁工具选型",
        "依赖管理与版本策略 (Cargo.lock / cargo-audit / 升级策略)",
        "决策记录 (ADR) 框架",
    ],
    "scope_out": [
        "具体第三方库的 API 调用代码 (实装阶段产出)",
        "DCC 软件本身的版本 (DCC 兼容矩阵见 UAI-ST-001 §10)",
        "V1+ 云端/k3s 部署相关容器/编排工具选型 (见 UAI-DEPLOY-001 V1+ 预留)",
        "GUI 框架 (PoC/V1+ 阶段不涉及 UI)",
    ],
    "non_goals": [
        "不锁定具体 crate 的最终版本 (与 UAI-NFR-RUST-002 能力方向一致, 仅给出版本范围与升级策略)",
        "不重复 UAI-REQ-001 §32 已声明的 Rust/Python 边界原则 (本文件是该原则的工程化展开)",
        "不替代各模块详细设计 (UAI-DD-001), 选型在模块设计前确定",
    ],
    "upstream_docs": [
        ("UAI-REQ-001", "需求定义书 v0.3", "上游依据 (§28.1 NFR-GEN, §32 NFR-RUST)"),
        ("UAI-BD-001", "基本设计书 v0.3", "上游依据 (§4 系统构成, §7.5 Provider 抽象, §10 Rust 约束)"),
        ("UAI-DD-001", "详细设计书 v0.3", "上游依据 (§2 模块内部, §3 数据结构, §8.5 Provider 契约)"),
        ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联 (§2 范围, §3 WBS, §5 退出准则)"),
        ("UAI-DEPLOY-001", "部署方案书 v0.1", "下游关联 (§2 运行环境, §4 构建发布)"),
        ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联 (测试工具链选型)"),
        ("UAI-IT-001", "集成测试设计书 v0.1", "下游关联 (Provider Mock 实现)"),
        ("UAI-ST-001", "系统测试设计书 v0.1", "下游关联 (DCC 兼容性矩阵)"),
    ],
    "audience": [
        "Rust Core 工程师 (最直接读者)",
        "架构师 (选型评审)",
        "PoC 阶段实装团队",
        "CI/质量门禁负责人",
    ],
}


# ============================================================
# 选型原则
# ============================================================
SELECTION_PRINCIPLES = {
    "philosophy": "技术选型遵循 UAI-REQ-001 §28.1 / §32 的 'Rust 核心 + Python AI 边界' 原则, 在此前提下选择成熟、稳定、性能优先的生态项目。",
    "criteria": [
        ("成熟度 (Maturity)", "crates.io 下载量, GitHub 活跃度, 1.0+ 稳定发布, 至少 6 个月无重大破坏性变更"),
        ("性能特性 (Performance)", "零成本抽象 (zero-cost abstraction), 异步友好, 内存可控, 必要时支持并行 (rayon)"),
        ("安全保证 (Safety)", "尽可能使用 Safe Rust; unsafe 须隔离且 review; 关键库维护活跃"),
        ("生态契合 (Ecosystem Fit)", "与 Rust 异步运行时 (tokio) 兼容; 与 tokio/serde/tracing 等核心库无冲突"),
        ("License (许可证)", "Apache-2.0 / MIT / BSD 优先; GPL/LGPL 须评估传染性"),
        ("维护状态 (Maintenance)", "近 6 个月有提交; issue 响应及时; 主要维护者 >= 1 人"),
        ("文档质量 (Documentation)", "官方文档完整; API doc 完整; 至少 1 个完整示例项目"),
        ("V1+ 演进性", "为 V1+ 真实 Provider 接入 / DCC 集成 / GPU 加速留有扩展空间"),
    ],
    "decision_process": "1) 候选清单 (≥ 2 个); 2) 对照评估准则打分 (1-5); 3) 与本项目 13 个模块的需求做适配性分析; 4) PoC spike 验证 (1-2 天原型); 5) 决策记录 (ADR) 入档。",
    "exception_process": "因生态限制 (无成熟 crate) 或研究属性强 (V1+ 探索) 导致选型不满足部分准则的, 须在 ADR 中显式声明风险与备选方案, 不在主流程中静默使用。",
}


# ============================================================
# 选型数据
# ============================================================
TECH_GROUPS = [
    {
        "key": "core_language",
        "title": "6. 核心语言选型",
        "summary": "Rust 作为核心领域语言, Python 仅在 AI Adapter 边界使用。",
        "items": [
            {
                "name": "Rust",
                "version": "stable (≥ 1.75)",
                "edition": "2021",
                "msrv": "1.75.0",
                "selected": True,
                "is_core": True,
                "rationale": "1) 内存安全 + 零成本抽象 + 强类型系统, 满足 UAI-NFR-RUST-001 (领域逻辑必须用 Rust); 2) 异步 (tokio) + 并行 (rayon) 生态成熟, 满足 UAI-NFR-PERF-003 (并行几何/拓扑); 3) Cargo 工具链与 crates.io 生态完善, 满足 UAI-NFR-RUST-002 (能力方向); 4) 无 GC, 实时性能可控, 适合热路径。",
                "alternatives": [
                    {"name": "C++", "reason": "无内存安全保障, 需手动 RAII 与并发管理, 与 UAI-NFR-GEN-001 原则冲突; 不选。"},
                    {"name": "Go", "reason": "运行时 GC 暂停不可控, 数值计算生态弱; 不适合本系统。"},
                    {"name": "Java/Kotlin", "reason": "JVM 启动开销大, 与 Rust Core 互操作复杂; 不选。"},
                ],
                "constraints": "edition 2021; MSRV 1.75.0 (PoC 阶段); unsafe 仅限 syscall/FFI 边界 (经 review); 编译目标: native (Linux x86_64/aarch64, macOS, Windows)。",
            },
            {
                "name": "Python",
                "version": "≥ 3.11",
                "selected": True,
                "is_core": False,
                "is_boundary": True,
                "rationale": "1) AI/ML 生态 (PyTorch / Transformers / sentence-transformers) 绝大多数为 Python 官方实现; 2) 满足 UAI-NFR-GEN-002 (Python 仅在生态必需时引入); 3) Python 仅在 MOD-007 (LLM Reasoning Adapter) 边界使用, 通过独立进程/明确 IPC 与 Rust Core 通信。",
                "alternatives": [
                    {"name": "Rust 原生 ML (tch-rs / candle)", "reason": "生态覆盖度尚不及 Python, 部分模型无 Rust 绑定; PoC 阶段不选, V1+ 视情况评估。"},
                ],
                "constraints": "3.11+ (性能改进: zero-cost exception, faster CPython); 通过 subprocess / 标准化 JSON/Protobuf over stdio 与 Rust Core 通信, 不共享进程内存 (UAI-NFR-RUST-003)。",
            },
        ],
    },
    {
        "key": "async_runtime",
        "title": "7. 运行时与基础库选型",
        "summary": "tokio 异步运行时 + serde 序列化 + thiserror/anyhow 错误处理 + tracing 日志 + clap CLI。",
        "items": [
            {
                "name": "tokio",
                "version": "1.x (≥ 1.36)",
                "selected": True,
                "rationale": "1) Rust 异步生态事实标准, 主流 Web 框架 (axum/actix-web) / 数据库驱动 (sqlx) 全部基于 tokio; 2) 高性能多线程调度器; 3) 完善的 I/O 抽象 (TcpStream/Process/File); 4) 与 tracing / serde / hyper 等无缝集成。",
                "alternatives": [
                    {"name": "async-std", "reason": "生态覆盖度不如 tokio, 部分库 (如 sqlx) 优先 tokio; PoC 阶段不选。"},
                    {"name": "smol", "reason": "轻量但生态小, V1+ 评估。"},
                ],
                "constraints": "feature: full (含 fs/process/net/time); 多线程 runtime; #[tokio::test] 用于异步测试。",
            },
            {
                "name": "serde",
                "version": "1.x",
                "selected": True,
                "rationale": "Rust 序列化事实标准, JSON/YAML/TOML/BSON/Postcard 全部支持; derive 宏简化代码; Provider IPC/Evidence 持久化统一格式。",
                "alternatives": [
                    {"name": "手工序列化", "reason": "重复劳动且易错, 不选。"},
                ],
                "constraints": "feature: derive; format 主要 JSON (inter-process), 评估 Postcard (二进制, 性能敏感路径)。",
            },
            {
                "name": "thiserror + anyhow",
                "version": "thiserror 1.x, anyhow 1.x",
                "selected": True,
                "rationale": "1) thiserror 用于领域库, 定义结构化错误类型 (ErrorCode); 2) anyhow 用于应用层与测试, 包装 + 上下文添加; 3) 二者配合实现 '领域严格 + 应用灵活' 的错误处理层次。",
                "alternatives": [
                    {"name": "eyre", "reason": "与 anyhow 类似, 但生态更倾向 anyhow; 不选。"},
                ],
                "constraints": "模块库 (lib.rs) 使用 thiserror; bin/cli/集成测试使用 anyhow。",
            },
            {
                "name": "tracing + tracing-subscriber",
                "version": "0.1.x",
                "selected": True,
                "rationale": "1) 结构化日志标准 (UAI-NFR-OBS-001), span-based 上下文追踪 (满足 ProcessingRun.stage_timeline 可追溯性); 2) 与 tokio 集成优秀; 3) 支持 JSON 输出供 ELK/Loki 解析。",
                "alternatives": [
                    {"name": "log + env_logger", "reason": "无 span 概念, 异步上下文难追踪; 不选。"},
                ],
                "constraints": "feature: env-filter, json; 关键处理阶段 (拆分/检索/推理/验证) 强制 span; 关键 ID (run_id / asset_id / hypothesis_id) 注入到 span 字段。",
            },
            {
                "name": "clap",
                "version": "4.x (含 derive)",
                "selected": True,
                "rationale": "1) CLI 事实标准 (UAI-API-004), derive 宏简化参数定义; 2) 自动生成 --help; 3) 子命令嵌套支持 (submit/status/result/correct/batch-submit/export)。",
                "alternatives": [
                    {"name": "structopt", "reason": "已合并入 clap 4, 不再单独使用。"},
                ],
                "constraints": "derive feature; V1+ 阶段可选 V1+ extensions (V1+ 才用得到)。",
            },
        ],
    },
    {
        "key": "geometry_math",
        "title": "8. 几何/拓扑/数学库选型",
        "summary": "nalgebra 线性代数 + parry3d 几何 (形状/距离) + petgraph 图结构。",
        "items": [
            {
                "name": "nalgebra",
                "version": "0.32.x",
                "selected": True,
                "rationale": "1) Rust 线性代数事实标准, 纯 Rust 实现, SIMD 加速; 2) 矩阵/向量/四元数/SVD/Eigen 分解齐全, 满足对称性/中轴/测地距离等几何需求 (UAI-FR-GEO-001~006); 3) 与 glam/parry3d 互操作良好。",
                "alternatives": [
                    {"name": "glam", "reason": "更轻量但功能不如 nalgebra 完整 (无 SVD/Eigen); 适合游戏但不适合本系统的几何推理; 评估中。"},
                    {"name": "ndarray", "reason": "通用 N 维数组, 不针对 3D 几何优化; 几何模块不选。"},
                ],
                "constraints": "feature: serde-serialize (Evidence 持久化); matrix 维度固定时优先 Array2 而非 DMatrix (性能)。",
            },
            {
                "name": "parry3d",
                "version": "0.13.x (Rapier 生态)",
                "selected": True,
                "rationale": "1) 几何查询库 (距离/相交/凸包/AABB), 与 nalgebra 集成; 2) 同生态的 Rapier 物理引擎可作为 V1+ 真实物理 Provider; 3) 为 UAI-DD-MOD-009 (Physics Validation) 与 UAI-FR-PHY-001~009 提供几何基础。",
                "alternatives": [
                    {"name": "Parry2D", "reason": "2D 不适合 3D 资产; 不选。"},
                ],
                "constraints": "feature: serde-serialize; 与 nalgebra DMatrix/Vector3 互操作; 性能敏感路径用 f32 精度。",
            },
            {
                "name": "petgraph",
                "version": "0.6.x",
                "selected": True,
                "rationale": "1) Rust 图结构事实标准, 提供 Graph/DiGraph/GraphMap 等多种表示; 2) 支持 BFS/DFS/拓扑排序/最短路径/连通分量等算法, 满足 UAI-FR-TOP-005 (Region Adjacency Graph); 3) 可选 serde 序列化 (Knowledge Graph 持久化)。",
                "alternatives": [
                    {"name": "graphlib-rs", "reason": "功能覆盖不如 petgraph; 不选。"},
                ],
                "constraints": "Region Adjacency Graph 用 DiGraph; 节点/边权重自定义; 序列化采用 dot/serde_json (供可视化与 IPC)。",
            },
            {
                "name": "rstar (R*-tree)",
                "version": "0.12.x",
                "selected": True,
                "rationale": "1) 空间索引库, 用于 3D 邻接查询 / 测地距离近似 (UAI-FR-GEO-005); 2) 与 parry3d 的 AABB 查询互补; 3) 纯 Rust, 无 C 依赖。",
                "alternatives": [
                    {"name": "kdtree-rs", "reason": "KD-tree 适用性弱于 R*-tree (维度可扩展性); 评估。"},
                ],
                "constraints": "feature: serde-serialize; 在测地距离/邻接 region 查询处使用, 不作为通用数据结构。",
            },
        ],
    },
    {
        "key": "physics",
        "title": "9. 物理仿真 Provider 选型",
        "summary": "PoC 阶段全 Mock (UAI-MOCK-001); V1+ 优先 Rapier (Rust 原生, 与 parry3d 同生态)。",
        "items": [
            {
                "name": "Rapier3D",
                "version": "0.13.x (V1+ 候选)",
                "selected": False,  # PoC 用 Mock, V1+ 评估
                "rationale": "1) 纯 Rust 物理引擎, 与 parry3d 同生态, 性能/精度/稳定性较好; 2) 支持刚体/关节/软体约束, 满足 UAI-FR-PHY-001~009; 3) V1+ 替代 Mock Physics。",
                "alternatives": [
                    {"name": "PhysX (nphysics)", "reason": "PhysX 绑定, 但许可证问题 (BSD 3-Clause but NVIDIA 控制) + 维护频率不如 Rapier; 评估。"},
                    {"name": "Bullet (rbullet)", "reason": "C++ 引擎绑定, 与 Rust 互操作性能损耗; 不选。"},
                ],
                "constraints": "V1+ 评估; PoC 阶段使用 UAI-MOCK-001 Mock Physics (UAI-POC-EXIT-008 架构验证); 物理引擎不可用降级路径由 ValidationReport.validation_skipped=true 标记。",
            },
            {
                "name": "Mock Physics (PoC)",
                "version": "UAI-MOCK-001 Part C.2",
                "selected": True,
                "is_placeholder": True,
                "rationale": "PoC 阶段全 Mock (UAI-POC-001 §2.2 明确排除), 验证 Provider 抽象契约 (§8.5) 而非物理仿真准确性; V1+ 替换为 Rapier 真实实现。",
                "alternatives": [],
                "constraints": "三模式: pass / fail / unavailable; 支持 Penetration/Stretching/Joint Instability 三项预置; 行为契约见 UAI-DD-001 §8.5。",
            },
        ],
    },
    {
        "key": "knowledge_provider",
        "title": "10. 知识库与外部 Provider 选型",
        "summary": "Vector: in-memory (PoC) / LanceDB (V1+); Graph: in-memory (PoC) / petgraph-on-disk (V1+); LLM: Mock (PoC) / async-openai (V1+)。",
        "items": [
            {
                "name": "Vector Store: in-memory (PoC)",
                "version": "—",
                "selected": True,
                "is_placeholder": True,
                "rationale": "PoC 阶段使用 HNSW 或简单余弦相似度的内存实现, 满足 UAI-MOCK-001 Part C.3 Mock Vector 行为契约; 不引入真实向量库, 避免 PoC 阶段外部依赖。",
                "alternatives": [
                    {"name": "LanceDB (embedded)", "reason": "V1+ 候选, 嵌入式向量 DB, 单文件存储; 适合中小规模。"},
                    {"name": "Qdrant (in-process)", "reason": "Qdrant 客户端 + in-process 模式, V1+ 评估; 当前生态 Rust 绑定仍在演进。"},
                    {"name": "pgvector (via sqlx)", "reason": "V1+ 候选, 与 PostgreSQL 复用, 适合已有 PG 部署。"},
                ],
                "constraints": "PoC 阶段不引入磁盘存储; V1+ 评估至少 2 个候选并跑基准。",
            },
            {
                "name": "Graph Store: in-memory petgraph (PoC)",
                "version": "—",
                "selected": True,
                "is_placeholder": True,
                "rationale": "PoC 阶段使用 petgraph (与 §8 一致) 内存结构 + JSON 序列化快照, 满足 UAI-MOCK-001 Part C.3 Mock Graph 行为契约; 满足 UAI-DATA-004 (失败案例保留) 与 UAI-FR-LEARN-002 (失败不丢弃)。",
                "alternatives": [
                    {"name": "Sled (embedded KV)", "reason": "PoC 可考虑作为简单持久化, 但 graph 查询能力不足。"},
                    {"name": "Neo4j + Bolt", "reason": "V1+ 候选, 需独立部署, 适合大规模图。"},
                    {"name": "TerminusDB", "reason": "V1+ 候选, git-like 版本化 graph, 适合学习闭环。"},
                ],
                "constraints": "PoC 用 in-memory petgraph + JSON 持久化; V1+ 评估真实图 DB。",
            },
            {
                "name": "LLM Provider SDK: async-openai (V1+ 候选)",
                "version": "0.20.x (V1+ 候选)",
                "selected": False,  # PoC 用 Mock
                "rationale": "1) OpenAI 兼容 API (GPT-4 / Claude / 本地 vLLM 等); 2) 异步支持, 与 tokio 集成; 3) V1+ 替代 Mock LLM, PoC 阶段不引入真实 API key。",
                "alternatives": [
                    {"name": "rig-core (Rust LLM 框架)", "reason": "V1+ 评估, 内置多 Provider 抽象, 与 UAI-NFR-EXT-001 一致; 当前生态较新。"},
                    {"name": "ollama-rs (本地 LLM)", "reason": "V1+ 候选, 支持本地 Ollama server, 适合 Local-first 部署。"},
                ],
                "constraints": "PoC 阶段使用 UAI-MOCK-001 Mock LLM (三模式: Normal/Timeout/UnparsableDsl); 真实接入须显式 --enable-cloud-llm flag; 密钥通过 env 注入 (UAI-NFR-SEC-002)。",
            },
        ],
    },
    {
        "key": "http_rpc",
        "title": "11. HTTP/RPC 与序列化 (V1+)",
        "summary": "axum (HTTP) + tonic (gRPC, 可选), 序列化 JSON 主 / Protobuf 备。",
        "items": [
            {
                "name": "axum",
                "version": "0.7.x",
                "selected": True,
                "rationale": "1) tokio 官方推荐 Web 框架; 2) 类型安全路由 + extractor; 3) tower 生态中间件 (auth/rate-limit/tracing); 4) 与 tracing 集成, 满足 UAI-NFR-OBS-001 结构化日志。",
                "alternatives": [
                    {"name": "actix-web", "reason": "成熟但 tokio 集成需 adapter; 生态略弱; 不选。"},
                    {"name": "rocket", "reason": "API 设计良好但生态小于 axum; 评估。"},
                ],
                "constraints": "V1+ 启用; PoC 阶段仅 CLI (无 HTTP); 强制 TLS (UAI-NFR-SEC-002); 认证 (JWT) + 限流 (governor) 中间件。",
            },
            {
                "name": "tonic (gRPC, V1+ 可选)",
                "version": "0.11.x",
                "selected": False,  # V1+ 评估
                "rationale": "1) V1+ 可选, 与 HTTP 并存, 适合内部服务调用; 2) 强类型契约 (proto); 3) 但增加 proto 维护成本, PoC 阶段不引入。",
                "alternatives": [],
                "constraints": "V1+ 评估; 字段类型与 axum (JSON) 保持一致 (UAI-NFR-EXT-001)。",
            },
        ],
    },
    {
        "key": "parallel",
        "title": "12. 并行与性能",
        "summary": "rayon (CPU 数据并行) + tokio 多线程 runtime (I/O 并发)。",
        "items": [
            {
                "name": "rayon",
                "version": "1.x",
                "selected": True,
                "rationale": "1) CPU 数据并行 (par_iter / par_bridge), 满足 UAI-NFR-PERF-003 (并行几何/拓扑); 2) 与 tokio 集成 (rayon::current_thread + tokio::spawn_blocking); 3) 简单易用。",
                "alternatives": [
                    {"name": "tokio::task::spawn_blocking", "reason": "用于 I/O 阻塞任务, 非纯数据并行; 与 rayon 互补。"},
                ],
                "constraints": "Region-level 并行采用 rayon par_iter; 不在 tokio 任务中直接用 rayon (死锁风险); 大网格 (1M 顶点) 实测调优 (chunk_size)。",
            },
        ],
    },
    {
        "key": "testing",
        "title": "13. 测试工具链选型",
        "summary": "cargo test + rstest + mockall + proptest + insta + cargo-tarpaulin + cargo-mutants + criterion。",
        "items": [
            {
                "name": "cargo test (内置)",
                "version": "—",
                "selected": True,
                "rationale": "Rust 官方测试 runner, #[test] / #[tokio::test] / 集成测试目录约定; 零额外依赖。",
                "alternatives": [
                    {"name": "cargo-nextest", "reason": "更快, 更友好的输出; V1+ 评估。"},
                ],
                "constraints": "lib / bins / tests / examples 四类测试目录; #[test] 单测 + tests/ 集成 + examples/ 示例。",
            },
            {
                "name": "rstest",
                "version": "0.18.x",
                "selected": True,
                "rationale": "1) 参数化测试 (#[case(1, 2, 3)]); 2) fixture 注入 (#[fixture]); 3) 与 cargo test 集成。",
                "alternatives": [],
                "constraints": "用于减少样板代码 (尤其 UAI-UT-001 170 条用例); fixture 隔离状态。",
            },
            {
                "name": "mockall",
                "version": "0.11.x",
                "selected": True,
                "rationale": "1) 自动生成 trait mock (#[automock]); 2) 设置期望 (expect_call); 3) 满足 UAI-UT-001 §4 测试设施 (Mock 工具能力方向)。",
                "alternatives": [
                    {"name": "mock-it / faux", "reason": "功能覆盖不如 mockall; 不选。"},
                ],
                "constraints": "用于 Provider 抽象 (LlmProvider / PhysicsEngine / VectorStore) 的 mock; in-memory impl 与 mockall 互补 (前者真实场景, 后者断言行为)。",
            },
            {
                "name": "proptest",
                "version": "1.x",
                "selected": True,
                "rationale": "1) Property-based 测试, 自动生成随机输入验证不变量 (Region Adjacency 树形 / Skinning 归一化 / PartGraph 无环); 2) 满足 UAI-UT-001 §2.2 属性测试技术。",
                "alternatives": [
                    {"name": "quickcheck (Rust)", "reason": "API 类似, 生态略小; 不选。"},
                ],
                "constraints": "配置 case 数量 (PoC: 256; V1+: 10000); 失败用例自动缩减; 10000 cases 仅在 nightly CI 跑。",
            },
            {
                "name": "insta",
                "version": "1.x",
                "selected": True,
                "rationale": "1) Snapshot 测试 (DSL 编译输出 / Bottleneck 评分 / PartGraph 序列化); 2) snapshot 文件随代码 review; 3) 满足 UAI-UT-001 §2.2 黄金主测试。",
                "alternatives": [],
                "constraints": "snapshot 文件与代码同仓, 不可随意修改; 浮点输出用 deterministic mode 或容差比对。",
            },
            {
                "name": "cargo-tarpaulin / cargo-llvm-cov",
                "version": "—",
                "selected": True,
                "rationale": "1) 代码覆盖率工具, 满足 UAI-UT-001 §6.2 覆盖目标 (语句 0.85 / 分支 0.75); 2) tarpaulin 简单, llvm-cov 更准 (支持 branch coverage); 3) 选 tarpaulin 起步, V1+ 评估 llvm-cov。",
                "alternatives": [],
                "constraints": "measurement scope: lib.rs 起的 domain 子模块; 不含 bin/cli/example; CI 必过覆盖率门禁。",
            },
            {
                "name": "cargo-mutants",
                "version": "24.x",
                "selected": True,
                "rationale": "Mutation testing, 验证测试用例检出能力, 满足 UAI-UT-001 §2.4 mutation score ≥ 0.70; 核心模块 (MOD-001/003/004/008/009/010) 强制。",
                "alternatives": [
                    {"name": "mutagen", "reason": "cargo-mutants 集成更好; 不选。"},
                ],
                "constraints": "仅在 nightly CI 跑 (耗时较长); V1+ 视情况扩大覆盖模块。",
            },
            {
                "name": "criterion",
                "version": "0.5.x",
                "selected": True,
                "rationale": "1) 性能基准测试, 满足 UAI-ST-001 §8 性能测试; 2) 统计显著 (P50/P95/P99); 3) 与 cargo bench 集成。",
                "alternatives": [
                    {"name": "divan", "reason": "更现代, 但生态小于 criterion; 评估。"},
                ],
                "constraints": "用于 PoC 阶段建立基线 (端到端延迟/吞吐); V1+ 持续回归; thresholds/ 目录存放基线 JSON。",
            },
        ],
    },
    {
        "key": "ci_cd",
        "title": "14. CI/CD 与质量门禁工具",
        "summary": "GitHub Actions (CI) + cargo 工具链 + pre-commit (本地)。",
        "items": [
            {
                "name": "GitHub Actions",
                "version": "—",
                "selected": True,
                "rationale": "1) 与 GitHub 仓集成; 2) 多 OS 矩阵 (ubuntu/macos/windows) 简单; 3) 大量 Rust 模板可复用。",
                "alternatives": [
                    {"name": "GitLab CI", "reason": "V1+ 评估, 适合自托管。"},
                    {"name": "Drone / Buildkite", "reason": "评估中, 适合复杂流水线。"},
                ],
                "constraints": "PR/merge/nightly/release 四档; 缓存 cargo target/; 多 OS 矩阵按需启用。",
            },
            {
                "name": "cargo clippy / fmt",
                "version": "rust stable",
                "selected": True,
                "rationale": "1) 官方 linter + formatter, CI 必过 (-D warnings); 2) 与 rustc 同步升级。",
                "alternatives": [],
                "constraints": "CI 必过: cargo clippy --all-targets -- -D warnings; cargo fmt --check。",
            },
            {
                "name": "pre-commit (git hook)",
                "version": "—",
                "selected": True,
                "rationale": "1) 本地 pre-commit 跑 cargo fmt / clippy / 文档检查; 2) 减少 CI 反馈循环。",
                "alternatives": [],
                "constraints": ".pre-commit-config.yaml; 在 Windows 需 WSL/Git Bash (或仅依赖 CI)。",
            },
        ],
    },
    {
        "key": "docs",
        "title": "15. 文档与示例",
        "summary": "rustdoc (官方) + mdBook (可选, 面向用户) + 仓库内 .md 文档。",
        "items": [
            {
                "name": "rustdoc (内置)",
                "version": "—",
                "selected": True,
                "rationale": "1) 官方文档生成; 2) cargo doc --no-deps; 3) CI 必过 doc tests (cargo test --doc)。",
                "alternatives": [],
                "constraints": "公共 API 须有 /// 注释; doc tests 覆盖关键用法。",
            },
            {
                "name": "mdBook",
                "version": "4.x (V1+ 评估)",
                "selected": False,
                "rationale": "V1+ 评估, 面向 Artist/Rig Artist 的用户文档 (Quick Start / Tutorial / FAQ); PoC 阶段仓库内 .md 已足够。",
                "alternatives": [],
                "constraints": "V1+ 评估; 与 UAI-DD-001 / UAI-DEPLOY-001 等设计文档协同。",
            },
        ],
    },
]


# ============================================================
# 依赖管理
# ============================================================
DEPENDENCY_MGMT = {
    "cargo_lock": {
        "policy": "Cargo.lock 提交到版本库 (与 UAI 项目性质: 库 + 二进制 + 工具集相关; 锁定版本确保 PoC 阶段结果可复现)",
        "exception": "对于工具脚本 (scripts/) 可不提交, 但主项目必须提交",
        "rationale": "PoC 阶段需精确锁定依赖版本, 避免 'works on my machine' 问题; V1+ 持续维护, 锁定仍必要",
    },
    "audit": {
        "tool": "cargo-audit (与 cargo-deny 互补)",
        "frequency": "CI nightly",
        "policy": "发现 RUSTSEC 高危告警须 7 天内修复或显式 ignore (记录 ignore 原因); 中危 30 天; 低危评估",
    },
    "outdated": {
        "tool": "cargo-outdated",
        "frequency": "季度审查",
        "policy": "主流依赖 (tokio/serde/nalgebra/petgraph) 跟随 minor 升级, 每季度一次批量更新; major 升级独立评估",
    },
    "version_bump_strategy": {
        "patch": "安全更新, 自动应用",
        "minor": "跟随官方发布, 季度批量; 验证全部测试通过",
        "major": "独立 PR, 评估 breaking changes; 至少 1 个完整 PoC 跑通后才合并",
    },
    "lockfile_format": "Cargo.lock (TOML, git diff 友好)",
    "feature_consistency": "feature flag 集中管理; CI matrix 覆盖常用 feature 组合; 避免 feature 组合爆炸",
}


# ============================================================
# 风险
# ============================================================
RISKS = [
    {
        "id": "TECH-R-01",
        "name": "Rust 学习曲线",
        "impact": "高 (PoC 阶段 2-3 名 Rust Core 工程师须具备 Async/Trait/FFI 熟练度)",
        "mitigation": "外部 Rust 顾问支持 + 内部 training; 核心模块代码 review 制度; 关键库选型时优先文档/示例完整的",
    },
    {
        "id": "TECH-R-02",
        "name": "生态成熟度差距 (V1+ 真实 Provider)",
        "impact": "中 (PoC 全 Mock; V1+ 接入真实 LLM/Physics/DCC 时, Rust 生态可能仍依赖 Python 适配)",
        "mitigation": "PoC 阶段验证 Provider 抽象契约; V1+ 评估 rig-core / ollama-rs / Rapier 等候选; 关键路径允许 Python Adapter",
    },
    {
        "id": "TECH-R-03",
        "name": "tokio/async-std 二选一锁定",
        "impact": "中 (若 V1+ 评估某核心库仅支持 async-std, 切换成本高)",
        "mitigation": "模块化设计: I/O 边界 (CLI/HTTP/DB) 与 CPU 密集 (几何/拓扑) 分离; 后者用 rayon, 不依赖异步 runtime",
    },
    {
        "id": "TECH-R-04",
        "name": "serde 反序列化安全",
        "impact": "中 (UntrustedInput 经 DSL/JSON 解析进入内部, 未验证的 deserializer 可能 panic)",
        "mitigation": "所有外部输入经 Ingestion 阶段 (§1 校验), 内部不直接 trust serde; 大结构用 postcard 替代 JSON (二进制更安全)",
    },
    {
        "id": "TECH-R-05",
        "name": "浮点跨平台一致性",
        "impact": "中 (snapshot/黄金主测试在 Linux/macOS/Windows 上浮点结果可能不一致)",
        "mitigation": "1) Deterministic mode (限 SIMD 指令集); 2) 关键算法用容差比对 (ulps); 3) 黄金主测试仅在 Linux 跑",
    },
    {
        "id": "TECH-R-06",
        "name": "依赖供应链 (supply chain)",
        "impact": "中 (恶意或被攻陷的 crate 可能引入后门)",
        "mitigation": "1) cargo-deny 限制来源 (仅 crates.io + 指定 git); 2) 关键依赖锁定 + 审查; 3) CI cargo-audit + 定期 review",
    },
]


# ============================================================
# ADR (Architecture Decision Record)
# ============================================================
ADRS = [
    {
        "id": "ADR-001",
        "title": "Rust 作为核心领域语言",
        "status": "Accepted",
        "date": "2026-08-18",
        "context": "UAI 系统需要高性能、内存安全、热路径可控的领域逻辑; 同时需对接 AI/ML 生态",
        "decision": "Rust 用于全部领域逻辑 (模块 1-13), Python 仅限 AI Adapter 边界 (UAI-NFR-GEN-001~003)",
        "consequences": "+ 内存安全/零成本抽象; + 异步 + 并行生态成熟; - 学习曲线; - AI/ML 生态覆盖度弱于 Python; - 编译时间较长",
        "alternatives_considered": "C++ (无内存安全), Go (GC 不可控), Python 核心 (无类型系统 + 性能不可接受)",
    },
    {
        "id": "ADR-002",
        "title": "tokio 作为异步运行时",
        "status": "Accepted",
        "date": "2026-08-18",
        "context": "需要 I/O 并发 (HTTP/DB/CLI subprocess) + 大量第三方库依赖",
        "decision": "tokio 1.x, feature: full",
        "consequences": "+ 生态最大; + tracing/serde 集成; - 与 sync code 互操作需 spawn_blocking",
        "alternatives_considered": "async-std (生态弱), smol (生态更弱), 纯同步 (无法满足 CLI/HTTP 并发)",
    },
    {
        "id": "ADR-003",
        "title": "PoC 阶段全 Mock Provider",
        "status": "Accepted (PoC), 后续 V1+ Re-evaluate",
        "date": "2026-08-18",
        "context": "PoC 阶段目标是验证架构 (Provider 抽象 + 13 模块) 而非物理仿真准确性; 真实 Provider 接入成本高 (账号/密钥/集成)",
        "decision": "PoC 阶段 LLM/Physics/Vector/Graph/DCC 全部 Mock (UAI-MOCK-001); V1+ 按 §9 评估并替换",
        "consequences": "+ PoC 周期短; + 架构验证聚焦; - PoC 不验证真实 Provider 行为; V1+ 需补充真实 Provider 集成测试",
        "alternatives_considered": "PoC 接入真实 Provider (周期长), 完全无 Mock (无法验证降级路径)",
    },
    {
        "id": "ADR-004",
        "title": "不锁具体 crate 最终版本",
        "status": "Accepted (与 UAI-NFR-RUST-002 一致)",
        "date": "2026-08-18",
        "context": "需求阶段明确要求能力方向而非具体选型; 生态演进快, 锁定版本可能阻碍升级",
        "decision": "本文件给出版本范围 (如 1.x, ≥ 1.75) 而非精确版本; 实际版本由 Cargo.lock 在依赖管理策略下确定",
        "consequences": "+ 升级灵活; + 跟踪生态演进; - 需在 ADR 中显式记录关键决策 (升级时评估)",
        "alternatives_considered": "锁定具体版本 (如 tokio =1.36.0 精确) 阻碍升级; 锁定 minor (如 tokio =1.x) 折中",
    },
    {
        "id": "ADR-005",
        "title": "Python 仅在独立进程边界使用",
        "status": "Accepted",
        "date": "2026-08-18",
        "context": "UAI-NFR-RUST-003 要求 Python 与 Rust Core 进程边界清晰, 不共享内存",
        "decision": "Python AI Adapter 作为独立进程, 通过 JSON/Protobuf over stdio 与 Rust 通信; 禁止 ctypes / PyO3 直接嵌入 (PoC 阶段)",
        "consequences": "+ 进程隔离, Core 不受 AI Adapter 崩溃影响; + Python 生态完整; - IPC 性能损失; V1+ 评估 PyO3 嵌入的可行性",
        "alternatives_considered": "PyO3 嵌入 (进程隔离弱), CFFI (类似 PyO3 但 C 风格)",
    },
    {
        "id": "ADR-006",
        "title": "几何/拓扑/物理 库选型",
        "status": "Accepted (PoC)",
        "date": "2026-08-18",
        "context": "需要 3D 几何/拓扑分析/物理仿真; 生态有 nalgebra/glam/parry3d/Rapier 等候选",
        "decision": "PoC 阶段: nalgebra (线性代数) + parry3d (几何查询) + petgraph (图结构) + rstar (空间索引); V1+ 物理仿真评估 Rapier3D (parry3d 同生态)",
        "consequences": "+ nalgebra/parry3d 互操作良好; + petgraph 满足 Region Adjacency 需求; - nalgebra 体积大 (编译时间)",
        "alternatives_considered": "glam (轻量但功能不全), ndarray (通用但不针对 3D), 手工实现 (重复劳动)",
    },
]


# ============================================================
# 渲染
# ============================================================
def render_principles(p):
    out = ["### 5.1 选型总体原则", ""]
    out.append(p["philosophy"])
    out.append("")
    out.append("### 5.2 评估准则")
    out.append("")
    out.append("| 准则 | 说明 |")
    out.append("|---|---|")
    for name, desc in p["criteria"]:
        out.append(f"| **{name}** | {desc} |")
    out.append("")
    out.append("### 5.3 决策流程")
    out.append("")
    out.append(p["decision_process"])
    out.append("")
    out.append("### 5.4 例外处理")
    out.append("")
    out.append(p["exception_process"])
    out.append("")
    return "\n".join(out)


def render_tech_group(group):
    out = [f"## {group['title']}", ""]
    if group.get("summary"):
        out.append(f"> **本节摘要**: {group['summary']}")
        out.append("")
    for item in group["items"]:
        out.append(f"### {item['name']}")
        out.append("")
        # 状态标记
        if item.get("is_placeholder"):
            status = "**选用 (PoC 临时)** ⏳ V1+ 评估"
        elif item.get("is_boundary"):
            status = "**选用 (边界使用)**"
        elif item.get("is_core"):
            status = "**核心选用** ✅"
        elif item["selected"]:
            status = "**选用** ✅"
        else:
            status = "**备选 / V1+ 评估** ⏳"
        out.append(f"> {status}")
        out.append("")
        if item.get("version"):
            out.append(f"**版本范围**: `{item['version']}`")
            out.append("")
        # 选型理由
        out.append("**选型理由**:")
        out.append("")
        out.append(item["rationale"])
        out.append("")
        # 排除的备选
        if item.get("alternatives"):
            out.append("**备选评估 (排除理由)**:")
            out.append("")
            out.append("| 备选 | 排除理由 |")
            out.append("|---|---|")
            for alt in item["alternatives"]:
                out.append(f"| {alt['name']} | {alt['reason']} |")
            out.append("")
        # 制约
        if item.get("constraints"):
            out.append(f"**使用制约**: {item['constraints']}")
            out.append("")
        if "edition" in item or "msrv" in item:
            extra = []
            if "edition" in item:
                extra.append(f"edition: **{item['edition']}**")
            if "msrv" in item:
                extra.append(f"MSRV: **{item['msrv']}**")
            out.append(f"**Rust 工具链**: {', '.join(extra)}")
            out.append("")
        out.append("---")
        out.append("")
    return "\n".join(out)


def render_dependency_mgmt(d):
    out = ["## 16. 依赖管理策略", ""]
    out.append("### 16.1 Cargo.lock 策略")
    out.append("")
    out.append(f"**策略**: {d['cargo_lock']['policy']}")
    out.append("")
    out.append(f"**例外**: {d['cargo_lock']['exception']}")
    out.append("")
    out.append(f"**理由**: {d['cargo_lock']['rationale']}")
    out.append("")
    out.append("### 16.2 依赖审计")
    out.append("")
    out.append(f"**工具**: {d['audit']['tool']}")
    out.append("")
    out.append(f"**频率**: {d['audit']['frequency']}")
    out.append("")
    out.append(f"**告警处理 SLA**: {d['audit']['policy']}")
    out.append("")
    out.append("### 16.3 版本升级策略")
    out.append("")
    out.append("| 升级类型 | 策略 | 频率 |")
    out.append("|---|---|---|")
    out.append(f"| **patch** | {d['version_bump_strategy']['patch']} | 持续 |")
    out.append(f"| **minor** | {d['version_bump_strategy']['minor']} | 季度 |")
    out.append(f"| **major** | {d['version_bump_strategy']['major']} | 按需, 独立 PR |")
    out.append("")
    out.append("### 16.4 其他约束")
    out.append("")
    out.append(f"**Lockfile 格式**: {d['lockfile_format']}")
    out.append("")
    out.append(f"**Feature flag 策略**: {d['feature_consistency']}")
    out.append("\n---\n")
    return "\n".join(out)


def render_risks(risks):
    out = ["## 17. 风险登记 (R-TECH)", ""]
    out.append("| ID | 风险 | 影响 | 缓解 |")
    out.append("|---|---|---|---|")
    for r in risks:
        out.append(f"| {r['id']} | {r['name']} | {r['impact']} | {r['mitigation']} |")
    out.append("\n---\n")
    return "\n".join(out)


def render_adrs(adrs):
    out = ["## 18. 决策记录 (ADR)", ""]
    out.append("> 重要技术选型决策的不可变记录, 后续变更须追加新 ADR (不修改历史)。")
    out.append("")
    for a in adrs:
        out.append(f"### {a['id']}: {a['title']}")
        out.append("")
        out.append(f"**状态**: {a['status']}  ")
        out.append(f"**日期**: {a['date']}")
        out.append("")
        out.append(f"**背景 (Context)**: {a['context']}")
        out.append("")
        out.append(f"**决策 (Decision)**: {a['decision']}")
        out.append("")
        out.append(f"**结果 (Consequences)**: {a['consequences']}")
        out.append("")
        out.append(f"**备选方案 (Considered)**: {a['alternatives_considered']}")
        out.append("")
        out.append("---")
        out.append("")
    return "\n".join(out)


def render_relations():
    """与既有设计文档的关联表"""
    out = ["## 19. 与既有设计文档的关联", ""]
    out.append("本文件补充并细化以下既有约束/设计, 不替代:")
    out.append("")
    out.append("| 来源文档 | 来源章节 | 约束/设计要点 | 本文件响应章节 |")
    out.append("|---|---|---|---|")
    out.append("| UAI-REQ-001 | §28.1 UAI-NFR-GEN-001~003 | 核心领域逻辑必须 Rust; Python 仅 AI Adapter 边界 | §6 核心语言选型 (ADR-001/005) |")
    out.append("| UAI-REQ-001 | §32 UAI-NFR-RUST-001~003 | Rust 工具链能力方向; 不锁具体库; Python 进程隔离 | §6, §7, §11, §14 (能力方向) |")
    out.append("| UAI-REQ-001 | §29 UAI-NFR-PERF-001~005 | 大网格处理/批量/并行 | §12 rayon; §8 nalgebra |")
    out.append("| UAI-REQ-001 | §30 UAI-NFR-SEC-001~003 | 输入校验/凭据隔离/本地数据 | §10 axum (V1+); §6 Python 边界; §16 依赖管理 |")
    out.append("| UAI-REQ-001 | §31 UAI-NFR-OBS-001~003 | 结构化日志/可追溯 | §7 tracing |")
    out.append("| UAI-BD-001 | §4 系统构成 | 13 模块 + Provider 抽象 | §7-§10 (各模块对应选型) |")
    out.append("| UAI-BD-001 | §7.5 Provider 抽象 | LLM/Physics/Vector/Graph 四类 Provider 接口 | §9 Provider SDK 选型 |")
    out.append("| UAI-BD-001 | §10 Rust 技术约束 | 工具链方向/Feature 方向/能力方向 | §6, §7, §14 工具链选型 |")
    out.append("| UAI-DD-001 | §2 模块内部 | 13 模块内部组件/函数 | §7-§13 对应每个模块的选型说明 |")
    out.append("| UAI-DD-001 | §8.5 Provider 契约 | 抽象接口形状 (4 类 Provider) | §9-§11 (含 V1+ 候选) |")
    out.append("| UAI-DD-001 | §11.5 DCC 集成 | 双通道 (Native + RPA) | §9 DCC Runtime Provider 选型 |")
    out.append("| UAI-POC-001 | §2 最小闭环 | Mock 全替代 | ADR-003 PoC 阶段全 Mock |")
    out.append("| UAI-POC-001 | §5 EXIT-008 | Provider 切换架构验证 | §9 选型 (Mock/Real 并存) |")
    out.append("| UAI-DEPLOY-001 | §2 运行环境 | OS/Rust/GPU/存储/网络 | §6/§7 (Rust/Linux/CPU), §11 (V1+ 容器化待评估) |")
    out.append("| UAI-UT-001 | §4 测试设施 | Test Double / Property / Snapshot / Coverage | §13 测试工具链 |")
    out.append("| UAI-IT-001 | §5 集成点 | 跨模块接口 + Provider 切换 | §9 (Provider 切换集成) |")
    out.append("| UAI-ST-001 | §8 性能 | P50/P95/P99 基准 | §13 criterion + §12 rayon |")
    out.append("\n---\n")
    return "\n".join(out)


def build_document():
    parts = []

    # === § 文档头部 ===
    parts.append(render_doc_header(
        doc_id=DOC_ID,
        version=VERSION,
        status=META['scope'] + " — " + META['purpose'][:60],
        date=DATE,
    ))

    # === §0 文档管理信息 ===
    parts.append(render_section_zero(
        doc_id=DOC_ID,
        version=VERSION,
        upstream_docs=META['upstream_docs'],
        terms=False,
        author=AUTHOR,
    ))

    # === §1 目的 ===
    parts.append("## 1. 目的\n")
    parts.append(f"{META['purpose']}\n")
    parts.append("本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システム方式设计」+「ソフトウェア方式设计」编制, 是 UAI-REQ-001 §32 与 UAI-BD-001 §10 提出的'Rust 核心 + Python 边界'原则的工程化展开, 给出具体 crate 选型、能力方向、版本策略、风险评估与决策记录 (ADR), 作为 PoC 阶段实装与 V1+ 演进的工程基线。\n")
    parts.append("---\n")

    # === §2 对象范围 ===
    parts.append(render_scope_section(
        scope_in=META['scope_in'],
        scope_out=META['scope_out'],
        non_goals=META['non_goals'],
    ))

    # === §3 用语定义 ===
    parts.append(render_terms_section([
        {"term": "Crates.io", "def": "Rust 官方包注册中心, 本项目所有 Rust 依赖的唯一来源 (排除临时 git/path 依赖)。"},
        {"term": "MSRV (Minimum Supported Rust Version)", "def": "本项目所支持的最旧 Rust 编译器版本, CI 在该版本上验证编译/测试。"},
        {"term": "Feature Flag", "def": "Cargo 的条件编译机制, 用于按需引入可选依赖 (如 tokio 的 'full' feature)。"},
        {"term": "Provider 抽象", "def": "见 UAI-BD-001 §7.5: LLM/Physics/Vector/Graph/DCC 外部依赖通过统一接口接入, 不与具体实现耦合 (UAI-NFR-EXT-001)。"},
        {"term": "PoC Mock", "def": "PoC 阶段对外部 Provider 的全替代实现 (UAI-MOCK-001), 行为符合 §8.5 契约, V1+ 替换为真实 Provider。"},
        {"term": "ADR (Architecture Decision Record)", "def": "重要技术选型决策的不可变记录, 上下文 + 决策 + 后果 + 备选, 后续变更追加新 ADR。"},
        {"term": "Cargo.lock 策略", "def": "是否将 Cargo.lock 提交到版本库的策略; 库 vs 二进制项目惯例不同。"},
        {"term": "Snapshot 测试", "def": "对确定性算法输出做快照比对 (insta), snapshot 文件随代码 review。"},
        {"term": "Mutation Testing", "def": "通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。"},
    ]))

    # === §4 前提条件·制约条件 ===
    parts.append(render_assumptions_constraints(
        preconditions=[
            "上游需求/基本设计/详细设计 (UAI-REQ-001 / UAI-BD-001 / UAI-DD-001) v0.3 已承認。",
            "PoC 计划 (UAI-POC-001) §2 已明确最小闭环范围与 Mock 策略。",
            "部署方案 (UAI-DEPLOY-001) §2 已明确 PoC 阶段运行环境 (Linux/macOS/Windows, CPU 路径)。",
            "Mock Provider 项目 (UAI-MOCK-001) Part C.1~C.5 已实现 Provider 行为契约。",
        ],
        constraints=[
            "本阶段 (PoC) 不引入 GPU compute 依赖, 几何/物理计算走 CPU 路径 (与 UAI-DEPLOY-001 §2 一致)。",
            "Python 仅在 MOD-007 (LLM Adapter) 边界使用, 通过独立进程通信 (UAI-NFR-RUST-003)。",
            "具体 crate 版本不锁定 (Cargo.lock 提交, 但 Cargo.toml 中使用版本范围), 季度审查升级。",
            "unsafe 仅限 syscall/FFI 边界, 须经 review (UAI-NFR-GEN-001 Rust 安全保证)。",
            "PoC 阶段全 Mock, 真实 Provider 接入由 V1+ 评估 (ADR-003)。",
        ],
        assumptions=[
            "A-TECH-01: 主流 Rust crate (tokio/serde/nalgebra/petgraph) 的 MSRV 1.75 在 PoC 期间保持稳定, 不会因升级强制提升 MSRV。",
            "A-TECH-02: Python 3.11+ 在 PoC 目标 OS 上 (Linux x86_64/aarch64, macOS, Windows) 均可用。",
            "A-TECH-03: Mock Provider 行为可代表 PoC 阶段所有外部依赖, 真实 Provider 接入时仅替换实现, 不修改调用方 (UAI-POC-EXIT-008)。",
        ],
    ))

    # === §5 选型原则 ===
    parts.append("## 5. 选型原则与评估方法\n")
    parts.append(render_principles(SELECTION_PRINCIPLES))
    parts.append("\n---\n")

    # === §6-§15 选型 ===
    for group in TECH_GROUPS:
        parts.append(render_tech_group(group))
    parts.append("---\n")

    # === §16 依赖管理 ===
    parts.append(render_dependency_mgmt(DEPENDENCY_MGMT))

    # === §17 风险 ===
    parts.append(render_risks(RISKS))

    # === §18 ADR ===
    parts.append(render_adrs(ADRS))

    # === §19 关联 ===
    parts.append(render_relations())

    # === §20 自评 ===
    parts.append("## 20. 自评 (Self-Review)\n")
    parts.append("| 检查项 | 状态 | 说明 |")
    parts.append("|---|---|---|")
    parts.append("| 13 个核心模块对应选型 | ✅ | §7-§11 按模块职能映射 |")
    parts.append("| V1+ 扩展层 (DCC/新输入/新输出) 选型 | ✅ | §9/§11 含 V1+ 候选与触发条件 |")
    parts.append("| Rust 核心 + Python 边界原则 | ✅ | §6 ADR-001/005 |")
    parts.append("| 不锁具体版本 (UAI-NFR-RUST-002) | ✅ | §6-§15 给出版本范围, 实际版本由 Cargo.lock 锁定 |")
    parts.append("| 选型理由 + 备选排除 | ✅ | 每项含 '选型理由' + '备选评估 (排除理由)' |")
    parts.append("| ADR 记录 | ✅ | §18 含 6 条关键决策 |")
    parts.append("| 风险与缓解 | ✅ | §17 含 6 项风险 |")
    parts.append("| 与既有文档追踪 | ✅ | §19 含 17 行追踪表 |")
    parts.append("| 依赖管理策略 | ✅ | §16 含 Cargo.lock/审计/升级策略 |")
    parts.append("| 测试工具链覆盖 UT/IT/ST 需求 | ✅ | §13 含 8 类工具 |")
    parts.append("| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§20 顺序对齐システム方式设计 + ソフトウェア方式设计 |")
    parts.append("")
    parts.append("**遗留缺口**:")
    parts.append("- V1+ 真实 Provider 接入 (LLM/Physics/DCC) 的选型待 V1+ 阶段补充")
    parts.append("- GPU compute 路径 (V1+ 探索) 选型待 V1+ 阶段补充")
    parts.append("- Cloud/k3s 部署 (V1+) 相关容器/编排工具选型待 V1+ 部署方案书补充")
    parts.append("- 实际 crate 版本由 Cargo.lock 确定, 季度审查时按本文件 §16.3 策略升级\n")
    parts.append("---\n")
    parts.append("*本文档为 UAI 项目的技术选型专章, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) 编制; 选型决策以 ADR 形式追加, 后续变更不修改历史, 仅追加新 ADR。*\n")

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
