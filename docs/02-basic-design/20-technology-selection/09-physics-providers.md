# §9. 物理仿真 Provider 选型

> 📄 **来源**: `UAI-TECH-001 §9` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [08-geometry-topology-math](08-geometry-topology-math.md) | ➡️ 下一节: [10-knowledge-providers](10-knowledge-providers.md)

---


> **本节摘要**: PoC 阶段全 Mock (UAI-MOCK-001); V1+ 优先 Rapier (Rust 原生, 与 parry3d 同生态)。

### Rapier3D

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.13.x (V1+ 候选)`

**选型理由**:

1) 纯 Rust 物理引擎, 与 parry3d 同生态, 性能/精度/稳定性较好; 2) 支持刚体/关节/软体约束, 满足 UAI-FR-PHY-001~009; 3) V1+ 替代 Mock Physics。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| PhysX (nphysics) | PhysX 绑定, 但许可证问题 (BSD 3-Clause but NVIDIA 控制) + 维护频率不如 Rapier; 评估。 |
| Bullet (rbullet) | C++ 引擎绑定, 与 Rust 互操作性能损耗; 不选。 |

**使用制约**: V1+ 评估; PoC 阶段使用 UAI-MOCK-001 Mock Physics (UAI-POC-EXIT-008 架构验证); 物理引擎不可用降级路径由 ValidationReport.validation_skipped=true 标记。

---

### Mock Physics (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `UAI-MOCK-001 Part C.2`

**选型理由**:

PoC 阶段全 Mock (UAI-POC-001 §2.2 明确排除), 验证 Provider 抽象契约 (§8.5) 而非物理仿真准确性; V1+ 替换为 Rapier 真实实现。

**使用制约**: 三模式: pass / fail / unavailable; 支持 Penetration/Stretching/Joint Instability 三项预置; 行为契约见 UAI-DD-001 §8.5。

---
