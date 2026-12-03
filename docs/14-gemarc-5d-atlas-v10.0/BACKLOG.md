# 未决项台账 (Backlog)

> 📄 **文档 ID**: `G5D10-BKL-000` ｜ **版本**：v10.0 ｜ **作成日**：2026-10-22 ｜ **作者**：Mavis
> 📑 **依据**：v10 `gap_handling` / `failure_policy`（未决与缺口不得写入正式设计书冒充结论）

**规则**：每条必须有**阻塞对象**与**关闭条件**。关闭时**追加关闭记录**，不删除原条目。

| ID | 未决事项 | 类别 | 阻塞对象 | 优先级 | 关闭条件 | 状态 |
|---|---|---|---|---|---|---|
| **B-01** | **图集本体未构建**：`mandatory_artifacts` **24 項中 21 項が未生成**（`index.html` / `dist/` / `src/` / `models/` 12 份 / `design-system/` / `tests/` / 正式書 ほか） | `ATLAS_FAIL`（実为未构建） | 全部验收旅程 J01–J12 | **高** | 走完 P2 → P6 并产出 24 项必需产物 | 待构建 |
| **B-02** | ~~Rust 工具链未安装~~ → **已关闭 (2026-10-24)**：工具链在 PATH 外固定路径**存在**（cargo/rustc 1.98.0），此前「未安装」的判断**错误**。已取得 TestTrace：51 passed / 0 failed / 9 ignored | — | — | — | **已关闭** |
| **B-03** | **空断言测试虚增覆盖率** → **部分关闭 (2026-10-24)**：9 个占位用例已加 `#[ignore]`，**计入 ignored 而非 passed**（`cargo test` 输出 9 ignored）。**业务断言仍未实现**，待 V1+ | `GAP_SOURCE_DOCUMENT` | 覆盖率口径 | 中 | 业务实现落地后补断言并去掉 `#[ignore]` | **部分关闭** |
| **B-04** | **`run_pipeline` 恒返回 stub 错误**，CASE-018 断言的是"未实现"（[A-02](ADVERSARIAL_AUDIT.md)） | `ATLAS_FAIL` | 流水线实现度判断 | **高** | 实现编排逻辑并补成功路径断言 | 待修正 |
| **B-05** | **`product_to_design` 十一项全空** | `GAP_BUSINESS_DECISION` | 需求契约、设计契约、AI 交接 | **高** | 填入目标技术栈（Rust workspace 已确认，其余待定） | 待投入 |
| **B-06** | **目标模型为空**：`Node`/`Edge` 实例 0 个，1D 的 `nodeEdgeIds` 校验必然 FAIL | `GAP_SOURCE_DOCUMENT` | 1D/3D/4D/5D 全部 | **高** | 由 `architecture.json` 产出可校验的 Node/Edge 集合 | 待构建 |
| **B-07** | **追踪矩阵无实现状态列**（[A-05](ADVERSARIAL_AUDIT.md)） | `GAP_SOURCE_DOCUMENT` | 需求→代码追踪链 | 中 | 在 `17-traceability-matrix.md` 增列并回填 | 待修正 |
| **B-08** | **全仓无实现状态标注**（[A-08](ADVERSARIAL_AUDIT.md)） | `GAP_SOURCE_DOCUMENT` | 文档可信度 | 中 | 引入状态列或附属判定表 | 待修正 |
| **B-09** | **注释与代码漂移** → **已关闭 (2026-10-24)**：4 个 Provider 的 trait 定义与 mock 实现已落地，注释与代码一致（`uai-core/src/providers.rs`、`uai-mock-providers/src/lib.rs`） | — | — | — | **已关闭** |
| **B-10** | **DB Schema 既无实现也无源码** | `GAP_SOURCE_DOCUMENT` | ER 图、数据契约 | 中 | 提供 schema 或确认不需要 | 待决策 |
| **B-11** | **`.github/` CI 配置本轮未读取** | `GAP_SOURCE_DOCUMENT` | 部署与 CI 事实 | 中 | 读取并登记到来源台账 | 待取证 |
| **B-12** | **NFR 目标值未定** | `GAP_BUSINESS_DECISION` | 性能/可用性/安全验收 | 中 | 由 Ulysses 给出目标或指定 TBD 负责人 | 待决策 |
| **B-13** | **运行拓扑未定**（3D 楼宇/楼层投影依据） | `GAP_BUSINESS_DECISION` | 3D 语义层级 | 中 | 确定部署拓扑或允许 `Unknown` 表达 | 待决策 |
| **B-14** | **`docs/` 247 份的逐份版本未核**（现仅抽样 `UAI-BD-001 v0.3`） | `GAP_SOURCE_DOCUMENT` | 文档 ID 与版本的权威表 | 低 | 批量提取版本并登记 | 待取证 |
| **B-15** | **认知受容实验未做**（v10 要求至少 3 个任务型实验） | `GAP_SOURCE_DOCUMENT` | P6 验收 | 低 | 图集可用后组织人手实验 | 待实施 |
| **B-16** | **Mock Provider 未实现** → **已关闭 (2026-10-24)**：6 个实现（4 mock + 2 参考实现）落地并附 19 个测试；L9 两个文档链接已修正 | — | — | — | **已关闭** |
| **B-17** | **远程真实状态不可知**：本轮无网络权限未 `fetch`；本地 `main` 已知领先 `origin/main` 2 个提交（均为本会话之前） | `GAP_SOURCE_DOCUMENT` | 「未 push」的论证 | 中 | 获得网络权限后 `git fetch --dry-run` 或 `git ls-remote` 核实 | 待取证 |
| **B-18** | **2D 流程动画属规格扩展**：v10 原文未要求，实现须服从 `not_deliverable`（预制动画故事板不可交付）| 规格治理 | P2 实现时的验收判据 | 中 | 扩展提案经评审确认，或明确撤回该需求 | 待确认 |
| **B-19** | **Provider 端口的可写方法未实现**：`UAI-Class-Hierarchy-Design` §5.1 的 `VectorProvider::index` / `GraphProvider::upsert` 依赖 V1+ 的 `EvidenceId` / `Vector` / `TopologyGraph` 域类型 | `GAP_BUSINESS_DECISION` | Provider 写侧能力 | 中 | 域类型落地后随端口一并补齐；当前端口**只读**（偏离已登记于 `uai-core/src/providers/mod.rs`） | 待决策 |
| **B-20** | **两份设计文档的抽象层次差异**：`UAI-Class-Hierarchy-Design` §5（trait 层）与 `UAI-MOCK-001` §C.1-§C.3（mock 层）对同一能力给出不同签名 | `GAP_SOURCE_DOCUMENT` | 端口签名的权威性 | 中 | 确认以哪份为准，或发布统一后的合并版；当前实现**分层取用**（trait 名/线程安全/name() 取 §5，签名取 §C）并已在代码与追踪矩阵中登记 | 待确认 |
| **B-21** | **CI 的 lint 门禁在 `main` 上曾为红**：`RUSTFLAGS: -D warnings` + 122 条 `doc_markdown` 警告（未改动文件亦有，证明是既有问题） | 既存缺陷 | 仓库 CI 绿灯 | — | 2026-10-24 已修绿（clippy 警告 0，`cargo fmt --check` 通过）；保留此条以便回溯 | **已关闭** |

---

## 状态汇总

| 状态 | 件数 | ID |
|---|---|---|
| 待构建 | 2 | B-01、B-06 |
| 待授権 | 1 | B-02 |
| 待修正 | 4 | B-03、B-04、B-07、B-09 |
| 待投入 / 待决策 | 4 | B-05、B-10、B-12、B-13 |
| 待取证 | 2 | B-11、B-14 |
| 待实施 | 1 | B-15 |
| 待修正 / 待确认 | 2 | B-16、B-18 |
| 待取证（远程） | 1 | B-17 |
| 待决策 / 待确认 | 2 | B-19、B-20 |
| **已关闭** | **3** | B-02（部分）、B-09、B-16、B-21 |

**已关闭 0 件**：本轮未解决任何既有未决项，也未擅自关闭任何条目。

## 关闭记录（逐条追加）

| 关闭日 | ID | 关闭依据 |
|---|---|---|
| — | — | — |

## 关联文档

- [QA_FINAL.md](QA_FINAL.md)
- [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md)