# §13. CI/CD 集成

> 📄 **来源**: `UAI-IT-001 §13` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [12-acceptance](12-acceptance.md) | ➡️ 下一节: [14-traceability](14-traceability.md)

---


| 触发点 | 执行的测试 | 失败处理 |
|---|---|---|
| PR 推送 | integration fast (--test-threads=4) | 阻止 merge |
| 合并到 main | integration full + Provider 切换回归 | 邮件告警 |
| 每日 02:00 | 跨模块数据流 snapshot + 降级路径回归 | 周报汇总 |
| 发布 tag | integration full + V1+ 集成 | 阻止发布 |

CI 配置示例片段:
```yaml
integration:
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4
    - run: cargo test --test integration --features=test-fast -- --test-threads=4
    - run: cargo test --test integration_provider_swap --features=test-real-providers
    - run: cargo test --test integration_degraded_paths
```

---
