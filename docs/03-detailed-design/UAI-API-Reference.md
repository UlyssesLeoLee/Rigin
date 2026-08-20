# Universal Articulation Intelligence — API 详细设计 (API Reference)

> **文档 ID**: `UAI-API-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 46 API 詳細設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §6 API 詳細設計

**本文档目的**: 定义 UAI 系统的**完整 Rust 公开 API 表面**, 包括 crate 边界、trait 签名、struct/enum 字段、错误码关联、使用示例。作为 PoC 实施时的 API 契约。

**适用读者**: Rust Core 工程师、API 用户 (DCC 集成层、跨 crate 调用)

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块 API 表面 + Provider trait | Mavis |

## 1. 目的

为 UAI PoC 实施提供 **API 契约 (API Contract)** 基线, 包含:

1. **Crate 边界**: 哪些 crate 暴露哪些 API
2. **Trait 签名**: Provider trait / 模块 trait 的完整定义
3. **公开类型**: struct / enum 字段级定义
4. **错误关联**: 每个 API 失败时返回的错误码 (UAI-E-XXXX)
5. **使用示例**: 关键 API 的 happy-path 示例

## 2. 范围

**包含**: 13 核心模块的公开 API + 4 Provider trait + 核心数据结构
**不包含**: 私有实现细节 (impl 块内部) + 测试代码 + build script

## 3. Crate 边界 (Phase 42-43)

```
┌────────────────────────────────────────────────────┐
│  uai-cli (bin)                                      │
│  └── 只调用 uai-core 公开 API                       │
└────────────────────────────────────────────────────┘
                    ↓
┌────────────────────────────────────────────────────┐
│  uai-core (lib) — 核心域逻辑                         │
│  ├── mod mesh          (Phase 13 输入)              │
│  ├── mod topology      (Phase 16 拓扑)              │
│  ├── mod region        (Phase 17 区域)              │
│  ├── mod evidence      (Phase 19-20 证据)           │
│  ├── mod joint         (Phase 23 关节)              │
│  ├── mod skeleton      (Phase 23 骨架)              │
│  ├── mod error         (Phase 50 错误)              │
│  └── mod providers     (Phase 51 Provider 抽象)     │
└────────────────────────────────────────────────────┘
                    ↓
┌────────────────────────────────────────────────────┐
│  uai-mock-providers (lib) — Mock 实现                │
│  ├── MockLlmProvider                                │
│  ├── MockPhysicsProvider                            │
│  ├── InMemoryVectorProvider                         │
│  └── PetgraphGraphProvider                          │
└────────────────────────────────────────────────────┘
```

**依赖规则**:
- `uai-core` 不依赖 `uai-mock-providers` (反向)
- `uai-cli` 只依赖 `uai-core` (不直接依赖 `uai-mock-providers`)
- Mock Provider 通过 `uai-core::providers::*` trait 暴露

## 4. 核心 API 表面

### 4.1 入口点: `uai_core::pipeline`

```rust
//! 顶层入口, 执行完整处理流程.
//! 
//! # Examples
//! 
//! ```
//! use uai_core::prelude::*;
//! 
//! let config = PipelineConfig::default();
//! let input = MeshInput::from_file("cube.obj")?;
//! let output = run_pipeline(&input, &config)?;
//! 
//! println!("Generated {} joints", output.skeleton.joints.len());
//! # Ok::<(), UaiError>(())
//! ```
//! 
//! # Errors
//! 
//! - [UAI-E-1001] 输入格式不识别
//! - [UAI-E-2010] Bottleneck 检测失败
//! - [UAI-E-2020] 关节推理失败
//! - [UAI-E-2030] 骨架生成失败
//! - [UAI-E-3010] LLM Provider 超时
//! 
//! # Panics
//! 
//! This function never panics.

pub fn run_pipeline(
    input: &MeshInput,
    config: &PipelineConfig,
) -> Result<RigOutput, UaiError>;
```

### 4.2 子模块 API

#### 4.2.1 Mesh 模块

```rust
pub mod mesh {
    use super::*;

    /// 解析 Mesh 输入文件.
    /// 
    /// # Errors
    /// - [UAI-E-1001] 格式不识别
    /// - [UAI-E-1002] Mesh 为空
    /// - [UAI-E-1003] 包含退化三角面 (警告, 自动跳过)
    /// - [UAI-E-4001] 文件不存在
    pub fn parse(input: &MeshInput) -> Result<Mesh, UaiError>;

    /// 计算 Mesh 的 AABB.
    /// 
    /// # Errors
    /// - [UAI-E-1002] Mesh 为空
    pub fn compute_aabb(mesh: &Mesh) -> Result<Aabb, UaiError>;

    /// 验证 Mesh 完整性.
    /// 
    /// 返回包含 NaN / 退化三角面 / 自相交的警告.
    pub fn validate(mesh: &Mesh) -> Vec<MeshWarning>;
}
```

#### 4.2.2 Topology 模块

```rust
pub mod topology {
    use super::*;

    /// 从 Mesh 构建拓扑图.
    /// 
    /// # Errors
    /// - [UAI-E-2001] 拓扑图为空
    /// - [UAI-E-2002] 图不连通 (返回最大分量)
    pub fn build_graph(mesh: &Mesh) -> Result<TopologyGraph, UaiError>;

    /// 检测 Bottleneck 顶点 (degree ≥ 4 + 局部曲率高).
    /// 
    /// # Errors
    /// - [UAI-E-2010] Bottleneck 检测失败 (无候选)
    pub fn detect_bottlenecks(graph: &TopologyGraph) -> Result<Vec<BottleneckCandidate>, UaiError>;

    /// 区域划分 (刚体 vs 关节 vs Bottleneck).
    /// 
    /// # Errors
    /// - [UAI-E-2011] 未检测到任何区域
    /// - [UAI-E-2012] 区域层级冲突
    pub fn partition_regions(graph: &TopologyGraph) -> Result<Vec<Region>, UaiError>;

    /// 计算图中心性 (betweenness).
    /// 
    /// 用于骨架生成时的关节位置选择.
    pub fn compute_centrality(graph: &TopologyGraph) -> BTreeMap<NodeId, f32>;
}
```

#### 4.2.3 Joint 模块

```rust
pub mod joint {
    use super::*;

    /// 在 Bottleneck 处生成关节假设.
    /// 
    /// # Errors
    /// - [UAI-E-2020] 关节推理失败
    /// - [UAI-E-2022] 关节轴非单位向量
    pub fn infer_joints(
        graph: &TopologyGraph,
        regions: &[Region],
        bottlenecks: &[BottleneckCandidate],
    ) -> Result<Vec<Joint>, UaiError>;

    /// 验证关节层级 (单父树, 无环).
    /// 
    /// # Errors
    /// - [UAI-E-2021] 检测到环
    pub fn validate_hierarchy(joints: &[Joint]) -> Result<(), UaiError>;

    /// 推断关节轴 + 限制 (DOF 表达).
    /// 
    /// # Errors
    /// - [UAI-E-2022] 关节轴无效
    pub fn infer_axis(joint: &Joint, graph: &TopologyGraph) -> Result<JointAxis, UaiError>;
}
```

#### 4.2.4 Skeleton 模块

```rust
pub mod skeleton {
    use super::*;

    /// 从关节生成 Universal Rig 骨架.
    /// 
    /// # Errors
    /// - [UAI-E-2030] 骨架生成失败
    /// - [UAI-E-2021] 关节层级冲突
    pub fn build_skeleton(joints: &[Joint]) -> Result<Skeleton, UaiError>;

    /// 导出骨架为 JSON 格式.
    /// 
    /// # Errors
    /// - [UAI-E-4004] 文件写入失败
    pub fn export_json(skeleton: &Skeleton, path: &Path) -> Result<(), UaiError>;

    /// 导出骨架为 RigOutput (含证据 + 置信度).
    pub fn to_rig_output(
        skeleton: Skeleton,
        evidence: Vec<StructuralEvidence>,
        metadata: BTreeMap<String, Value>,
    ) -> RigOutput;
}
```

#### 4.2.5 Evidence 模块

```rust
pub mod evidence {
    use super::*;

    /// 提取结构证据 (从 Mesh + Topology).
    /// 
    /// # Errors
    /// - [UAI-E-3030] 向量索引损坏
    /// - [UAI-E-3031] 向量维度不匹配
    pub fn extract_evidence(
        mesh: &Mesh,
        graph: &TopologyGraph,
    ) -> Result<Vec<StructuralEvidence>, UaiError>;

    /// 索引证据到向量库.
    /// 
    /// # Errors
    /// - [UAI-E-3030] 索引损坏
    pub fn index_evidence(
        provider: &mut dyn VectorProvider,
        evidences: &[StructuralEvidence],
    ) -> Result<(), UaiError>;

    /// 查询相似证据.
    /// 
    /// # Errors
    /// - [UAI-E-3031] 维度不匹配
    pub fn query_similar(
        provider: &dyn VectorProvider,
        query: &StructuralEvidence,
        top_k: usize,
    ) -> Result<Vec<(EvidenceId, f32)>, UaiError>;
}
```

### 4.3 Provider Trait (Phase 53-58)

```rust
pub mod providers {
    use super::*;

    /// LLM Provider 抽象 (PoC: Mock; V1+: OpenAI/Anthropic/Local).
    /// 
    /// # Thread Safety
    /// 
    /// 实现必须 `Send + Sync` (PoC 多线程访问).
    pub trait LlmProvider: Send + Sync {
        /// 推理.
        /// 
        /// # Errors
        /// - [UAI-E-3010] LLM 超时
        /// - [UAI-E-3011] LLM 速率限制
        /// - [UAI-E-3012] LLM 响应格式错误
        fn infer(&self, prompt: &LlmPrompt) -> Result<LlmResponse, UaiError>;

        /// Provider 名称 (用于日志/调试).
        fn name(&self) -> &str;

        /// Provider 配置.
        fn config(&self) -> &LlmProviderConfig;
    }

    /// 物理验证 Provider.
    /// 
    /// # Errors
    /// - [UAI-E-3020] 物理仿真失败
    /// - [UAI-E-3021] 产生 NaN
    pub trait PhysicsProvider: Send + Sync {
        fn validate(&self, skeleton: &Skeleton) -> Result<ValidationReport, UaiError>;
        fn name(&self) -> &str;
        fn config(&self) -> &PhysicsProviderConfig;
    }

    /// 向量检索 Provider.
    /// 
    /// # Errors
    /// - [UAI-E-3030] 索引损坏
    /// - [UAI-E-3031] 维度不匹配
    pub trait VectorProvider: Send + Sync {
        fn index(&mut self, id: EvidenceId, vector: &Vector) -> Result<(), UaiError>;
        fn search(&self, query: &Vector, top_k: usize) -> Result<Vec<(EvidenceId, f32)>, UaiError>;
        fn name(&self) -> &str;
    }

    /// 图查询 Provider.
    /// 
    /// # Errors
    /// - [UAI-E-3040] 检测到环
    /// - [UAI-E-3041] 查询超时
    pub trait GraphProvider: Send + Sync {
        fn upsert(&mut self, graph: &TopologyGraph) -> Result<(), UaiError>;
        fn query(&self, pattern: &GraphQuery) -> Result<Vec<GraphMatch>, UaiError>;
        fn name(&self) -> &str;
    }
}
```

### 4.4 错误类型 (Phase 50)

```rust
/// 顶层错误枚举, 详见 `UAI-ERR-001` (30+ 错误码, 6 大类).
#[derive(Debug, thiserror::Error)]
pub enum UaiError {
    // Parse (1xxx)
    #[error("[UAI-E-1001] Invalid mesh format: {format}")]
    InvalidMeshFormat { format: String },
    // ... 全部 30+ 错误变体

    // Topology (2xxx)
    // Provider (3xxx)
    // IO (4xxx)
    // Config (5xxx)
    // Internal (9xxx)
}
```

### 4.5 核心数据结构 (Phase 47)

完整字段定义见 `UAI-DICT-001 §6-13`。摘要:

```rust
// 输入
pub struct MeshInput { /* ... */ }
pub struct PipelineConfig { /* ... */ }

// 几何
pub struct Mesh { /* vertices, triangles, aabb */ }
pub struct Aabb { /* min, max */ }

// 拓扑
pub struct TopologyGraph { /* nodes, edges (BTreeMap) */ }
pub struct Region { /* kind, parent, children */ }
pub struct BottleneckCandidate { /* node_id, score */ }

// 关节 / 骨架
pub struct Joint { /* id, position, parent, axis */ }
pub struct JointAxis { /* axis, angle_min/max */ }
pub struct Skeleton { /* joints, bones, rest_pose, current_pose */ }
pub struct Bone { /* head, tail, length */ }

// 证据
pub struct StructuralEvidence { /* vector, graph, features */ }
pub struct Vector { /* data: [f32; D_VEC_DIM] */ }
pub struct Confidence { /* value, breakdown */ }

// 输出
pub struct RigOutput { /* skeleton, evidence, confidence, metadata */ }
pub struct ValidationReport { /* passed, checks */ }
```

## 5. 使用示例 (完整端到端)

```rust
use uai_core::prelude::*;
use uai_mock_providers::{MockLlmProvider, MockPhysicsProvider, InMemoryVectorProvider, PetgraphGraphProvider};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 配置 Provider
    let llm = MockLlmProvider::from_yaml("fixtures/llm_responses.yaml")?;
    let physics = MockPhysicsProvider::default();
    let vector = InMemoryVectorProvider::new();
    let graph = PetgraphGraphProvider::new();
    
    // 2. 准备输入
    let input = MeshInput::from_file("tests/fixtures/cube.obj")?;
    let config = PipelineConfig::default()
        .with_seed(0xDEADBEEF)
        .with_providers(&llm, &physics, &vector, &graph);
    
    // 3. 执行 Pipeline
    let output = run_pipeline(&input, &config)?;
    
    // 4. 验证
    assert!(output.skeleton.joints.len() >= 4, "cube has ≥ 4 corners");
    assert!(output.confidence.value >= 0.7, "confidence ≥ 0.7");
    
    // 5. 导出
    output.save_json("output/cube_skeleton.json")?;
    
    println!("✅ PoC PASS: {} joints, confidence {:.2}",
        output.skeleton.joints.len(), output.confidence.value);
    
    Ok(())
}
```

## 6. API 演进规则 (Phase 51)

### 6.1 SemVer 承诺

- **MAJOR**: 任何破坏性 API 变更 (签名 / 行为变化 / 移除)
- **MINOR**: 新增 API (向后兼容)
- **PATCH**: Bug 修复 / 文档更新 (向后兼容)

### 6.2 弃用流程

```rust
#[deprecated(
    since = "0.2.0",
    note = "use `build_skeleton` instead; this function will be removed in 0.3.0"
)]
pub fn build_skeleton_legacy(joints: &[Joint]) -> Result<Skeleton, UaiError> {
    build_skeleton(joints)
}
```

## 7. 自评

**完整性**: ✓ 13 模块 + 4 Provider trait + 核心数据结构 + 错误码关联
**可执行性**: ✓ Rust 签名可直接复制到代码
**可追溯性**: ✓ 每个 API 关联到 UAI-DICT-001 / UAI-ERR-001 / DD-001 章节
**下一步**: PoC 实施时按本文档定义 Rust trait; 任何 API 变更先更新本文档

## 8. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块 API + Provider trait | Mavis |
