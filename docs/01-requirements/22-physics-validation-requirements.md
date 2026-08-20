# §22. Physics Validation Requirements

> 📄 **来源**: `UAI-REQ-001 §22` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [21-llm-reasoning-requirements](21-llm-reasoning-requirements.md) | ➡️ 下一节: [23-rig-generation-requirements](23-rig-generation-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-PHY-001 | Physics-in-the-loop 流程 | 系统须实现 Rig Hypothesis → Motion Probe → Physics Simulation → Deformation → Validation → Correction 闭环 | MUST |
| UAI-FR-PHY-002 | 穿透检测 | 验证须覆盖 Penetration 检测 | MUST |
| UAI-FR-PHY-003 | 拉伸/体积检测 | 验证须覆盖 Stretching、Volume Loss 检测 | MUST |
| UAI-FR-PHY-004 | 关节稳定性检测 | 验证须覆盖 Joint Instability、Constraint Violation | MUST |
| UAI-FR-PHY-005 | 不可能运动检测 | 验证须覆盖 Impossible Motion 检测 | SHOULD |
| UAI-FR-PHY-006 | 权重不连续检测 | 验证须覆盖 Weight Discontinuity 检测 | COULD（V1） |
| UAI-FR-PHY-007 | 结构性坍塌检测 | 验证须覆盖 Structural Collapse 检测 | COULD（V1） |
| UAI-FR-PHY-008 | 验证驱动修正 | 验证失败须能反馈触发假设重排序或修正，而非仅报告失败 | MUST |
| UAI-FR-PHY-009 | 物理引擎可替换 | 物理仿真通过抽象接口调用，核心领域逻辑不得与具体物理引擎强绑定 | MUST |

---
