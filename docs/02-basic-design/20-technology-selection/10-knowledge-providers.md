# §10. 知识库与外部 Provider 选型

> 📄 **来源**: `UAI-TECH-001 §10` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [09-physics-providers](09-physics-providers.md) | ➡️ 下一节: [11-http-rpc](11-http-rpc.md)

---


> **本节摘要**: Vector: in-memory (PoC) / LanceDB (V1+); Graph: in-memory (PoC) / petgraph-on-disk (V1+); LLM: Mock (PoC) / async-openai (V1+)。

### Vector Store: in-memory (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `—`

**选型理由**:

PoC 阶段使用 HNSW 或简单余弦相似度的内存实现, 满足 UAI-MOCK-001 Part C.3 Mock Vector 行为契约; 不引入真实向量库, 避免 PoC 阶段外部依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| LanceDB (embedded) | V1+ 候选, 嵌入式向量 DB, 单文件存储; 适合中小规模。 |
| Qdrant (in-process) | Qdrant 客户端 + in-process 模式, V1+ 评估; 当前生态 Rust 绑定仍在演进。 |
| pgvector (via sqlx) | V1+ 候选, 与 PostgreSQL 复用, 适合已有 PG 部署。 |

**使用制约**: PoC 阶段不引入磁盘存储; V1+ 评估至少 2 个候选并跑基准。

---

### Graph Store: in-memory petgraph (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `—`

**选型理由**:

PoC 阶段使用 petgraph (与 §8 一致) 内存结构 + JSON 序列化快照, 满足 UAI-MOCK-001 Part C.3 Mock Graph 行为契约; 满足 UAI-DATA-004 (失败案例保留) 与 UAI-FR-LEARN-002 (失败不丢弃)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| Sled (embedded KV) | PoC 可考虑作为简单持久化, 但 graph 查询能力不足。 |
| Neo4j + Bolt | V1+ 候选, 需独立部署, 适合大规模图。 |
| TerminusDB | V1+ 候选, git-like 版本化 graph, 适合学习闭环。 |

**使用制约**: PoC 用 in-memory petgraph + JSON 持久化; V1+ 评估真实图 DB。

---

### LLM Provider SDK: async-openai (V1+ 候选)

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.20.x (V1+ 候选)`

**选型理由**:

1) OpenAI 兼容 API (GPT-4 / Claude / 本地 vLLM 等); 2) 异步支持, 与 tokio 集成; 3) V1+ 替代 Mock LLM, PoC 阶段不引入真实 API key。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| rig-core (Rust LLM 框架) | V1+ 评估, 内置多 Provider 抽象, 与 UAI-NFR-EXT-001 一致; 当前生态较新。 |
| ollama-rs (本地 LLM) | V1+ 候选, 支持本地 Ollama server, 适合 Local-first 部署。 |

**使用制约**: PoC 阶段使用 UAI-MOCK-001 Mock LLM (三模式: Normal/Timeout/UnparsableDsl); 真实接入须显式 --enable-cloud-llm flag; 密钥通过 env 注入 (UAI-NFR-SEC-002)。

---
