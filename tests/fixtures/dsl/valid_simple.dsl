// UAI-UT-CASE-051 fixture: 合法 DSL（结构完整、role 齐备、含 source_rule_refs）
STRUCTURE simple @rule-sample {
  PART body @rule-bottleneck {
    role: trunk
    SEGMENT seg0 @rule-chain
    JOINT hinge @rule-bottleneck
  }
}
