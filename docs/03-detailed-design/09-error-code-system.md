# §9. 错误码体系（UAI-DD-ERRCODE-*，对应 UAI-BD-ERR-001~003）

> 📄 **来源**: `UAI-DD-001 §9` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [08-interface-design](08-interface-design.md) | ➡️ 下一节: [10-non-functional-design](10-non-functional-design.md)

---


> 命名空间说明：运行时错误码统一使用 `UAI-ERRC-nnnn` 前缀，与需求定义书 §36 的**需求 ID** `UAI-ERR-001~003` 分属不同命名空间，避免二者在文本检索与追踪矩阵中混淆。

| 错误码 | 类别 | 说明 | 对应设计 |
|---|---|---|---|
| UAI-ERRC-1001 | 输入错误 | 资产格式不支持 | UAI-BD-ERR-001 |
| UAI-ERRC-1002 | 输入错误 | 几何完整性校验失败（非流形/退化） | UAI-BD-ERR-001 |
| UAI-ERRC-1003 | 输入错误 | 超出大小限制 | UAI-BD-ERR-001 |
| UAI-ERRC-2001 | 内部处理失败（单元级） | 单 Region 特征计算异常 | UAI-BD-ERR-002 |
| UAI-ERRC-2002 | 内部处理失败（单元级） | DSL 编译失败 | UAI-BD-ERR-002 |
| UAI-ERRC-2003 | 内部处理失败（系统级） | 内部依赖服务不可达（非降级场景，如配置错误） | UAI-BD-ERR-002 |
| UAI-ERRC-3001 | 验证结果（非系统错误） | 物理验证未通过（Penetration 检出） | UAI-BD-ERR-003 |
| UAI-ERRC-3002 | 验证结果 | 关节失稳检出 | UAI-BD-ERR-003 |
| UAI-ERRC-4001 | 降级通知（非错误） | LLM 降级模式生效 | §5.2 |
| UAI-ERRC-4002 | 降级通知 | 物理验证被跳过 | §5.2 |

设计约束：4xxx 系列不属于错误，是正常业务状态的显式通知，须与真实错误（1xxx/2xxx）在响应封装的 `status` 字段上区分（`PartialSuccess` vs `Error`），避免调用方将降级模式误判为失败（承接 UAI-BD-RISK-001）。

---
