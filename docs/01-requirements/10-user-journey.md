# §10. User Journey（示例）

> 📄 **来源**: `UAI-REQ-001 §10` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [09-core-users](09-core-users.md) | ➡️ 下一节: [11-use-cases](11-use-cases.md)

---


### Journey A：未知类别静态网格的初次装配

1. Artist 导入一个从未见过类别的静态网格（如虚构怪物）。
2. 系统抽取 Geometry / Topology 特征，构建 Region Graph。
3. 系统执行层级化结构拆分，产出 Structural Part Graph。
4. 系统检索历史相似结构（Vector + Graph Retrieval）。
5. LLM 基于 Structural Evidence 生成多个 Articulation Hypothesis。
6. 系统对每个假设执行简化物理验证，排序并输出置信度。
7. 系统产出 Joint Candidate 列表与 Universal Rig Graph 草案。
8. Artist 审查并修正低置信度关节；系统记录修正。
9. 修正结果连同验证分数写入 Experience Graph，供未来 Pattern Mining 使用。

### Journey B：具备运动证据的资产

1. Artist 提供网格序列或多视角视频作为运动证据。
2. 系统执行 Motion Segmentation，识别刚性簇与相对运动。
3. 系统将运动证据与几何/拓扑证据融合，生成更高置信度的 Articulation Hypothesis。
4. 后续流程与 Journey A 一致。

---
