# §13. CI/CD 集成

> 📄 **来源**: `UAI-ST-001 §13` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [12-acceptance-kpi](12-acceptance-kpi.md) | ➡️ 下一节: [14-traceability](14-traceability.md)

---


| 触发点 | 执行的测试 | 失败处理 |
|---|---|---|
| PR 推送 | ST fast (AC-01~08 + UC-01~09 happy path) | 阻止 merge |
| 合并到 main | ST fast + 降级路径 E2E | 邮件告警 |
| 每日 02:00 | ST full + 性能基准 + DCC 兼容性矩阵 | 周报汇总 |
| 每周日 03:00 | ST weekly (soak/chaos/compat 全矩阵) | 周报汇总 |
| 发布 tag | ST full + V1+ 全部 + 业务方验收签字 | 阻止发布 |

CI 配置示例 (`.github/workflows/system.yml`):
```yaml
system-test:
  runs-on: ubuntu-latest
  needs: [unit, integration]
  steps:
    - uses: actions/checkout@v4
    - run: cargo build --release
    - run: ./target/release/uai-cli submit --batch tests/fixtures/batch/
    - run: ./scripts/st_runner.py --scenarios AC-01..AC-08,UC-01..UC-09
    - run: ./scripts/st_runner.py --scenarios DEG-LLM,DEG-PHY --mock-fail
    - run: ./scripts/st_runner.py --scenarios PERF-01,PERF-02 --report
    - uses: actions/upload-artifact@v3
      with:
        name: st-report
        path: reports/st/
```

---
