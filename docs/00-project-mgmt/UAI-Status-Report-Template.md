# Universal Articulation Intelligence — 状态报告模板 (Status Report Template)

> **文档 ID**: `UAI-STATUS-001` &nbsp;|&nbsp; **版本**: v0.1 (Template)
> **作成日**: 2026-08-20
> **状态**: ✅ 模板 (PoC 阶段使用)

**适用 IPA 过程**: プロジェクト管理プロセス (Phase 133 進捗管理)
**IPA 章节范围**: 4.13 プロジェクト管理 §3.3 進捗管理

**本文档目的**: 提供 UAI 项目 **周报 / 月报 / 阶段性报告**的统一模板，确保状态信息的完整性和可对比性。

**适用读者**: 项目负责人、技术负责人、QA、客户方对接人

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版（周报/月报模板） | Mavis |

## 1. 报告使用说明

### 1.1 报告类型

| 类型 | 频率 | 受众 | 主要内容 |
|---|---|---|---|
| **周报 (Weekly)** | 每周五 | 项目组 + 客户方对接人 | 本周完成 / 下周计划 / 风险 / 决策点 |
| **月报 (Monthly)** | 每月最后一个工作日 | 项目负责人 + 客户方管理层 | 月度总结 / 进度 vs 计划 / KPI / 风险趋势 |
| **阶段报告 (Milestone)** | 阶段门禁关闭时 | 项目负责人 + 客户方 | 阶段交付物 / 门禁检查 / 经验教训 |
| **紧急报告 (Incident)** | 事件发生时 | 全员 | 事件描述 / 影响 / 应对 / 时间线 |

### 1.2 文件命名

- 周报: `status-weekly-YYYYMMDD.md` (e.g. `status-weekly-20260820.md`)
- 月报: `status-monthly-YYYYMM.md` (e.g. `status-monthly-202608.md`)
- 阶段报告: `status-milestone-{name}.md` (e.g. `status-milestone-poc-completion.md`)
- 紧急报告: `status-incident-YYYYMMDD-{short-name}.md`

存放位置: `docs/00-project-mgmt/status-reports/`

---

## 2. 周报模板 (Weekly Status Report)

```markdown
# UAI 项目周报 — YYYY 年第 NN 周 (YYYY-MM-DD ~ YYYY-MM-DD)

> **报告期**: YYYY-MM-DD ~ YYYY-MM-DD
> **报告人**: (姓名)
> **阶段**: (当前 IPA 阶段)
> **总体健康度**: 🟢 绿 / 🟡 黄 / 🔴 红

## 1. 进度摘要 (Progress Summary)

| 指标 | 本周 | 累计 | 计划 (vs 计划差异) |
|---|---|---|---|
| 已完成需求 | N | N | N |
| 已完成设计 | N | N | N |
| 已完成 UT 用例 | N | N | N |
| 已完成 IT 用例 | N | N | N |
| 已完成 ST 场景 | N | N | N |
| 代码行数 (LOC) | N | N | — |
| 测试覆盖率 | N% | N% | 目标 ≥ 80% |

## 2. 本周完成 (This Week's Accomplishments)

- ✅ [Phase 53] 完成 `uai-core` workspace 骨架
- ✅ [Phase 60] 完成 UT 用例设计 170 条
- ✅ [QA-01] Rust MSRV 锁定 1.98.0(per Ulysses 2026-08-26 17:03 JST 指令,两仓库统一升 1.98)
- ⏸ [Phase 59] UT 实施 (60%) — 等待 Mock 资产

## 3. 下周计划 (Next Week's Plan)

- [ ] [Phase 62] 实施 UT 用例 60~80 (目标: 累计 80/170)
- [ ] [QA-09] workspace 结构确定
- [ ] [Phase 57] CI 流水线搭建
- [ ] [Risk R-POC-01] 与架构师评审范围蔓延风险

## 4. 风险与问题 (Risks & Issues)

| ID | 描述 | 严重度 | 状态 | 责任人 |
|---|---|---|---|---|
| R-POC-01 | 范围蔓延风险 | 严重 | 🟡 Open | PM |
| QA-09 | workspace 结构未确定 | 高 | 🟡 Open | 架构师 |
| I-2026-001 | Mock LLM 行为脚本不全 | 中 | 🟢 InProgress | QA |

## 5. 决策点 (Decisions Needed)

- [ ] QA-14 骨骼字段定稿 (待架构师评审)
- [ ] QA-16 Bottleneck 检测算法选型 (待架构师决策)

## 6. 会议与里程碑 (Meetings & Milestones)

- 下次会议: YYYY-MM-DD 14:00 (评审会)
- 下一里程碑: YYYY-MM-DD (M3: UT 完了)
```

---

## 3. 月报模板 (Monthly Status Report)

```markdown
# UAI 项目月报 — YYYY 年 MM 月

> **报告期**: YYYY-MM-01 ~ YYYY-MM-DD
> **报告人**: (姓名)
> **阶段**: (当前 IPA 阶段 + 月度累计)
> **总体健康度**: 🟢 / 🟡 / 🔴

## 1. 月度总结 (Executive Summary)

(3-5 句话总结本月关键成果、问题、趋势)

## 2. 进度 vs 计划 (Schedule Performance)

| 阶段 | 计划完成 | 实际完成 | 偏差 | 趋势 |
|---|---|---|---|---|
| 要件定义 | 2026-07-15 | 2026-07-10 | -5d | ✅ |
| 基本设计 | 2026-08-01 | 2026-07-28 | -4d | ✅ |
| 详细设计 | 2026-08-15 | (进行中) | (待定) | 🟡 |
| 实施 | 2026-09-15 | — | — | ⏳ |

## 3. KPI 完成度 (KPI Achievement)

| KPI | 目标 | 实际 | 趋势 |
|---|---|---|---|
| 需求 baseline 化 | 100% | 100% | ✅ |
| 设计 review 通过 | 100% | 90% | 🟡 |
| 测试用例设计 | 300 条 | 300 条 | ✅ |
| 缺陷密度 | < 0.5/KLOC | — | — |

## 4. 风险趋势 (Risk Trends)

| 风险 | 上月 | 本月 | 趋势 |
|---|---|---|---|
| R-REQ-01 Bottleneck 模糊性 | 高 | 中 | 🟢 改善 |
| R-POC-01 范围蔓延 | 严重 | 严重 | 🔴 不变 |
| R-TECH-05 浮点确定性 | 高 | 高 | 🟡 待验证 |

## 5. 资源与工时 (Resources & Effort)

| 资源 | 计划人月 | 实际人月 | 偏差 |
|---|---|---|---|
| 架构师 | 0.5 | 0.6 | +0.1 |
| Rust 工程师 | 2.0 | 1.8 | -0.2 |
| QA | 0.5 | 0.4 | -0.1 |
| **合计** | 3.0 | 2.8 | -0.2 |

## 6. 客户方沟通 (Stakeholder Communication)

- 月度 review 会议: YYYY-MM-DD
- 客户方反馈: ...

## 7. 下月计划 (Next Month's Plan)

- 完成详细设计 review (DD Review)
- 启动 PoC 实施
- 完成 80% UT 用例实施

## 8. 需要支持 (Support Needed)

- 客户方: 提供 3 个测试 mesh (cube / bunny / humanoid)
- 架构师: 决策 Bottleneck 算法选型
```

---

## 4. 阶段报告模板 (Milestone Report)

```markdown
# UAI 项目阶段报告 — (阶段名称)

> **阶段**: (e.g. M3: UT 完了)
> **报告期**: YYYY-MM-DD ~ YYYY-MM-DD
> **状态**: ✅ 达成 / 🟡 部分达成 / 🔴 未达成
> **报告人**: (姓名)

## 1. 阶段目标 (Stage Goal)

(从 UAI-POC-001 §4 引用)

## 2. 交付物清单 (Deliverables)

| 交付物 | 计划 | 实际 | 状态 |
|---|---|---|---|
| 170 UT 用例实施 | YYYY-MM-DD | YYYY-MM-DD | ✅ |
| 覆盖率 ≥ 80% line | ≥ 80% | 82% | ✅ |
| 变异测试 ≥ 60% killed | ≥ 60% | 65% | ✅ |
| UT Review | 通过 | 通过 | ✅ |

## 3. 门禁检查 (Phase Gate)

(从 UAI-WORKFLOW-001 §5.2 引用)

- [x] 全部 170 用例通过
- [x] 覆盖率 ≥ 80%
- [x] UT Review 通过
- [x] 缺陷清零或挂账

## 4. 经验教训 (Lessons Learned)

### 做得好的

- 提前 mockall / rstest 学习, UT 编写效率高
- 实施前 QA 清单避免返工

### 需要改进的

- Mock 资产初始化过晚, 导致部分 UT 阻塞
- 覆盖率报告工具 (tarpaulin) 集成到 CI 较晚

### 改进措施

- 后续测试阶段: 第 1 周就初始化 mock 资产
- 后续测试阶段: 覆盖率工具 CI 集成作为 PoC 第 1 步

## 5. 风险状态 (Risk Status)

(从 UAI-RISK-001 引用 + 更新)

## 6. 下一阶段 (Next Stage)

(指向下一阶段 + 关键任务)
```

---

## 5. 紧急事件报告模板 (Incident Report)

```markdown
# UAI 紧急事件报告 — (事件简述)

> **事件 ID**: INC-YYYYMMDD-NN
> **发生时间**: YYYY-MM-DD HH:MM
> **报告人**: (姓名)
> **严重度**: P0 / P1 / P2 / P3
> **状态**: 🟡 处理中 / ✅ 已解决 / 🔴 升级

## 1. 事件描述 (Description)

(简明描述发生了什么)

## 2. 影响范围 (Impact)

- 受影响功能:
- 受影响用户:
- 受影响数据:
- 业务影响:

## 3. 时间线 (Timeline)

| 时间 | 事件 |
|---|---|
| 14:00 | 监控告警触发 |
| 14:05 | 值班 SRE 介入 |
| 14:30 | 根因定位 |
| 15:00 | 临时修复 |
| 15:30 | 验证完成 |

## 4. 根因分析 (Root Cause)

(5-Why 分析)

## 5. 应对措施 (Response)

- 立即: ...
- 中期: ...
- 长期: ...

## 6. 后续行动 (Follow-up)

- [ ] 添加监控告警
- [ ] 补充测试用例
- [ ] 文档更新
- [ ] RCA 报告 (24h 内)
```

---

## 6. 自评

**完整性**: ✓ 4 类报告 (周/月/阶段/事件) 全部提供模板
**实用性**: ✓ 直接复制填写, 无需额外加工
**可追溯性**: ✓ 与 IPA 阶段 + UAI 文档 (POC/RISK/CHANGELOG) 关联
**下一步**: PoC 启动后, 每周五生成周报; 月末生成月报; 阶段门禁关闭时生成阶段报告

## 7. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：4 类报告模板 | Mavis |
