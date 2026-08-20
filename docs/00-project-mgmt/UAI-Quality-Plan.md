# Universal Articulation Intelligence — 品质管理计划 (Quality Plan)

> **文档 ID**: `UAI-QA-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: 品質管理プロセス (Phase 127-130, 横切)
**IPA 章节范围**: 4.12 品質管理

**本文档目的**: 定义 UAI 项目的品质管理计划，覆盖角色 / 责任 / 质量门禁 / 测试策略 / 缺陷管理 / QA 评审流程。是 150 阶段中 Phase 127 (品質計画) 的产出物。

**适用读者**: QA 负责人、技术负责人、PoC 实施方、客户方 QA

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版发布 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| QA 负责人 | 草案 | — |
| 技术负责人 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-PREIMPL-QA-001` 实施前 QA, `UAI-UT-001` / `UAI-IT-001` / `UAI-ST-001` 测试设计
- **同阶**: `UAI-CICD-001` (CI 门禁), `UAI-CODE-001` (编码规范), `UAI-RISK-001` (风险)
- **下游**: (PoC 代码仓库)

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI PoC + V1+ 全程 (横切)
**不适用**: 第三方组件 (各自的 QA 流程)

---

## 1. 目的

为 UAI 项目提供:

1. **QA 角色与责任**: 明确谁负责什么
2. **质量门禁**: 每个阶段的可量化质量目标
3. **测试策略**: UT / IT / ST 三层测试组织
4. **缺陷管理**: 缺陷生命周期 + 严重度
5. **QA 评审流程**: 设计 / 代码 / 测试评审

## 2. 对象范围

- 5 大类 QA 活动
- 阶段-门禁矩阵
- 缺陷管理流程

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **QA** | Quality Assurance; 品质保证 |
| **QC** | Quality Control; 品质控制 |
| **DPMO** | Defects Per Million Opportunities |
| **Coverage** | 测试覆盖率 |
| **Mutation Score** | 变异测试 killed 比率 |
| **Severity** | 缺陷严重度: Blocker / Critical / Major / Minor / Trivial |
| **Priority** | 修复优先级: P0 (立即) / P1 (本迭代) / P2 (下迭代) / P3 (backlog) |

## 4. 前提条件·制約条件

- **A-QA-01**: 品质管理横切全部 15 大阶段。
- **A-QA-02**: PoC 阶段 QA 角色由技术负责人兼任；V1+ 引入专职 QA。
- **C-QA-01**: 任何 P0 / P1 缺陷必须修复后才能发布。
- **C-QA-02**: QA 门禁未通过禁止进入下一阶段。

---

## 5. QA 角色与责任 (RACI)

| 活动 | 项目负责人 | 技术负责人 | QA 负责人 | 架构师 | 实施工程师 |
|---|---|---|---|---|---|
| QA 计划制定 | A | C | R | C | I |
| 设计评审 | I | A | C | R | I |
| 代码评审 | I | A | C | C | R |
| 测试设计评审 | I | C | A/R | C | C |
| 测试执行 | I | C | A | — | R |
| 缺陷管理 | I | A | R | C | R (修复) |
| 发布门禁 | A | C | R | I | I |
| 客户方 QA | A | C | R | I | I |

R=Responsible, A=Accountable, C=Consulted, I=Informed

---

## 6. 阶段-门禁矩阵 (Phase-Gate Matrix)

| 阶段 | 入口门禁 | 出口门禁 | QA 评审 |
|---|---|---|---|
| **要件定义** | 项目章程批准 | 8 个 AC + 13 模块功能要件 + 风险登记 | 设计评审 (RD Review) |
| **基本设计** | 需求 baseline | 13 模块职责划分 + 6 ADR + 风险响应 | 设计评审 (BD Review) |
| **详细设计** | BD baseline | 字段级数据结构 + 错误码 + 处理时序 | 设计评审 (DD Review) |
| **实施** | DD baseline + QA 表 16P 归零 | 编译通过 + clippy 0 warning | 代码评审 (PR) |
| **单元测试** | 实施完成 | 170 用例通过 + 覆盖率 ≥ 80% | 测试评审 + UT Review |
| **集成测试** | UT 完了 | 92 用例通过 + Provider 切换回归 | 测试评审 + IT Review |
| **系统测试** | IT 完了 | 38 场景通过 + AC-01 通过 | 测试评审 + ST Review |
| **发布** | ST 完了 + 客户方验收 | Smoke test 通过 | 部署评审 |

---

## 7. 测试策略

### 7.1 测试金字塔

| 层级 | 数量 | 覆盖率 | 工具 | 执行时机 |
|---|---|---|---|---|
| **单元测试 (UT)** | 170 | ≥ 80% line, ≥ 65% branch | cargo test + rstest | 每次 commit |
| **集成测试 (IT)** | 92 | ≥ 70% 集成点 | cargo test --test '*' | PR / main |
| **系统测试 (ST)** | 38 | 100% 业务场景 | cargo test --features mock | 每次 release |
| **变异测试** | 全部 lib | ≥ 60% killed | cargo mutants | nightly |
| **覆盖率测试** | 全部 lib | ≥ 80% line | cargo tarpaulin | PR / main |
| **基准测试** | 关键算法 | — | cargo criterion | nightly |

### 7.2 测试规范

- **测试命名**: `test_<func>_<scenario>` 或 `test_<scenario>`
- **测试组织**: 单元测试 `#[cfg(test)] mod tests`; 集成测试 `tests/*.rs`
- **覆盖率工具**: cargo-tarpaulin (line + branch)
- **变异测试工具**: cargo-mutants
- **Mock 工具**: mockall
- **属性测试工具**: proptest
- **Snapshot 测试**: insta

### 7.3 测试数据

- **静态 fixture**: `uai-mock-providers/src/fixtures/*.yaml`
- **测试 mesh**: `tests/fixtures/{cube, bunny, humanoid}.obj`
- **动态生成**: proptest 自动生成 (如三角形顶点)

---

## 8. 缺陷管理

### 8.1 严重度分级

| 级别 | 定义 | 示例 | 修复时限 |
|---|---|---|---|
| **Blocker** | 阻塞测试 / 部署 | CI 红, 主流程不可用 | 立即 |
| **Critical** | 核心功能失效 | UT/IT 用例失败, 性能不达标 | 本迭代 |
| **Major** | 非核心功能失效 | 次要路径 bug | 本迭代或下迭代 |
| **Minor** | 体验问题 | 日志信息不清晰 | 下迭代 |
| **Trivial** | 排版 / 拼写 | 文档错别字 | Backlog |

### 8.2 缺陷生命周期

```
New → Triaged → InProgress → Fixed → Verified → Closed
                                          ↓
                                      Reopened (回归)
```

| 状态 | 含义 | 责任人 |
|---|---|---|
| New | 缺陷新建, 未分诊 | Reporter |
| Triaged | 已分诊, 严重度 / 优先级确定 | QA |
| InProgress | 修复中 | 实施工程师 |
| Fixed | 已修复, 等待验证 | 实施工程师 |
| Verified | 已验证, 等待关闭 | QA |
| Closed | 关闭 | QA |
| Reopened | 回归, 重新修复 | QA |

### 8.3 缺陷追踪

- **工具**: GitHub Issues (PoC); 客户方可能用 Jira (V1+)
- **标签**: `bug`, `severity:blocker`, `module:topology` 等
- **关联**: 关联 commit / PR / 文档章节

---

## 9. QA 评审流程

### 9.1 设计评审

- **触发**: 每个设计文档完稿时
- **参与者**: 架构师 + QA + 至少 1 名实施工程师
- **检查表**:
  - [ ] 符合 IPA 共通フレーム2013 章节顺序
  - [ ] 跨文档引用 (§N) 准确
  - [ ] 数据结构字段完整 (参见 UAI-DICT-001)
  - [ ] 错误码覆盖 (参见 UAI-ERR-001)
  - [ ] 风险已识别 (参见 UAI-RISK-001)
  - [ ] ADR 一致 (参见 UAI-ADR-001)
  - [ ] 测试覆盖思路明确
- **输出**: 评审意见 (in 文档 §自评), 修订任务

### 9.2 代码评审

- **触发**: 每个 PR
- **参与者**: 至少 1 名 reviewer (PoC 阶段可用 AI Agent; V1+ 强制 2 名人类)
- **检查表**:
  - [ ] 符合 UAI-CODE-001 编码规范
  - [ ] 单元测试覆盖 (≥ 80%)
  - [ ] 公共 API 有 rustdoc
  - [ ] 错误处理符合 ADR-005
  - [ ] 无 unsafe / 无 panic
  - [ ] CI 全部通过 (lint + test)
- **输出**: PR 批准 / 修改请求

### 9.3 测试评审

- **触发**: 测试设计完稿时
- **参与者**: QA + 实施工程师
- **检查表**:
  - [ ] 用例覆盖需求追踪矩阵
  - [ ] 边界 / 异常用例完整
  - [ ] Mock 行为可重现
  - [ ] 覆盖率 / 变异测试目标明确
- **输出**: 测试评审意见, 修订任务

---

## 10. 质量指标 (Quality Metrics)

| 指标 | 目标 | 测量频率 | 数据源 |
|---|---|---|---|
| **代码覆盖率 (line)** | ≥ 80% | PR + main | tarpaulin |
| **代码覆盖率 (branch)** | ≥ 65% | PR + main | tarpaulin |
| **变异测试 killed** | ≥ 60% | nightly | mutants |
| **缺陷密度** | < 0.5 per KLOC | 每月 | GitHub Issues |
| **P0/P1 缺陷** | 0 (发布前) | release | GitHub Issues |
| **PR 平均 review 时间** | < 1 工作日 | 每周 | GitHub |
| **CI 失败率** | < 5% | 每周 | GitHub Actions |
| **MTBF (Mean Time Between Failures)** | 趋势监控 (V1+) | 每月 | monitoring |

---

## 11. 持续改进 (Continuous Improvement)

- 每次 Retrospective 收集 QA 改进项
- 每月 review 一次 QA 指标
- 每季度评估 QA 工具升级 (e.g. tarpaulin → llvm-cov)

## 12. 自评

**完整性**: ✓ 5 大类 QA 活动 + 阶段门禁 + 缺陷管理 + 评审流程
**可执行性**: ✓ 表格化的 RACI + 门禁矩阵
**可追溯性**: ✓ 与 ADR / RISK / DICT / ERR / CODE / CICD 关联
**下一步**: PoC 启动后, 按本计划执行; 每周 review 一次指标

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版发布 | Mavis |
