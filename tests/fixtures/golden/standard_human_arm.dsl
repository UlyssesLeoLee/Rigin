// UAI-UT-CASE-080 golden 输入：标准人类手臂（DSL 中间表示）
//
// 规格「前置条件」点名 `golden_inputs/standard_human_arm.dae`（含 DSL 中间表示）。
// 本仓 MOD-008 编译链的输入是 **DSL 文本**（非 .dae），故 golden 输入用等价结构的
// DSL 夹具表达，偏离已登记（见审计 §7.15）。
STRUCTURE standard_human_arm @rule-structure {
  PART shoulder @rule-hub {
    role: hub
    SEGMENT clavicle @rule-chain
    SEGMENT scapula @rule-symmetry
    JOINT ball @rule-bottleneck
  }
  PART upper_arm @rule-chain {
    role: appendage
    SEGMENT humerus @rule-chain
    JOINT hinge @rule-bottleneck
  }
  PART forearm @rule-chain {
    role: appendage
    SEGMENT radius @rule-symmetry
    SEGMENT ulna @rule-symmetry
    JOINT hinge @rule-bottleneck
  }
  PART hand @rule-symmetry {
    role: extremity
    SEGMENT palm @rule-symmetry
    SEGMENT fingers @rule-symmetry
    JOINT fixed @rule-symmetry
  }
}
