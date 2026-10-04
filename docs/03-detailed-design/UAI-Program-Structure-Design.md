# Universal Articulation Intelligence — 程序结构设计 (Program Structure Design)

> **文档 ID**: `UAI-PROG-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

> ### ⚠️ 模块数量口径提示（2026-10-02 l4 审计加入）
>
> **本文件 §3 的"13 模块"是设计目标，不是实现现状。**
> commit `d31549e` 下 `uai-core/src/lib.rs` 实际只有 **9 个 `pub mod` 声明**。
> 逐条对账（完整表格见 [实现状态台账](../00-project-mgmt/UAI-Implementation-Status.md) §2，`UAI-IMPL-001`）：
>
> - **完全无代码**：`region`、`bottleneck`（本文件 §3 表中的第 4、5 号模块）
> - **无独立文件，被折叠**：`config`（折叠在 `pipeline.rs` 的 `PipelineConfig`）、
>   `io`（折叠在 `mesh.rs` 的 `fs::read`）
> - **有文件但是空壳**：`evidence`、`topology`、`joint`、`skeleton`、`pipeline`、`providers`
>
> 另外 `uai-core/src/lib.rs:3` 自身写作"13 个模块的根命名空间"，
> 与同文件 `:32-44` 的 9 个 `pub mod` 声明直接矛盾 —— 引用现状时请用 **9**，
> 引用设计意图时请写"设计 13 / 实现 9"。
>
> ⚠️ 附带：`lib.rs:26` 的"AC-01（结构证据生成）通过即视为 PoC 阶段退出"目前**未达成**
> （`evidence.rs` 无任何生产代码），该退出准则不得作为"PoC 可退出"的依据。

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 42 プログラム構造設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §1 プログラム構造設計

**本文档目的**: 定义 UAI 系统的**程序结构 (Program Structure)**, 包括 13 模块的依赖图、调用图、生命周期、数据流向, 作为架构实施的全局地图。

**适用读者**: 架构师、Rust Core 工程师、新成员 onboarding

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块依赖 + 调用图 + 生命周期 | Mavis |

## 1. 目的

为 UAI 实施提供**程序结构基线**, 回答:

1. **模块如何组织**: 13 个核心模块的依赖关系
2. **数据如何流转**: 输入 → 中间产物 → 输出的全链路
3. **调用顺序**: pipeline 的执行步骤
4. **生命周期**: 各对象的创建/使用/销毁时机

## 2. 范围

**包含**: 13 核心模块 + 4 Provider + 核心数据结构 + Pipeline 编排
**不包含**: 模块内部实现细节 (见 UAI-API-Reference) + 单元测试

## 3. 13 模块清单

| # | 模块名 | 职责 | 依赖 |
|---|---|---|---|
| 1 | `mesh` | 输入解析 + 几何计算 | (无) |
| 2 | `evidence` | 结构证据生成 + 特征提取 | mesh |
| 3 | `topology` | 拓扑图构建 + 区域划分 | mesh |
| 4 | `region` | 刚体/关节区域分类 | topology |
| 5 | `bottleneck` | Bottleneck 检测 | topology, evidence |
| 6 | `joint` | 关节假设生成 + DOF 表达 | bottleneck, region |
| 7 | `skeleton` | Universal Rig 骨架组装 | joint |
| 8 | `pipeline` | 主流程编排 | 全部模块 + providers |
| 9 | `error` | 统一错误类型 (UaiError) | (无) |
| 10 | `providers` | 4 Provider trait 定义 | error |
| 11 | `config` | 配置管理 (PipelineConfig) | error |
| 12 | `io` | 文件 IO + 序列化 | mesh, skeleton, evidence |
| 13 | `observability` | 日志 / 追踪 / 指标 | (无) |

## 4. 模块依赖图 (Dependency Graph)

```
                        ┌──────────────┐
                        │   pipeline   │ ← 顶层编排
                        └──────────────┘
                          │  │  │  │  │
            ┌─────────────┘  │  │  │  └─────────────┐
            ↓                ↓  ↓  ↓                ↓
       ┌─────────┐    ┌─────────┐ │ ┌─────────┐ ┌──────────┐
       │ mesh    │ ←→ │ topology│ │ │ joint   │ │ providers│
       └─────────┘    └─────────┘ │ └─────────┘ └──────────┘
            ↑                ↓   │     ↑            ↓
            │           ┌─────────┐│     │      ┌─────────────┐
            │           │ region  ││     │      │ llm         │
            │           └─────────┘│     │      │ physics     │
            │                ↓   ││     │      │ vector      │
            │           ┌─────────┐│     │      │ graph       │
            │           │bottleneck││    │      └─────────────┘
            │           └─────────┘│    │
            ↓                ↓   ││    ↓
       ┌─────────┐    ┌─────────┐││ ┌─────────┐
       │evidence │ ←→ │  ...    │││ │skeleton │
       └─────────┘    └─────────┘││ └─────────┘
                                  │↓
                              (中间产物)
```

**依赖规则**:
- **无环依赖**: 严格 DAG, 编译器强制
- **自底向上**: error / mesh / evidence 是叶子节点
- **pipeline 是唯一顶层**: 13 模块外不允许其他顶层逻辑

## 5. 调用图 (Call Graph)

### 5.1 主流程调用

```rust
fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput, UaiError> {
    // 1. 输入解析
    let mesh = mesh::parse(input)?;                              // [UAI-E-1001/1002]
    
    // 2. 拓扑构建
    let graph = topology::build_graph(&mesh)?;                   // [UAI-E-2001/2002]
    
    // 3. 区域划分 (并行 OK)
    let regions = topology::partition_regions(&graph)?;          // [UAI-E-2011/2012]
    
    // 4. 证据提取
    let evidences = evidence::extract_evidence(&mesh, &graph)?;  // [UAI-E-3030/3031]
    
    // 5. Bottleneck 检测
    let bottlenecks = topology::detect_bottlenecks(&graph)?;     // [UAI-E-2010]
    
    // 6. 关节推理 (LLM 增强)
    let joints = joint::infer_joints(&graph, &regions, &bottlenecks, &llm)?;  // [UAI-E-2020/3010]
    
    // 7. 关节层级验证
    joint::validate_hierarchy(&joints)?;                         // [UAI-E-2021]
    
    // 8. 骨架组装
    let skeleton = skeleton::build_skeleton(&joints)?;           // [UAI-E-2030]
    
    // 9. 物理验证
    let validation = physics.validate(&skeleton)?;               // [UAI-E-3020/3021]
    
    // 10. 置信度计算
    let confidence = compute_confidence(&evidences, &validation);
    
    // 11. 输出组装
    Ok(skeleton::to_rig_output(skeleton, evidences, confidence, metadata))
}
```

### 5.2 调用统计

| 步骤 | 复杂度 | 并行潜力 | 失败可能性 |
|---|---|---|---|
| 1 解析 | O(V + F) | 无 | 低 |
| 2 拓扑 | O(V + E) | 无 | 低 |
| 3 区域 | O(V) | 高 (独立区域并行) | 中 |
| 4 证据 | O(V + E) | 高 | 中 |
| 5 Bottleneck | O(V) | 高 | 中 |
| 6 关节 | O(B + R) | 中 | 高 (LLM 调用) |
| 7 验证 | O(J) | 无 | 低 |
| 8 骨架 | O(J log J) | 无 | 低 |
| 9 物理 | O(B·steps) | 中 | 中 |
| 10 置信度 | O(E + V) | 无 | 极低 |
| 11 输出 | O(J + E) | 无 | 极低 |

**总复杂度**: O(V + E + F + B + R + J + LLM_steps)
**V**: 顶点数, **E**: 边数, **F**: 三角面数, **B**: Bottleneck 数, **R**: 区域数, **J**: 关节数

## 6. 数据流图 (Data Flow)

```
┌─────────────┐
│ MeshInput   │ (用户输入)
└──────┬──────┘
       ↓ parse
┌─────────────┐
│ Mesh        │ (几何)
└──────┬──────┘
       ↓ build_graph
┌─────────────┐
│TopologyGraph│ (拓扑)
└──────┬──────┘
       ├─→ extract_evidence ──→ StructuralEvidence[] ──→ VectorIndex
       ├─→ partition_regions ─→ Region[]
       └─→ detect_bottlenecks → BottleneckCandidate[]
                                  ↓
                          infer_joints (用 LLM 增强)
                                  ↓
                              Joint[]
                                  ↓
                          build_skeleton
                                  ↓
                              Skeleton
                                  ↓
                          physics.validate
                                  ↓
                          ValidationReport
                                  ↓
                          compute_confidence
                                  ↓
┌─────────────┐
│ RigOutput   │ (最终输出)
│ - skeleton  │
│ - evidence  │
│ - confidence│
│ - metadata  │
└─────────────┘
```

## 7. 生命周期 (Lifecycle)

### 7.1 模块对象生命周期

| 对象 | 创建时机 | 销毁时机 | 引用计数 |
|---|---|---|---|
| `MeshInput` | 入口 | `parse()` 后释放 | 1 |
| `Mesh` | `parse()` | `run_pipeline()` 返回前 | 1 → 0 (移动到 graph) |
| `TopologyGraph` | `build_graph()` | `run_pipeline()` 返回前 | 1 |
| `Region[]` | `partition_regions()` | 推理完成后 | 临时 |
| `BottleneckCandidate[]` | `detect_bottlenecks()` | 关节推理完成后 | 临时 |
| `StructuralEvidence[]` | `extract_evidence()` | 输出时移到 `RigOutput` | 长期 |
| `Joint[]` | `infer_joints()` | 输出时移到 `Skeleton` | 中期 |
| `Skeleton` | `build_skeleton()` | `to_rig_output()` | 长期 |
| `RigOutput` | `to_rig_output()` | 用户释放 | 长期 |

### 7.2 Provider 生命周期

```rust
let llm: Box<dyn LlmProvider> = Box::new(MockLlmProvider::from_yaml(...)?);
let physics: Box<dyn PhysicsProvider> = Box::new(MockPhysicsProvider::default());
let vector: Box<dyn VectorProvider> = Box::new(InMemoryVectorProvider::new());
let graph: Box<dyn GraphProvider> = Box::new(PetgraphGraphProvider::new());

// Provider 在整个 pipeline 生命周期内保持
// 用 Arc<dyn Trait> 共享 (PoC 阶段用 Rc 也可, V1+ 必须 Arc)
let shared_llm: Arc<dyn LlmProvider> = Arc::from(llm);

// 传递给 pipeline
let output = run_pipeline(&input, &config)?;
```

**约束**:
- Provider 必须 `Send + Sync` (PoC 阶段)
- Provider 生命周期 ≥ Pipeline 生命周期
- 索引 (vector / graph) 可在多次 pipeline 间复用 (性能优化)

## 8. 错误传播路径

```
parse() error  ─→ UaiError::InvalidMeshFormat  ─→ run_pipeline() returns Err
                   ↓
              thiserror::Error display → "[UAI-E-1001] Invalid mesh format: ..."
                   ↓
              anyhow::Context 操作上下文 → "parsing mesh input"
                   ↓
              bin main() 打印 + exit(1)
```

**关键错误码** (详见 `UAI-ERR-001`):
- 1xxx: 输入解析错误 (Phase 13-15)
- 2xxx: 拓扑/几何分析错误 (Phase 16-17)
- 3xxx: Provider 调用错误 (Phase 51)
- 4xxx: IO 错误 (Phase 12, 102)
- 9xxx: 内部错误 (panic 兜底)

## 9. 并发模型 (Concurrency Model)

### 9.1 PoC 阶段 (ADR-006)

- **同步执行**: 默认单线程
- **CPU bound 并行**: 用 `rayon::par_iter()` (3, 4, 5 步可并行)
- **共享状态**: `Arc<dyn Trait>` 共享 Provider

```rust
use rayon::prelude::*;

let regions: Vec<Region> = regions
    .par_iter()
    .map(|r| classify_region(r))
    .collect();
```

### 9.2 V1+ 阶段

- **IO bound 异步**: LLM 调用改 async
- **Provider trait 异步**: `async fn infer()`
- **tokio runtime**: 启用

## 10. 内存布局 (Memory Layout)

| 对象 | 估算大小 (5K-triangle mesh) | 生命周期 |
|---|---|---|
| `MeshInput` | ~1KB (路径) | 临时 |
| `Mesh` | ~1MB (5K 顶点 × 12 字节) | 中期 |
| `TopologyGraph` | ~500KB (5K 节点 + 15K 边) | 中期 |
| `Region[]` | ~10KB (10-100 区域) | 临时 |
| `StructuralEvidence[]` | ~200KB (向量 + 子图) | 长期 |
| `Joint[]` | ~5KB (10-50 关节) | 中期 |
| `Skeleton` | ~10KB | 长期 |
| `RigOutput` | ~250KB | 长期 |
| **峰值** | **~2MB** | — |

**PoC 内存预算**: < 4GB (开发机) / < 512MB (生产机)

## 11. 启动序列 (Bootstrap)

```rust
fn main() -> anyhow::Result<()> {
    // 1. 初始化日志
    observability::init();
    
    // 2. 加载配置
    let config = PipelineConfig::from_file("config.toml")?;
    
    // 3. 初始化 Provider
    let llm = init_llm_provider(&config)?;
    let physics = init_physics_provider(&config)?;
    let vector = init_vector_provider(&config)?;
    let graph = init_graph_provider(&config)?;
    
    // 4. CLI 参数解析
    let args = CliArgs::parse();
    
    // 5. 执行 pipeline
    let input = MeshInput::from_file(&args.input)?;
    let output = run_pipeline(&input, &config)?;
    
    // 6. 导出
    output.save_json(&args.output)?;
    
    Ok(())
}
```

## 12. 自评

**完整性**: ✓ 13 模块依赖 + 调用图 + 数据流 + 生命周期 + 错误传播
**可执行性**: ✓ PoC 实施时可按此结构搭建 workspace
**可追溯性**: ✓ 关联 UAI-API-Reference, UAI-DICT-001, UAI-ERR-001
**下一步**: PoC 启动后, 按此结构建立 `uai-core` 的 module 划分

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块 + 完整调用图 | Mavis |
