# §5. 术语定义

> 📄 **来源**: `UAI-REQ-001 §5` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [04-vision](04-vision.md) | ➡️ 下一节: [06-goals](06-goals.md)

---


| 术语 | 定义 |
|---|---|
| Structural Evidence | 由 Geometry / Topology / Motion / Physics / 历史模式抽取出的、可供推理使用的量化或符号化特征集合 |
| Structural Decomposition | 将三维对象递归拆分为 Region / Part / Sub-part / Segment 的层级化过程 |
| Articulation Hypothesis | AI 对某个结构区域是否存在关节、关节类型及运动方式提出的候选判断，附带置信度 |
| Topological Bottleneck | 网格连通结构中出现的局部收缩/狭窄区域，是判断关节位置的证据之一，**不等价于关节** |
| Structural Grammar / Articulation Grammar | 描述"结构为何应当如此拆分/连接"的规则集合（如 Bottleneck Rule、Chain Rule 等） |
| Structural DSL | 一种领域特定语言，用于表达高层结构描述，而非直接的骨骼坐标 |
| Instance Graph | 存储单个资产实际结构关系的图 |
| Experience Graph | 存储 AI 判断、验证结果、人工修正等历史处理记录的图 |
| Pattern / Rule Graph | 从大量实例中抽象出的、可复用结构规律的图，附带 Confidence/Support/Evidence |
| Universal Rig Graph | 能够表达 Bone、Hinge、Ball Joint、Slider、Spring、Muscle、Tendon、Cable、Soft Structure 等多种运动/连接原语的统一 Rig 表示 |
| Physics-in-the-loop | 结构假设生成后经物理仿真验证并反馈修正的闭环机制 |
| Confidence Calibration | AI 输出的置信度与实际正确率之间的一致程度 |
| Human Correction Time | 专业 Rig Artist 将 AI 输出修正至生产可用状态所需的时间，核心商业指标 |

---
