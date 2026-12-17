// UAI-UT-CASE-071 fixture: 合法 DSL（三种关节类型 + hub/extremity 对称部件）
// 覆盖：PART 3 个 / SEGMENT 5 个 / JOINT 3 个（hinge / ball / fixed）
STRUCTURE arm_with_hinge @rule-structure {
  PART trunk @rule-chain {
    role: trunk
    SEGMENT spine0 @rule-chain
    SEGMENT spine1 @rule-chain
    JOINT hinge @rule-bottleneck
  }
  PART arm @rule-chain {
    role: appendage
    SEGMENT upperarm @rule-chain
    JOINT ball @rule-chain
  }
  PART hand @rule-symmetry {
    role: extremity
    SEGMENT palm @rule-symmetry
    SEGMENT fingers @rule-symmetry
    JOINT fixed @rule-symmetry
  }
}
