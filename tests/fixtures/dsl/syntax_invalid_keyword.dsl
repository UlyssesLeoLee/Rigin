// UAI-UT-CASE-053 fixture: 语法错误 —— 非法关键字（PART / JOINT / SEGMENT / STRUCTURE 之外）
STRUCTURE broken {
  PART body {
    SEGMENT seg0
    WIDGET thing
  }
}
