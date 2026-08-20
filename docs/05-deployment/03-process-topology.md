# §3. 进程拓扑设计（UAI-DEPLOY-TOPO-*）

> 📄 **来源**: `UAI-DEPLOY-001 §3` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [02-runtime-environment](02-runtime-environment.md) | ➡️ 下一节: [04-build-release](04-build-release.md)

---


### 3.1 PoC（最小闭环）拓扑

```
┌─────────────────────────────────────────────┐
│           uai-cli （单一本地进程）              │
│                                               │
│  Ingestion → Geometry → Topology → Decomp    │
│      → DSL Layer → Rig Compiler              │
│      → Retrieval(Mock) → LLM Adapter(Mock)   │
│      → Physics(Mock) → Confidence            │
│                                               │
│  本地文件：                                    │
│   - 资产文件（输入 Mesh）                       │
│   - ProcessingRun / Hypothesis 等结构化输出     │
│     （PoC 阶段落盘为本地文件，见 §3.3）           │
└─────────────────────────────────────────────┘
```

设计要点（UAI-DEPLOY-TOPO-001）：PoC 阶段不引入网络服务、不引入独立 Graph/Vector Store 进程，所有 Provider（含 Mock）均以进程内 trait/接口调用形式存在，避免过早引入进程间通信复杂度（呼应需求 UAI-NFR-DEPLOY-004）。

### 3.2 MVP 拓扑（在 PoC 基础上的差异点）

```
┌─────────────────────────────────────────────┐
│         uai-service （本地长驻进程/CLI 均可）    │
│  模块 1-4, 6, 8, 10, 11, 13：进程内             │
│                                               │
│  模块 5 Retrieval  ──────▶ 可配置：             │
│                             本地嵌入式 Vector/   │
│                             Graph 存储，或        │
│                             远程 Provider         │
│  模块 7 LLM Adapter ─────▶ 可配置：本地/远程 LLM  │
│  模块 9 Physics     ─────▶ 可配置：本地/远程物理   │
│                             引擎                  │
│  模块 12 Learning Loop ──▶ 独立异步 Worker 进程    │
│                            （可选，MVP 阶段可禁用） │
└─────────────────────────────────────────────┘
```

差异点（UAI-DEPLOY-TOPO-002）：MVP 阶段 Provider 从"全 Mock"变为"可配置 Mock/真实"，通过 §5 配置管理统一切换，核心模块代码不感知差异（对应 PoC 计划书 EXIT-008 的架构验证目标）。

### 3.3 数据存储的 PoC 简化方案

| 数据类别 | PoC 阶段实现方式 | 依据 |
|---|---|---|
| 原始 Mesh/资产 | 本地文件系统目录 | UAI-DD-001 §3.1 |
| Instance Graph（Region/RelationEdge/Hypothesis 等） | 进程内内存结构 + 运行结束后序列化为本地 JSON/文件（不引入真实图数据库） | 简化自 UAI-BD-001 §6，符合"图数据库不存原始几何"的边界（本阶段图数据库本身也用文件模拟） |
| Experience/Pattern Graph | PoC 阶段不落地（模块 011/012 不在最小闭环范围内，见 PoC 计划书 §2.2） | — |

> 明确声明：本阶段"用本地文件模拟图存储"是刻意的范围收窄，不是最终架构决策；真实图数据库/向量数据库的选型与拓扑设计留待 V1 部署方案书。

---
