# §10. 非功能详细设计（UAI-DD-NFR-*，对应 UAI-BD-NFR-001~010）

> 📄 **来源**: `UAI-DD-001 §10` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [09-error-code-system](09-error-code-system.md) | ➡️ 下一节: [11-traceability-matrix](11-traceability-matrix.md)

---


- UAI-DD-NFR-001：模块002/003 内部以 Region 为并行任务粒度，任务调度模型采用"工作窃取（work-stealing）式数据并行"设计方向（具体调度器实现库留待 PoC 选型）。
- UAI-DD-NFR-002：模块013 的资产提交接口在设计上为"提交即返回 run_id，处理异步化"，`ProcessingRun.status` 状态机为 `Accepted → Running → (Completed | PartiallyCompleted | Failed)`。
- UAI-DD-NFR-003：`stage_timeline`（§3.7）记录粒度须精确到模块级（1-10 各一条记录），满足 UAI-BD-NFR-009 可追溯性设计在字段级的落地。
- UAI-DD-NFR-004：密钥配置（LLM/云服务凭据）设计为独立配置源（环境变量/密钥文件引用），任何 `Evidence`/`ProcessingRun`/日志结构体中不得包含凭据字段，作为字段级设计约束落实 UAI-BD-NFR-008。

---
