# §11. HTTP/RPC 与序列化 (V1+)

> 📄 **来源**: `UAI-TECH-001 §11` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [10-knowledge-providers](10-knowledge-providers.md) | ➡️ 下一节: [12-parallelism](12-parallelism.md)

---


> **本节摘要**: axum (HTTP) + tonic (gRPC, 可选), 序列化 JSON 主 / Protobuf 备。

### axum

> **选用** ✅

**版本范围**: `0.7.x`

**选型理由**:

1) tokio 官方推荐 Web 框架; 2) 类型安全路由 + extractor; 3) tower 生态中间件 (auth/rate-limit/tracing); 4) 与 tracing 集成, 满足 UAI-NFR-OBS-001 结构化日志。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| actix-web | 成熟但 tokio 集成需 adapter; 生态略弱; 不选。 |
| rocket | API 设计良好但生态小于 axum; 评估。 |

**使用制约**: V1+ 启用; PoC 阶段仅 CLI (无 HTTP); 强制 TLS (UAI-NFR-SEC-002); 认证 (JWT) + 限流 (governor) 中间件。

---

### tonic (gRPC, V1+ 可选)

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.11.x`

**选型理由**:

1) V1+ 可选, 与 HTTP 并存, 适合内部服务调用; 2) 强类型契约 (proto); 3) 但增加 proto 维护成本, PoC 阶段不引入。

**使用制约**: V1+ 评估; 字段类型与 axum (JSON) 保持一致 (UAI-NFR-EXT-001)。

---
