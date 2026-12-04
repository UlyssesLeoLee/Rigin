// UAI-UT-CASE-054 fixture: 语义错误 —— 顶层 JOINT 孤悬（无 PART 容器）
// 注意：本夹具必须**含至少一个 PART**，否则先撞 S2（0 个 PART ⇒ EmptyStructure 语法错误），
// 就测不到「孤悬 JOINT」这个语义错误了。
STRUCTURE broken {
  PART body {
    role: trunk
    SEGMENT seg0
  }
  JOINT hinge
}
