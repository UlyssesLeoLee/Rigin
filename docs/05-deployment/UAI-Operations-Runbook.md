# Universal Articulation Intelligence — 运用操作手册 (Operations Runbook)

> **文档 ID**: `UAI-OPS-001` &nbsp;|&nbsp; **版本**: v0.1 (Skeleton)
> **作成日**: 2026-08-20

**适用 IPA 过程**: 運用プロセス (Phase 109-117)
**IPA 章节范围**: 4.10 運用プロセス

**本文档目的**: UAI 系统投入生产后的日常运维手册骨架。**PoC 阶段不实施**，V1+ 项目立项时按本骨架填充。

**适用读者**: 运维工程师、SRE、值班人员、技术支持

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 状态 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版骨架 (PoC 阶段占位) | ⏳ V1+ 实施 |

**承认状态**: ⏳ 待 V1+ 项目启动时填实

## 1. 文档目的

为 UAI 系统 (生产环境) 提供:

1. **启动 / 停止 / 重启流程**
2. **健康检查 / 监控 / 告警**
3. **常见问题处理 (Runbook)**
4. **故障恢复流程**
5. **容量管理**

## 2. 适用范围

- **PoC 阶段**: ⏳ N/A (本文为骨架)
- **V1+ 阶段**: ✅ 实施

## 3. 系统概述

UAI 服务架构 (V1+ 草图):

```
[Client (DCC Plugin)]
    ↓ HTTP / gRPC
[uai-api gateway]  ← 限流 / 鉴权 / 监控
    ↓
[uai-core cluster]  ← 无状态, 多副本
    ↓
[uai-llm-provider] [uai-physics-provider] [uai-vector-db] [uai-graph-db]
                                              ↓
                                          [uai-cache (Redis)]
```

## 4. 启动 / 停止

### 4.1 启动 (Start)

```bash
# 1. 拉取最新镜像
docker pull uai/api:v1.0.0
docker pull uai/core:v1.0.0

# 2. 启动依赖服务 (DB, cache)
docker-compose up -d vector-db graph-db cache

# 3. 启动 uai-core
docker-compose up -d uai-core

# 4. 启动 uai-api
docker-compose up -d uai-api

# 5. 健康检查
curl http://localhost:8080/health
```

### 4.2 停止 (Stop)

```bash
# 顺序停止, 先断流量
docker-compose stop uai-api
docker-compose stop uai-core
docker-compose stop vector-db graph-db cache
```

### 4.3 重启 (Restart)

```bash
docker-compose restart uai-core
# 验证健康
sleep 10
curl http://localhost:8080/health
```

## 5. 健康检查 (Health Check)

| 端点 | 检查内容 | 预期 |
|---|---|---|
| `GET /health` | 进程存活 | 200 OK |
| `GET /ready` | 依赖服务就绪 | 200 OK (DB / cache / LLM) |
| `GET /metrics` | Prometheus 指标 | 200 OK (Prometheus 格式) |
| `GET /version` | 版本信息 | 200 OK (JSON) |

## 6. 监控 (Monitoring)

### 6.1 关键指标

| 指标 | 类型 | 阈值 |
|---|---|---|
| `uai_request_duration_seconds` | Histogram | p99 < 5s |
| `uai_request_total` | Counter | 趋势监控 |
| `uai_active_connections` | Gauge | < 1000 |
| `uai_llm_latency_seconds` | Histogram | p99 < 30s |
| `uai_db_query_duration` | Histogram | p99 < 1s |
| `uai_error_rate` | Counter | < 1% |

### 6.2 告警规则

| 告警 | 条件 | 级别 | 通知 |
|---|---|---|---|
| 服务不可用 | `/health` 连续 3 次失败 | P0 | 立即 |
| 响应超时 | p99 > 10s 持续 5 分钟 | P1 | 立即 |
| 错误率激增 | `error_rate > 5%` 持续 1 分钟 | P1 | 立即 |
| LLM 超时 | LLM 调用 > 60s 占比 > 10% | P2 | 工作时间 |
| DB 慢查询 | p99 > 3s 持续 5 分钟 | P2 | 工作时间 |
| 磁盘空间 | 剩余 < 20% | P3 | 邮件 |

## 7. 常见 Runbook

### 7.1 LLM Provider 超时

**症状**: `/metrics` 中 `uai_llm_timeout_total` 急剧上升
**原因**: 真实 LLM 服务降级 / 限流
**处理**:
1. 检查 LLM Provider 健康: `curl http://llm-provider/health`
2. 若 Provider 不可用, 启用 Mock 降级: `kubectl set env uai-core UAI_LLM_FALLBACK=mock`
3. 通知 AI 团队
4. 跟踪 Provider 恢复状态

### 7.2 数据库连接池耗尽

**症状**: `uai_db_pool_exhausted_total` 上升, 响应时间增长
**原因**: 慢查询 / 流量激增
**处理**:
1. 查慢查询日志, 定位问题 SQL
2. 临时扩容连接池: `kubectl scale deployment uai-core --replicas=10`
3. 若需回滚, 启动上一次稳定版本

### 7.3 内存泄漏

**症状**: OOMKilled, 内存使用持续增长
**处理**:
1. 拉 heap dump: `kubectl exec -it <pod> -- jmap -dump:live,format=b,file=/tmp/heap.hprof 1`
2. 滚动重启: `kubectl rollout restart deployment uai-core`
3. 上报 issue, 修复后发新版

## 8. 故障恢复 (Disaster Recovery)

### 8.1 备份策略

| 数据 | 频率 | 保留 | 工具 |
|---|---|---|---|
| 向量索引 | 每日 | 30 天 | LanceDB snapshot |
| 图数据库 | 每日 | 30 天 | Neo4j backup |
| 配置 | 每次变更 | 永久 | Git |
| 日志 | 实时 → S3 | 90 天 | fluentd |

### 8.2 恢复流程

```bash
# 1. 停止服务
kubectl scale deployment uai-core --replicas=0

# 2. 恢复向量索引
lance-cli restore --from s3://uai-backup/vector-2026-08-20

# 3. 恢复图数据库
neo4j-admin restore --from s3://uai-backup/graph-2026-08-20.dump

# 4. 启动服务
kubectl scale deployment uai-core --replicas=3

# 5. 验证
curl http://uai-api/health
```

## 9. 容量管理 (Capacity Management)

| 资源 | 当前 | 告警阈值 | 扩容阈值 |
|---|---|---|---|
| CPU | 40% | 70% | 80% |
| 内存 | 60% | 80% | 90% |
| 磁盘 | 50% | 80% | 90% |
| 网络 | 30% | 70% | 80% |
| DB 连接 | 50% | 80% | 90% |

## 10. 联系方式 (Escalation)

| 级别 | 团队 | 联系人 | 响应时间 |
|---|---|---|---|
| P0 立即 | 值班 SRE | oncall@example.com | 5 分钟 |
| P1 1 小时 | 应用团队 | app-team@example.com | 1 小时 |
| P2 工作时间 | 应用团队 | app-team@example.com | 4 小时 |
| P3 Backlog | 应用团队 | (邮件列表) | 1 周 |

## 11. 变更管理

任何生产变更需:

1. **变更申请**: 提交 change request (Phase 120)
2. **影响分析**: Phase 119
3. **批准**: 项目负责人 + 技术负责人
4. **执行窗口**: 周二 / 周四 14:00-16:00
5. **回滚预案**: 必填
6. **事后报告**: 24 小时内

## 12. ⏳ V1+ 启动 Checklist

- [ ] 监控 (Prometheus + Grafana) 部署
- [ ] 告警 (Alertmanager) 配置
- [ ] 日志 (Loki / ELK) 部署
- [ ] CI/CD 流水线 (UAI-CICD-001) 配置
- [ ] Runbook 演练 (季度一次)
- [ ] 值班轮转建立
- [ ] 容量基线测量 (1 个月)
- [ ] DR 演练 (半年度一次)

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 骨架版 (PoC 占位) | Mavis |
