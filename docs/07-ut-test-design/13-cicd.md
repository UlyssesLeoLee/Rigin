# §13. CI/CD 集成

> 📄 **来源**: `UAI-UT-001 §13` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [12-acceptance](12-acceptance.md) | ➡️ 下一节: [14-traceability](14-traceability.md)

---


| 触发点 | 执行的测试 | 失败处理 |
|---|---|---|
| PR 推送 | fast unit tests + coverage 报告 | 阻止 merge |
| 合并到 main | full unit tests (含 slow) | 邮件告警 |
| 每日 02:00 | mutation testing on core + property tests 10000 cases | 周报汇总 |
| 发布 tag | full + mutation + doc tests + benchmark | 阻止发布 |

CI 配置示例 (`.github/workflows/unit.yml`):
```yaml
on: [push, pull_request]
jobs:
  unit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup default stable
      - run: cargo build --all-targets
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test --lib --bins --features=test-fast
      - run: cargo tarpaulin --out lcov --output-dir coverage
      - uses: codecov/codecov-action@v3
```

---
