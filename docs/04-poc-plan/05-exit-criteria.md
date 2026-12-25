# §5. 退出准则（Exit Criteria，UAI-POC-EXIT-*）

> 📄 **来源**: `UAI-POC-001 §5` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [04-milestones](04-milestones.md) | ➡️ 下一节: [06-team-resources](06-team-resources.md)

---


最小闭环视为完成，须同时满足：

| 编号 | 准则 | 验证方式 |
|---|---|---|
| UAI-POC-EXIT-001 | 端到端链路可对全部内置测试资产（含未知类别）产出非空结果，不崩溃、不挂起 | 自动化集成测试 |
| UAI-POC-EXIT-002 | 至少 1 个"高 Bottleneck 但非关节"反例资产，其最终 Confidence 明显低于真实关节案例（UAI-BD-TEST-002） | 回归测试用例 + 人工复核 |
| UAI-POC-EXIT-003 | Mock LLM 返回失败/超时时，链路进入降级路径而非崩溃，`degraded_mode_flags` 正确记录 | 集成测试 |
| UAI-POC-EXIT-004 | Mock Physics 返回"验证失败"时，能观察到假设置信度相应降低（排序变化） | 集成测试 |
| UAI-POC-EXIT-005 | DSL 编译失败用例不产出部分 Rig，返回结构化 `CompileError` | 单元测试 |
| UAI-POC-EXIT-006 | `ProcessingRun.stage_timeline` 完整记录全部阶段（1-10 中实际参与的阶段），可用于事后追溯 | 人工检查一次真实运行输出 |
| UAI-POC-EXIT-007 | Geometry/Topology 模块可独立于 Decomposition 单独运行单元测试（对应 UAI-BD-TEST-001） | CI 测试报告 |
| UAI-POC-EXIT-008 | 全部 Mock Provider 严格实现 `UAI-MOCK-001` 定义的契约，替换为真实 Provider 时核心模块代码不需要修改（仅配置切换） | 架构评审 + 接口测试 |

不满足任一项，最小闭环不视为完成，不得进入 §7 下一阶段。

### 5.1 实现状态与门禁（HEAD 对照，2026-12-25 第 36 轮）

> 📌 本节记录 §5 表格 8 条准则在 **HEAD** 上的**可执行**状态。
> 逐条取证见 [审计 §7.37](../14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md)；
> 未决项见 [BACKLOG](../14-gemarc-5d-atlas-v10.0/BACKLOG.md)。
>
> ⚠️ **口径变更说明**：第 36 轮之前，8 条准则的实现状态只由审计 §7.25~§7.31 的**逐条取证**
> 给出（根 `README.md` 记为「8 / 8 闭合」）。第 36 轮把它们变成**可执行门禁**后，
> 「**机器可判定部分全部通过**」与「**全闭合（无人工/评审残留）**」**不再是同一件事**
> ⇒ 本节**分列两个口径**，既有判定（8/8 闭合）作为历史口径**保留、不删改**。

| 编号 | 本轮落地的可执行断言 | 判定 | 人工/评审残留（`manual_residue`） |
|---|---|---|---|
| UAI-POC-EXIT-001 | 全部 **19** 份内置 `.obj` 在**产品配置路径**下产出非空结果；**规则驱动路径**的结果**随资产几何而变**；**7** 份 `.dsl` 资产的编译结局确定（此前无 E2E 覆盖） | `partial` | ①「含未知类别」不可判定（代码无「资产类别」概念，`FIX-003` 不在仓内 ⇒ **B-53**）；②「不挂起」无看门狗可断言（Rust 无内建超时）⇒ **B-70** |
| UAI-POC-EXIT-002 | 反例**仍是高瓶颈资产**；关节级/假设级/管线级**三级置信度显著分离**；反例登记 `fixtures.toml` 与实物**一致**（该 manifest 此前无任何代码读取） | `partial` | 「人工复核」无留痕（无签字位/时间戳/结论；`reports/` 不入库） |
| UAI-POC-EXIT-003 | 超时（**产品 Mock，真阻塞**）与**非超时失败**（端口级替身）均走降级路径：不崩溃、规则兜底假设、`LlmDegraded` 标志在管线级与**两个 API 面**落库、阶段 7 标 `Degraded` | `pass` | —— |
| UAI-POC-EXIT-004 | 折扣与 `physics_score` **成比例**（部分折扣 ≠ 置零）；被否决候选的**数组顺序与 `rank` 同时**后移；产品 Mock 的物理预置为**场景级**（候选级区分不可表达 ⇒ **B-46**） | `pass` | —— |
| UAI-POC-EXIT-005 | 两条编译链均返回**结构化错误**（`DslError` 6001/6002 ＋ `rig_compiler::CompileError` 三字段 ＋ 统一码 6010）；失败路径**无部分产物**；正例对照组可编译 | `pass` | —— |
| UAI-POC-EXIT-006 | `stage_timeline` **精确覆盖 1..=10**、升序、每条 `end_at > start_at`；未参与的阶段标 `Skipped` 而非 `Success`；两次运行**逐字段相等**；落盘 → 重开 → 查询**不丢**轨迹 | `partial` | 「人工检查一次真实运行输出」无入库留痕；另：刻度非墙钟时间、失败 run 无轨迹 ⇒ **B-67** |
| UAI-POC-EXIT-007 | **源级**：Geometry/Topology 四个源文件零 `Decomposition` 符号引用（源文件**编译期内嵌** ⇒ 门禁不会失效）；**API 级**：几何特征/拓扑图/区域特征/证据聚合全部**不经** Decomposition 可独立运行 | `pass` | —— |
| UAI-POC-EXIT-008 | **源级**：域层零具体 Mock 类型引用、Mock 零占位实现；**装配级**：配置档是唯一切换面、4 端口 Mock 均可达、未注册标识**报错**不静默退化 | `partial` | 「架构评审」是人工章节（不可自动再生）；真实 Provider 侧（**B-44**）与 CLI 配置入口（**B-45**）待裁定 |

**执行器**：`uai-tests/tests/exit_criteria.rs`（**8** 条用例 ＋ `reports/exit/EXIT-0NN.json` 分片）
＋ `scripts/run_exit_criteria.ps1`（**零依赖** PowerShell ＋ 报告聚合；缺失分片补 `fail`）。
**KPI**：`exit_criteria_pass_rate`（机器可判定通过率，**partial 不计入**）＋
`exit_criteria_closure_rate`（`pass` **且** 无人工残留 ⇒ 全闭合率）。
**CI**：`system-test` job 的**第三步** ＋ `exit-report` artifact；`test` job 增
**EXIT-007 模块隔离**步骤（`cargo test -p uai-core --lib topology` ＋ `--lib evidence::`），
本地门禁脚本 `scripts/run_ci_gates.ps1` 同步由 **6** 道增至 **8** 道。

---
