# §7. 关键算法设计方针（UAI-DD-ALG-*，伪代码级，非可编译代码）

> 📄 **来源**: `UAI-DD-001 §7` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [06-dsl-grammar](06-dsl-grammar.md) | ➡️ 下一节: [08-interface-design](08-interface-design.md)

---


### 7.1 Bottleneck 评分算法方针（UAI-DD-ALG-001，对应 UAI-BD-FUNC-002）

```
function bottleneck_score(region, adjacency_graph):
    local_cross_section = min_cross_section_area(region)
    neighbor_avg_cross_section = average(cross_section_area(n) for n in adjacency_graph.neighbors(region))
    ratio = local_cross_section / max(neighbor_avg_cross_section, epsilon)
    score = clamp(1 - ratio, 0, 1)
    return score   # 高分 = 强瓶颈证据，但非关节结论
```
设计约束：该函数**只产出证据分数**，是否判定为 Joint 由 §2.4 GrammarRuleEngine 综合 Motion/Physics/其他 Grammar 规则决定，不在本函数内做二值判定（强制落实 UAI-FR-TOP-006）。

### 7.2 层级拆分终止判断方针（UAI-DD-ALG-002，对应 UAI-BD-FUNC-003）

```
function should_decompose_further(region, evidence, grammar_rules):
    verdicts = [rule.evaluate(region, evidence) for rule in grammar_rules]
    triggered = [v for v in verdicts if v.trigger]
    if triggered is empty:
        return Terminate
    weighted_confidence = weighted_sum(v.confidence for v in triggered)
    if weighted_confidence >= THRESHOLD_CONTINUE:
        return ContinueDecompose(triggering_rules=triggered)
    else:
        return Terminate
```
`THRESHOLD_CONTINUE` 为可配置参数，初始值留待 PoC 基准数据校准（不在本阶段锁定具体数值）。

### 7.3 多假设排序方针（UAI-DD-ALG-003，对应 UAI-DD-MOD-010-A）

```
function rank_hypotheses(hypotheses, validation_reports):
    for h in hypotheses:
        vr = validation_reports[h.hypothesis_id]
        h.final_confidence = confidence_function(
            rule_evidence_strength(h),
            retrieval_similarity(h),
            h.llm_self_confidence,
            physics_score(vr)
        )
    return sort_desc(hypotheses, key=final_confidence)
```

### 7.4 Pattern 抽象方针（UAI-DD-ALG-004，对应 UAI-DD-MOD-012）

```
function abstract_patterns(new_experience_records):
    clusters = cluster_by_condition_signature(new_experience_records)
    for cluster in clusters:
        if support_count(cluster) >= MIN_SUPPORT:
            existing = find_matching_pattern(cluster.signature)
            if existing:
                update_pattern(existing, cluster)  # 版本号递增
            else:
                create_pattern(cluster)
        collect_counterexamples(cluster) into pattern.counterexample_refs
```
`MIN_SUPPORT` 与聚类相似度阈值留待 PoC 阶段确定。

---
