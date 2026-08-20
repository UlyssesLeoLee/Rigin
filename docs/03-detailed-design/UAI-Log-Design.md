# Universal Articulation Intelligence — 日志设计 (Log Design)

> **文档 ID**: `UAI-LOG-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 51 ログ設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §9 ログ設計

**本文档目的**: 定义 UAI 系统的**日志规范**, 包括日志级别、格式、字段、聚合策略, 支持调试、监控、审计需求。

**适用读者**: Rust Core 工程师、运维、QA

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：日志级别 + 格式 + 字段 + tracing 配置 | Mavis |

## 1. 目的

为 UAI 系统提供统一的日志规范:

1. **结构化日志**: JSON 格式便于聚合
2. **可分级**: ERROR / WARN / INFO / DEBUG / TRACE
3. **可过滤**: 按模块 / 级别 / 用户
4. **可关联**: 通过 trace_id 关联一次完整处理

## 2. 范围

**包含**: 日志级别 / 格式 / 字段 / 配置 / 最佳实践
**不包含**: 监控 / 指标 (见 UAI-CICD-001) / 告警 (见 UAI-OPS-001)

## 3. 日志级别

| 级别 | 含义 | 何时用 | 输出位置 |
|---|---|---|---|
| **ERROR** | 不可恢复错误 | 失败 + 已记录到 UaiError | stderr + JSON |
| **WARN** | 可恢复问题 | 降级 / 重试 / 跳过 | stderr + JSON |
| **INFO** | 关键节点 | pipeline 启动/完成 / 重要决策 | stderr + JSON |
| **DEBUG** | 调试信息 | 中间结果 / 性能数据 | stderr only (PoC) |
| **TRACE** | 详细追踪 | 每次函数调用 | stderr only (PoC) |

**PoC 默认**: INFO
**V1+ 生产**: INFO (CRITICAL 错误), 关闭 DEBUG/TRACE
**调试时**: DEBUG (用 `RUST_LOG=uai_core=debug` 环境变量)

## 4. 日志格式

### 4.1 JSON 格式 (推荐, PoC + V1+)

```json
{
  "timestamp": "2026-08-20T10:30:45.123456Z",
  "level": "INFO",
  "target": "uai_core::topology::detect_bottlenecks",
  "message": "Bottleneck detection completed",
  "trace_id": "abc-123-def-456",
  "span_id": "span-789",
  "module": "topology",
  "duration_ms": 1234,
  "fields": {
    "input_vertices": 5000,
    "bottlenecks_found": 8
  },
  "file": "src/topology.rs",
  "line": 142
}
```

### 4.2 Pretty 格式 (本地开发, DEBUG)

```
2026-08-20T10:30:45.123Z  INFO uai_core::topology: Bottleneck detection completed
   input_vertices: 5000
   bottlenecks_found: 8
   duration_ms: 1234
```

## 5. 字段约定

### 5.1 标准字段 (所有日志)

| 字段 | 类型 | 说明 |
|---|---|---|
| `timestamp` | ISO 8601 UTC | 事件时间 |
| `level` | string | ERROR / WARN / INFO / DEBUG / TRACE |
| `target` | string | Rust module path |
| `message` | string | 简明描述 |
| `trace_id` | UUID | 关联一次完整 pipeline 调用 |

### 5.2 Span 字段 (结构化追踪)

| 字段 | 类型 | 说明 |
|---|---|---|
| `span_id` | string | 当前 span ID |
| `parent_span_id` | string | 父 span ID (嵌套) |
| `operation` | string | 操作名 (e.g. "infer_joints") |

### 5.3 业务字段 (按模块)

| 字段 | 类型 | 模块 | 说明 |
|---|---|---|---|
| `input_file` | string | mesh | 输入文件路径 |
| `input_format` | string | mesh | OBJ/GLTF/FBX |
| `vertex_count` | int | topology | 顶点数 |
| `triangle_count` | int | topology | 三角面数 |
| `bottleneck_count` | int | bottleneck | Bottleneck 数 |
| `region_count` | int | region | 区域数 |
| `joint_count` | int | joint | 关节数 |
| `bone_count` | int | skeleton | 骨骼数 |
| `evidence_count` | int | evidence | 证据数 |
| `duration_ms` | int | pipeline | 步骤耗时 |
| `confidence_value` | float | confidence | 置信度 |
| `provider_name` | string | providers | Provider 名 (Mock/OpenAI) |
| `llm_latency_ms` | int | providers | LLM 响应时间 |
| `memory_bytes` | int | observability | 内存使用 |

### 5.4 错误字段 (ERROR / WARN)

| 字段 | 类型 | 说明 |
|---|---|---|
| `error_code` | string | UAI-E-XXXX |
| `error_message` | string | 错误信息 |
| `error_context` | object | 操作上下文 (e.g. { "operation": "parse_mesh", "file": "cube.obj" }) |
| `stack_trace` | string | (PoC 关闭, V1+ 开启) |

## 6. Span 追踪

### 6.1 Span 模型

```
[Pipeline run_pipeline] (root span)
  ├── [mesh::parse]
  ├── [topology::build_graph]
  ├── [topology::partition_regions]
  │     └── [classify_region] (× N, parallel)
  ├── [evidence::extract_evidence]
  ├── [topology::detect_bottlenecks]
  ├── [joint::infer_joints]
  │     └── [llm::infer] (× N, parallel)
  ├── [joint::validate_hierarchy]
  ├── [skeleton::build_skeleton]
  └── [physics::validate]
```

### 6.2 Trace ID 传播

```rust
use tracing::{info, instrument, Instrument};
use uuid::Uuid;

#[instrument(skip(input, config), fields(vertex_count))]
pub fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput, UaiError> {
    let trace_id = Uuid::new_v4();
    let span = tracing::info_span!("pipeline", trace_id = %trace_id);
    
    async {
        let mesh = mesh::parse(input).instrument(tracing::info_span!("mesh::parse")).await?;
        // ...
    }
    .instrument(span)
    .await
}
```

## 7. 模块化日志配置

### 7.1 tracing Subscriber 配置 (PoC)

```rust
// uai-core/src/observability.rs
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

pub fn init() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));
    
    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_line_number(true)
        .with_file(false);
    
    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .init();
}
```

### 7.2 生产配置 (V1+, JSON 输出)

```rust
pub fn init_production() {
    let env_filter = EnvFilter::new("info,uai_core=info");
    
    let json_layer = fmt::layer()
        .json()
        .with_current_span(true)
        .with_span_list(false)
        .with_target(true);
    
    tracing_subscriber::registry()
        .with(env_filter)
        .with(json_layer)
        .init();
}
```

### 7.3 环境变量控制

```bash
# 全部 INFO
RUST_LOG=info ./uai-cli

# 指定模块 DEBUG
RUST_LOG=uai_core::topology=debug,info ./uai-cli

# 全部 TRACE (开发)
RUST_LOG=trace ./uai-cli

# 关闭某个模块
RUST_LOG=info,uai_core::evidence=off ./uai-cli
```

## 8. 日志使用规范

### 8.1 必须 (MUST)

- **错误必须记录**: 任何 `Err(_)` 路径必须有 ERROR 日志
- **关键节点 INFO**: pipeline 启动 / 阶段完成 / 重要决策
- **敏感信息脱敏**: 不打印 API key, file path 中不含 token
- **使用结构化字段**: `info!(vertex_count = 100, "parsed mesh")` 而非拼接字符串

### 8.2 禁止 (MUST NOT)

- **禁止 println! / eprintln!**: 一律用 `tracing` macro
- **禁止泄露敏感数据**: API key, 用户数据, 内部 IP
- **禁止循环内 INFO**: DEBUG 而非 INFO (噪音)
- **禁止 span 内重复记录**: parent 已有, child 不重复

### 8.3 建议 (SHOULD)

- **关键路径加 span**: 用 `#[instrument]` 自动追踪
- **耗时操作记录 duration**: `info!(duration_ms, "completed")`
- **错误带 error_code**: `error!(error_code = "UAI-E-2010", "bottleneck failed")`

## 9. 日志示例

### 9.1 Pipeline 完整日志 (PoC, 一次成功调用)

```json
{"timestamp":"2026-08-20T10:30:45.001Z","level":"INFO","target":"uai_core::pipeline","message":"Pipeline started","trace_id":"abc-123","vertex_count":5000,"format":"OBJ","coord_system":"YUpZForwardRH"}
{"timestamp":"2026-08-20T10:30:45.050Z","level":"INFO","target":"uai_core::mesh","message":"Parsed mesh","vertices":5000,"triangles":10000}
{"timestamp":"2026-08-20T10:30:45.150Z","level":"INFO","target":"uai_core::topology","message":"Built topology graph","nodes":5000,"edges":15000}
{"timestamp":"2026-08-20T10:30:45.250Z","level":"INFO","target":"uai_core::topology","message":"Detected bottlenecks","count":8,"min_degree":4,"curvature_threshold":0.5}
{"timestamp":"2026-08-20T10:30:46.500Z","level":"INFO","target":"uai_core::joint","message":"Inferred joints","count":8,"provider":"MockLlmProvider"}
{"timestamp":"2026-08-20T10:30:46.700Z","level":"WARN","target":"uai_core::evidence","message":"Degenerate triangle skipped","count":12,"original_count":10012}
{"timestamp":"2026-08-20T10:30:46.750Z","level":"INFO","target":"uai_core::skeleton","message":"Built skeleton","joints":8,"bones":7}
{"timestamp":"2026-08-20T10:30:46.800Z","level":"INFO","target":"uai_core::physics","message":"Validation passed","report":"...","provider":"MockPhysicsProvider"}
{"timestamp":"2026-08-20T10:30:46.850Z","level":"INFO","target":"uai_core::pipeline","message":"Pipeline completed","duration_ms":1849,"confidence":0.85}
```

### 9.2 错误日志

```json
{"timestamp":"2026-08-20T10:30:46.500Z","level":"ERROR","target":"uai_core::topology","message":"Bottleneck detection failed","error_code":"UAI-E-2010","error_message":"no vertices with degree >= 4 in mesh","error_context":{"input_vertices":100,"min_degree":4},"trace_id":"abc-123"}
```

### 9.3 性能日志 (DEBUG)

```json
{"timestamp":"2026-08-20T10:30:45.250Z","level":"DEBUG","target":"uai_core::topology","message":"Bottleneck detection step","duration_ms":15,"algorithm":"degree+curvature","vertices_scanned":5000}
```

## 10. 日志聚合 (V1+)

### 10.1 输出目标

| 环境 | 输出 | 工具 |
|---|---|---|
| 本地开发 | stderr (pretty) | terminal |
| PoC 演示 | stderr (JSON) + 文件 | cat + jq |
| V1+ 测试 | stdout/stderr | test runner |
| V1+ 生产 | stdout (JSON) → Loki / ELK | Promtail / fluentd |

### 10.2 告警规则 (V1+)

| 告警 | 条件 | 级别 |
|---|---|---|
| Pipeline 失败率 | > 5% 持续 5 分钟 | P1 |
| 步骤耗时超限 | p99 > SLA 持续 10 分钟 | P2 |
| ERROR 日志激增 | > 10/min | P1 |
| 内存泄漏 | RSS 持续增长 > 1h | P2 |

## 11. 与其他系统的集成

### 11.1 与追踪 (Tracing) 集成

```rust
// tracing crate 内置 OpenTelemetry 兼容
// 可导出到 Jaeger / Tempo
use opentelemetry::global;

pub fn init_with_tracing() {
    let tracer = opentelemetry_jaeger::new_agent_pipeline()
        .with_service_name("uai-core")
        .install_batch(opentelemetry::runtime::Tokio)?;
    
    let opentelemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);
    tracing_subscriber::registry()
        .with(EnvFilter::new("info"))
        .with(fmt::layer().json())
        .with(opentelemetry_layer)
        .init();
}
```

### 11.2 与指标 (Metrics) 集成

```rust
// 同一 span 内可同时记录指标
use metrics::{counter, histogram};

pub fn record_pipeline_metrics(duration: Duration, success: bool) {
    histogram!("uai.pipeline.duration_ms").record(duration.as_millis() as f64);
    counter!("uai.pipeline.runs", "success" => success.to_string()).increment(1);
}
```

## 12. 自评

**完整性**: ✓ 5 级别 + JSON/Pretty 双格式 + 字段约定 + tracing 配置
**可执行性**: ✓ Rust 实施时按此配置 tracing
**可追溯性**: ✓ 关联 UAI-CICD-001 (CI 日志), UAI-OPS-001 (监控告警)
**下一步**: PoC 实施时按此规范配置 tracing; CI 收集 JSON 日志

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：5 级别 + JSON + tracing | Mavis |
