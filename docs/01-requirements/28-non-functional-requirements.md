# §28. Non-functional Requirements

> 📄 **来源**: `UAI-REQ-001 §28` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [27-functional-summary](27-functional-summary.md) | ➡️ 下一节: [29-performance-requirements](29-performance-requirements.md)

---


### 28.1 通用非功能需求

| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-GEN-001 | 核心领域逻辑语言约束 | 核心业务逻辑、几何/拓扑处理、图结构处理、Rig 数据处理、Structural DSL Parser、Rig Compiler、物理验证协调、网络服务、Worker、CLI、数据流水线须使用 Rust 实现 | MUST |
| UAI-NFR-GEN-002 | Python 使用边界 | 仅当 Rust 生态缺少可用实现、某 AI/ML 框架必须通过 Python 调用、研究模型仅有 Python 官方实现，或引入 Python 能显著降低研究风险时，方可引入 Python，且仅限 AI 推理/训练适配层 | MUST |
| UAI-NFR-GEN-003 | Python 不得承载核心领域逻辑 | 核心领域模型、规则、数据契约、图结构、DSL、验证逻辑必须保留在 Rust 侧；Python 组件须通过明确边界接口（Adapter）与 Rust Core 交互 | MUST |

### 28.2 可扩展性

| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-EXT-001 | Backend 可替换性 | LLM Provider、Geometry Backend、Graph Database、Vector Database、Physics Engine、GPU Runtime、AI Model 须通过抽象接口接入，核心领域模型不得与具体 Provider 强绑定 | MUST |

### 28.3 部署约束

| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-DEPLOY-001 | Local-first | 系统首个可用形态须支持本地单机部署，无需依赖云服务 | MUST |
| UAI-NFR-DEPLOY-002 | 云端部署预留 | 架构须为未来 Cloud/k3s 部署预留扩展空间，但不得在需求阶段强制过早微服务化 | SHOULD |
| UAI-NFR-DEPLOY-003 | 部署形态分级 | 需求须区分 Library / Process / Worker / Service / GPU Worker 五种部署单元角色，具体拆分留待设计阶段 | MUST |
