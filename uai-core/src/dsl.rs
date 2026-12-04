//! # Structural DSL 编译器 (Structural DSL Compiler)
//!
//! 对应基本设计书 `UAI-BD-FUNC-006`（DSL 编译）与详细设计 `UAI-DD-DSL-001~006`、
//! 单元测试设计 `UAI-UT-CASE-051~060`（MOD-006 Structural DSL Layer）。
//!
//! ## 处理流水线
//!
//! ```text
//! text --parse(语法)--> IR --validate(语义)--> project --> DslStructure
//!                          |                       |
//!                          |                       +--serialize--> DSL text
//!                          +--compile--> CompiledRig
//! ```
//!
//! - 语法层（[`parse_dsl`]）：只判语法，错误码 `UAI-E-6001`。
//! - 语义层（[`DslValidator`]）：只判语义，错误码 `UAI-E-6002`（`UAI-DD-DSL-006` 要求两类错误**分码**）。
//! - 编译层（[`compile_dsl`]）：语法 -> 语义 -> 编译，产出**确定性**的 [`CompiledRig`]。
//! - 序列化层（[`serialize_dsl`] / [`DslSerializer`]）：AST -> DSL 文本，往返一致（CASE-056）。
//!
//! ## 语法（EBNF，`docs/03-detailed-design/06-dsl-grammar.md`）
//!
//! ```text
//! structure   := "STRUCTURE" identifier "{" part+ "}"
//! part        := "PART" identifier "{" part_attr* segment* joint* "}"
//! part_attr   := "role" ":" role_value
//! role_value  := "hub" | "appendage" | "trunk" | "extremity"
//! segment     := "SEGMENT" identifier
//! joint       := "JOINT" joint_type
//! joint_type  := "rotational" | "hinge" | "ball" | "slider" | "fixed"
//! ```
//!
//! `identifier` 规则为 `[A-Za-z_][A-Za-z0-9_]*`；空白与注释（`//` 行注释、`/* */` 块注释）
//! 任意位置可出现。
//!
//! ## 规则引用扩展（**扩展语法**，EBNF 未定义）
//!
//! `UAI-DD-DSL-005` 要求每个 part / joint 携带 `source_rule_refs` 元数据（保证编译结果仍可
//! 追溯至 §2.4 `GrammarRuleEngine` 的触发规则），但 EBNF 未定义其语法。本实现采用如下**扩展**：
//! identifier 之后可跟 `@` + 逗号分隔的规则 ID 列表（规则 ID 本身是 identifier），
//! 该注解可出现在 `STRUCTURE` / `PART` / `SEGMENT` / `JOINT` 之后。
//!
//! ```text
//! STRUCTURE main @bottleneck {
//!   PART trunk @chain,bottleneck {
//!     SEGMENT seg0 @chain
//!     JOINT hinge @bottleneck
//!   }
//! }
//! ```
//!
//! ## 本实现的明确口径
//!
//! | 项目 | 口径 |
//! |---|---|
//! | 关键字大小写 | `STRUCTURE` / `PART` / `SEGMENT` / `JOINT` / `role` 必须**精确匹配**；`role_value` / `joint_type` 必须为**全小写**（复用 [`PartRole::parse`] / [`JointType::parse`]） |
//! | 结构性名称 | 结构 / part / segment 名必须匹配 identifier 规则 `[A-Za-z_][A-Za-z0-9_]*`（含 `-` 即非法） |
//! | 规则引用 ID | 规则 ID 是**不透明**的追溯标记，**允许** `-`（如 `rule-fallback`），因此不做 identifier 校验 |
//! | `role` 属性 | **必填**（CASE-055）：`PART` 缺 `role` -> 语义错误 [`DslSemanticErrorKind::MissingPartRole`]；同一 `PART` 内重复声明时**以最后一次为准** |
//! | 顶层孤悬 `JOINT` | **语义**错误 [`DslSemanticErrorKind::OrphanJoint`]（CASE-054）：解析器**识别**出顶层 `JOINT` 关键字，由语义校验判为孤悬（不是语法错误） |
//! | 引用解析 | 校验器**不解析引用**（CASE-058）：`@` 规则 ID 等引用不做存在性检查，引用解析留给编译器（MOD-008） |
//! | `PART` 内成员顺序 | 按**源码顺序**记录；EBNF 的 `part_attr* segment* joint*` 顺序约束**不作为语法错误**，改由语义层 V2 判定 |
//! | 公开 AST 与源码顺序 | [`DslPart`] 的 `segments` / `joints` 是**分离**列表，**丢失**二者的交错顺序；源码顺序口径由内部 IR 保留（V2 判定与关节 -> segment 绑定均按源码顺序） |
//! | 关节命名 | `CompiledJoint.name` = `<part>.<joint_index>`，`joint_index` 为该 `PART` 内 `JOINT` 的 0 基序号（确定性，无随机） |
//! | 关节锚点 | `CompiledJoint.segment` = 该 `JOINT` **之前最近的 `SEGMENT`** 名（源码顺序）；语义校验通过后必为 `Some` |
//! | `Hierarchy` 约束 | 恒 1 条；`targets` = 全部 part 名（声明顺序） |
//! | `Chain` 约束 | 每个含 **>= 2 个 `SEGMENT`** 的 part 1 条；`targets` = 该 part 的 segment 名（声明顺序） |
//! | `Symmetry` 约束 | 每个 `role` 为 `hub` / `extremity` 的 part 1 条；`targets` = 该 part 的 segment 名（声明顺序） |
//! | 约束顺序 | `Hierarchy` -> `Chain`（part 声明顺序）-> `Symmetry`（part 声明顺序） |
//! | 约束的 `source_rule_refs` | 参与该约束的 part / segment 的 `source_rule_refs` 并集（去重，保持首次出现顺序）：`Hierarchy` = 全部 part；`Chain` / `Symmetry` = 该 part + 其 segment |
//! | `skinning_regions` | part 名（声明顺序） |
//! | rig 的 `source_rule_refs` | structure -> part -> segment -> joint 四组并集（去重，保持首次出现顺序） |
//! | 序列化强制校验 | [`serialize_dsl`] 遇到缺 `source_rule_refs` 的节点时返回语义错误 [`DslSemanticErrorKind::MissingSourceRuleRefs`]（CASE-060），**不**产出无追溯信息的 DSL |
//!
//! ## 错误分类与错误码
//!
//! | 类别 | 变体 | 错误码 |
//! |---|---|---|
//! | 语法 | [`DslError::Syntax`]（携带 `line` / `col` / `expected` / [`DslSyntaxErrorKind`]） | `UAI-E-6001` |
//! | 语义 | [`DslError::Semantic`]（携带 [`DslSemanticErrorKind`]） | `UAI-E-6002` |
//!
//! ## 语义校验清单（`UAI-DD-DSL-006`，独立于编译执行）
//!
//! | # | 条件 | 错误类别 | 错误码 | kind |
//! |---|---|---|---|---|
//! | S1 | 未知关键字 / 未知 `role` 取值 / 缺少 `}` / 非法 identifier | 语法 | `UAI-E-6001` | `InvalidKeyword` / `InvalidRoleValue` / `MissingBrace` / `InvalidIdentifier` |
//! | S2 | `STRUCTURE` 内 0 个 `PART`（EBNF 要求 `part+`） | 语法 | `UAI-E-6001` | `EmptyStructure` |
//! | V1 | `PART` 内 0 个 `SEGMENT` | 语义 | `UAI-E-6002` | `PartWithoutSegment` |
//! | V2 | `JOINT` 之前该 `PART` 内无 `SEGMENT` | 语义 | `UAI-E-6002` | `JointWithoutSegment` |
//! | V3 | `PART` 名重复 | 语义 | `UAI-E-6002` | `DuplicatePartName` |
//! | V4 | 同一 `PART` 内 `SEGMENT` 名重复 | 语义 | `UAI-E-6002` | `DuplicateSegmentName` |
//! | V5 | `PART` 缺 `role`（CASE-055） | 语义 | `UAI-E-6002` | `MissingPartRole` |
//! | V6 | 顶层孤悬 `JOINT`（CASE-054） | 语义 | `UAI-E-6002` | `OrphanJoint` |
//!
//! 校验顺序是确定的：结构级（`OrphanJoint` -> `DuplicatePartName`）-> 逐 part
//! （`MissingPartRole` -> `PartWithoutSegment` -> `JointWithoutSegment` -> `DuplicateSegmentName`）
//! -> `EmptyStructure`（语法，随 AST 投影一并检查）。
//!
//! [`PartRole::parse`]: crate::rig_types::PartRole::parse
//! [`JointType::parse`]: crate::rig_types::JointType::parse

#![allow(dead_code)]

use std::fmt;

use serde::{Deserialize, Serialize};

pub use crate::rig_types::{JointType, PartRole};

// ==================== 错误类型 ====================

/// 语法错误种类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DslSyntaxErrorKind {
    /// 缺少 `}`（CASE-052）
    MissingBrace,
    /// 未知 / 非法关键字（CASE-053）
    InvalidKeyword,
    /// 缺少 `STRUCTURE` 声明（CASE-059：空输入）
    MissingStructure,
    /// 非法标识符
    InvalidIdentifier,
    /// 大括号不配对
    UnbalancedBraces,
    /// 非法 `role` 取值
    InvalidRoleValue,
    /// 非法 `JOINT` 类型
    InvalidJointType,
    /// 非法字符
    UnexpectedCharacter,
    /// 注释未闭合
    UnterminatedComment,
    /// `STRUCTURE` 内 0 个 `PART`（EBNF `part+`）
    EmptyStructure,
    /// `STRUCTURE` 结束后仍有剩余内容
    TrailingContent,
}

/// 语义错误种类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DslSemanticErrorKind {
    /// 顶层孤悬 `JOINT`（CASE-054）
    OrphanJoint,
    /// `PART` 缺 `role`（CASE-055）
    MissingPartRole,
    /// `PART` 名重复
    DuplicatePartName,
    /// 同一 `PART` 内 `SEGMENT` 名重复
    DuplicateSegmentName,
    /// `PART` 内 0 个 `SEGMENT`
    PartWithoutSegment,
    /// `JOINT` 之前该 `PART` 内无 `SEGMENT`
    JointWithoutSegment,
    /// 节点缺 `source_rule_refs`（CASE-060）
    MissingSourceRuleRefs,
}

/// DSL 解析 / 编译错误
///
/// 语法错误（[`DslError::Syntax`]）与语义错误（[`DslError::Semantic`]）**严格区分**
/// （`UAI-DD-DSL-006`）：语法错误 = 结构不合法；语义错误 = 结构合法但违反约束。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DslError {
    /// 语法错误：结构不合法（错误码 `UAI-E-6001`）
    Syntax {
        /// 行号（1 基）
        line: usize,
        /// 列号（1 基）
        col: usize,
        /// 期望的记号 / 关键字
        expected: String,
        /// 语法错误种类
        kind: DslSyntaxErrorKind,
        /// 错误原因
        reason: String,
    },
    /// 语义错误：结构合法但违反约束（错误码 `UAI-E-6002`）
    Semantic {
        /// 语义错误种类
        kind: DslSemanticErrorKind,
        /// 错误原因
        reason: String,
    },
}

impl DslError {
    /// 错误码（`UAI-E-6001` / `UAI-E-6002`）
    pub fn code(&self) -> &'static str {
        match self {
            Self::Syntax { .. } => "UAI-E-6001",
            Self::Semantic { .. } => "UAI-E-6002",
        }
    }

    /// 是否为语法错误
    pub fn is_syntax(&self) -> bool {
        matches!(self, Self::Syntax { .. })
    }

    /// 是否为语义错误
    pub fn is_semantic(&self) -> bool {
        matches!(self, Self::Semantic { .. })
    }
}

impl fmt::Display for DslError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                line,
                col,
                expected,
                reason,
                ..
            } => write!(
                f,
                "[UAI-E-6001] DSL syntax error at line {line}, col {col} (expected {expected}): {reason}"
            ),
            Self::Semantic { reason, .. } => {
                write!(f, "[UAI-E-6002] DSL semantic error: {reason}")
            }
        }
    }
}

impl std::error::Error for DslError {}

// ==================== 抽象语法树（公开 AST 投影） ====================

/// 解析得到的结构（AST 投影）
///
/// 注意：本结构是源码顺序 IR 的**投影**，`DslPart` 的 `segments` / `joints` 是分离列表，
/// **丢失**二者的交错顺序（详见模块文档「公开 AST 与源码顺序」一行）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DslStructure {
    /// 结构名
    pub name: String,
    /// 部件列表（源码声明顺序）
    pub parts: Vec<DslPart>,
    /// 结构级规则引用（`@` 注解）
    pub source_rule_refs: Vec<String>,
}

/// 部件
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DslPart {
    /// 部件名
    pub name: String,
    /// 部件角色（**必填**：缺 `role` 的 `PART` 不构成合法 AST）
    pub role: PartRole,
    /// 段列表（源码声明顺序）
    pub segments: Vec<DslSegment>,
    /// 关节列表（源码声明顺序）
    pub joints: Vec<DslJoint>,
    /// 部件级规则引用（`@` 注解）
    pub source_rule_refs: Vec<String>,
}

/// 段
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DslSegment {
    /// 段名
    pub name: String,
    /// 段级规则引用（`@` 注解）
    pub source_rule_refs: Vec<String>,
}

/// 关节（DSL 中关节无独立标识，编译期按 `<part>.<index>` 命名）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DslJoint {
    /// 关节类型
    pub joint_type: JointType,
    /// 关节级规则引用（`@` 注解）
    pub source_rule_refs: Vec<String>,
}

// ==================== 编译产物 ====================

/// 约束类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConstraintKind {
    /// 层级约束：part 之间的归属关系
    Hierarchy,
    /// 对称约束：同一 part 内段的对称关系
    Symmetry,
    /// 链式约束：同一 part 内段的前后串联关系
    Chain,
}

/// 编译后的 Rig（`UAI-BD-FUNC-006` 输出：结构化，非 DSL 文本）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledRig {
    /// 结构名
    pub name: String,
    /// 部件列表（声明顺序）
    pub parts: Vec<CompiledPart>,
    /// 关节列表（按 part 声明顺序，part 内按源码顺序）
    pub joints: Vec<CompiledJoint>,
    /// 约束列表（`Hierarchy` -> `Chain` -> `Symmetry`）
    pub constraints: Vec<CompiledConstraint>,
    /// 蒙皮区域（part 名，声明顺序）
    pub skinning_regions: Vec<String>,
    /// 结构级规则引用并集（structure -> part -> segment -> joint）
    pub source_rule_refs: Vec<String>,
}

/// 编译后的部件
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledPart {
    /// 部件名
    pub name: String,
    /// 部件角色（`role` 必填，故恒为 `Some`）
    pub role: Option<PartRole>,
    /// 段列表（声明顺序）
    pub segments: Vec<CompiledSegment>,
    /// 部件级规则引用
    pub source_rule_refs: Vec<String>,
}

/// 编译后的段
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledSegment {
    /// 段名
    pub name: String,
    /// 所属部件名
    pub part: String,
    /// 段级规则引用
    pub source_rule_refs: Vec<String>,
}

/// 编译后的关节
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledJoint {
    /// 关节名（`<part>.<joint_index>`）
    pub name: String,
    /// 关节类型
    pub joint_type: JointType,
    /// 所属部件名
    pub part: String,
    /// 锚定段（该关节之前最近的 `SEGMENT`）
    pub segment: Option<String>,
    /// 关节级规则引用
    pub source_rule_refs: Vec<String>,
}

/// 编译后的约束
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledConstraint {
    /// 约束类型
    pub kind: ConstraintKind,
    /// 约束目标（名称列表，声明顺序）
    pub targets: Vec<String>,
    /// 参与该约束的 part / segment 的规则引用并集
    pub source_rule_refs: Vec<String>,
}

// ==================== 词法分析 ====================

/// 记号位置（1 基）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    /// 行号（1 基）
    line: usize,
    /// 列号（1 基）
    col: usize,
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, col {}", self.line, self.col)
    }
}

/// 词法记号
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// 标识符或关键字
    Ident(String),
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `:`
    Colon,
    /// `@`
    At,
    /// `,`
    Comma,
}

/// 带位置的记号
#[derive(Debug, Clone)]
struct SpannedToken {
    /// 记号
    token: Token,
    /// 位置
    span: Span,
}

/// 手写词法分析器（无外部依赖；空白与注释在任意位置跳过）
struct Lexer<'a> {
    /// 源字节
    bytes: &'a [u8],
    /// 游标
    pos: usize,
    /// 当前行号
    line: usize,
    /// 当前列号
    col: usize,
}

impl<'a> Lexer<'a> {
    /// 构造词法分析器
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    /// 读取游标处字节
    fn at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    /// 当前游标位置
    fn span(&self) -> Span {
        Span {
            line: self.line,
            col: self.col,
        }
    }

    /// 消费一个字节
    fn bump(&mut self) -> Option<u8> {
        let b = self.at(0)?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(b)
    }

    /// 当前游标处的字符（用于错误消息）
    fn current_char(&self) -> char {
        self.bytes
            .get(self.pos..)
            .and_then(|s| std::str::from_utf8(s).ok())
            .and_then(|s| s.chars().next())
            .unwrap_or('\u{fffd}')
    }

    /// 跳过空白与注释
    fn skip_trivia(&mut self) -> Result<(), DslError> {
        loop {
            match self.at(0) {
                Some(b' ' | b'\t' | b'\r' | b'\n') => {
                    self.bump();
                }
                Some(b'/') if self.at(1) == Some(b'/') => {
                    while let Some(b) = self.at(0) {
                        if b == b'\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some(b'/') if self.at(1) == Some(b'*') => {
                    let start = self.span();
                    self.bump();
                    self.bump();
                    loop {
                        match self.bump() {
                            None => {
                                return Err(syntax_error(
                                    start,
                                    DslSyntaxErrorKind::UnterminatedComment,
                                    "*/",
                                    "unterminated block comment".to_string(),
                                ));
                            }
                            Some(b'*') if self.at(0) == Some(b'/') => {
                                self.bump();
                                break;
                            }
                            Some(_) => {}
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    /// 取下一个记号（`None` = 输入结束）
    fn next_token(&mut self) -> Result<Option<SpannedToken>, DslError> {
        self.skip_trivia()?;
        let span = self.span();
        let Some(b) = self.at(0) else {
            return Ok(None);
        };
        let token = match b {
            b'{' => {
                self.bump();
                Token::LBrace
            }
            b'}' => {
                self.bump();
                Token::RBrace
            }
            b':' => {
                self.bump();
                Token::Colon
            }
            b'@' => {
                self.bump();
                Token::At
            }
            b',' => {
                self.bump();
                Token::Comma
            }
            b if b.is_ascii_alphabetic() || b == b'_' => {
                // 词：标识符字符 + `-`。`-` 只允许出现在**规则引用 ID** 中；
                // 结构性名称（结构 / part / segment 名）在解析阶段按 identifier 规则校验。
                let mut word = String::new();
                while let Some(c) = self.at(0) {
                    if c.is_ascii_alphanumeric() || c == b'_' || c == b'-' {
                        word.push(char::from(c));
                        self.bump();
                    } else {
                        break;
                    }
                }
                Token::Ident(word)
            }
            _ => {
                let ch = self.current_char();
                return Err(syntax_error(
                    span,
                    DslSyntaxErrorKind::InvalidIdentifier,
                    EXPECTED_IDENTIFIER,
                    format!("unexpected character '{ch}'"),
                ));
            }
        };
        Ok(Some(SpannedToken { token, span }))
    }
}

/// 词法分析入口
fn lex(text: &str) -> Result<Vec<SpannedToken>, DslError> {
    let mut lexer = Lexer::new(text);
    let mut tokens = Vec::new();
    while let Some(token) = lexer.next_token()? {
        tokens.push(token);
    }
    Ok(tokens)
}

/// 校验 identifier 规则 `[A-Za-z_][A-Za-z0-9_]*`
fn is_identifier(word: &str) -> bool {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// ==================== 语法分析 ====================

/// 递归下降语法分析器
struct Parser {
    /// 记号流
    tokens: Vec<SpannedToken>,
    /// 游标
    idx: usize,
}

impl Parser {
    /// 构造语法分析器
    fn new(tokens: Vec<SpannedToken>) -> Self {
        Self { tokens, idx: 0 }
    }

    /// 查看当前记号
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.idx).map(|t| &t.token)
    }

    /// 当前记号位置（输入结束时退化为最后一个记号位置）
    fn span_here(&self) -> Span {
        self.tokens
            .get(self.idx)
            .or_else(|| self.tokens.last())
            .map_or(Span { line: 1, col: 1 }, |t| t.span)
    }

    /// 构造「非预期记号」错误
    fn unexpected_token(&self, token: &Token, expected: &str) -> DslError {
        let span = self.span_here();
        match token {
            Token::Ident(id) => syntax_error(
                span,
                DslSyntaxErrorKind::InvalidKeyword,
                expected,
                format!("unknown keyword '{id}' (expected {expected})"),
            ),
            Token::RBrace => syntax_error(
                span,
                DslSyntaxErrorKind::UnbalancedBraces,
                expected,
                format!("unexpected '}}' (expected {expected})"),
            ),
            other => syntax_error(
                span,
                DslSyntaxErrorKind::InvalidKeyword,
                expected,
                format!("unexpected token {other:?} (expected {expected})"),
            ),
        }
    }

    /// 构造「输入意外结束」错误
    fn unexpected_eof(&self, expected: &str) -> DslError {
        let span = self.span_here();
        syntax_error(
            span,
            DslSyntaxErrorKind::MissingBrace,
            expected,
            format!("unexpected end of input (expected {expected})"),
        )
    }

    /// 期望一个记号
    fn expect_token(&mut self, token: &Token, expected: &str) -> Result<(), DslError> {
        if self.peek() == Some(token) {
            self.idx += 1;
            Ok(())
        } else {
            match self.peek().cloned() {
                Some(other) => Err(self.unexpected_token(&other, expected)),
                None => Err(self.unexpected_eof(expected)),
            }
        }
    }

    /// 期望一个关键字
    fn expect_keyword(&mut self, keyword: &str, expected: &str) -> Result<(), DslError> {
        match self.peek().cloned() {
            Some(Token::Ident(id)) if id == keyword => {
                self.idx += 1;
                Ok(())
            }
            Some(
                Token::Ident(_)
                | Token::LBrace
                | Token::RBrace
                | Token::Colon
                | Token::At
                | Token::Comma,
            ) => {
                let span = self.span_here();
                Err(syntax_error(
                    span,
                    DslSyntaxErrorKind::MissingStructure,
                    expected,
                    format!("expected keyword '{keyword}'"),
                ))
            }
            None => Err(self.unexpected_eof(expected)),
        }
    }

    /// 期望一个标识符（`[A-Za-z_][A-Za-z0-9_]*`）
    fn expect_ident(&mut self, expected: &str) -> Result<String, DslError> {
        let span = self.span_here();
        match self.peek().cloned() {
            Some(Token::Ident(id)) => {
                self.idx += 1;
                if !is_identifier(&id) {
                    return Err(syntax_error(
                        span,
                        DslSyntaxErrorKind::InvalidIdentifier,
                        expected,
                        format!("invalid identifier '{id}' (expected [A-Za-z_][A-Za-z0-9_]*)"),
                    ));
                }
                Ok(id)
            }
            Some(other) => Err(self.unexpected_token(&other, expected)),
            None => Err(self.unexpected_eof(expected)),
        }
    }

    /// 期望一个规则引用 ID
    ///
    /// 规则 ID 是**不透明**的追溯标记（`UAI-DD-DSL-005`），允许 `-`（如 `rule-fallback`），
    /// 因此不做 identifier 规则校验。
    fn expect_rule_ref(&mut self) -> Result<String, DslError> {
        match self.peek().cloned() {
            Some(Token::Ident(id)) => {
                self.idx += 1;
                Ok(id)
            }
            Some(other) => Err(self.unexpected_token(&other, EXPECTED_IDENTIFIER)),
            None => Err(self.unexpected_eof(EXPECTED_IDENTIFIER)),
        }
    }

    /// 解析 `@` 规则引用注解（扩展语法，可缺省）
    fn parse_annotations(&mut self) -> Result<Vec<String>, DslError> {
        let mut refs = Vec::new();
        if self.peek() != Some(&Token::At) {
            return Ok(refs);
        }
        self.idx += 1;
        loop {
            refs.push(self.expect_rule_ref()?);
            if self.peek() == Some(&Token::Comma) {
                self.idx += 1;
            } else {
                break;
            }
        }
        Ok(refs)
    }

    /// 解析 `STRUCTURE { ... }`
    fn parse_structure(&mut self) -> Result<IrStructure, DslError> {
        self.expect_keyword("STRUCTURE", EXPECTED_STRUCTURE)?;
        let name = self.expect_ident(EXPECTED_IDENTIFIER)?;
        let source_rule_refs = self.parse_annotations()?;
        self.expect_token(&Token::LBrace, "{")?;

        let mut parts = Vec::new();
        let mut orphan_joints = Vec::new();
        loop {
            let Some(token) = self.peek().cloned() else {
                return Err(self.unexpected_eof(EXPECTED_BRACE));
            };
            match token {
                Token::RBrace => break,
                Token::Ident(id) if id == "PART" => parts.push(self.parse_part()?),
                Token::Ident(id) if id == "JOINT" => {
                    // 顶层 `JOINT`：语法上识别为关节，语义上由校验器判为孤悬（CASE-054）
                    orphan_joints.push(self.parse_joint()?);
                }
                Token::Ident(_) => {
                    let span = self.span_here();
                    return Err(syntax_error(
                        span,
                        DslSyntaxErrorKind::InvalidKeyword,
                        EXPECTED_KEYWORDS,
                        "unknown keyword (expected PART or '}' or a top-level JOINT)".to_string(),
                    ));
                }
                other => return Err(self.unexpected_token(&other, EXPECTED_KEYWORDS)),
            }
        }
        self.expect_token(&Token::RBrace, EXPECTED_BRACE)?;
        Ok(IrStructure {
            name,
            parts,
            orphan_joints,
            source_rule_refs,
        })
    }

    /// 解析 `PART { ... }`
    fn parse_part(&mut self) -> Result<IrPart, DslError> {
        self.expect_keyword("PART", "PART")?;
        let name = self.expect_ident(EXPECTED_IDENTIFIER)?;
        let source_rule_refs = self.parse_annotations()?;
        self.expect_token(&Token::LBrace, "{")?;

        let mut role: Option<PartRole> = None;
        let mut members: Vec<IrMember> = Vec::new();

        loop {
            let Some(token) = self.peek().cloned() else {
                return Err(self.unexpected_eof(EXPECTED_BRACE));
            };
            match token {
                Token::RBrace => break,
                Token::Ident(id) => match id.as_str() {
                    "role" => {
                        self.idx += 1;
                        self.expect_token(&Token::Colon, ":")?;
                        let span = self.span_here();
                        let value = self.expect_ident(EXPECTED_ROLE_VALUE)?;
                        match PartRole::parse(&value) {
                            Some(parsed) => role = Some(parsed),
                            None => {
                                return Err(syntax_error(
                                    span,
                                    DslSyntaxErrorKind::InvalidRoleValue,
                                    EXPECTED_ROLE_VALUE,
                                    format!("unknown role value '{value}'"),
                                ));
                            }
                        }
                    }
                    "SEGMENT" => {
                        self.idx += 1;
                        let seg_name = self.expect_ident(EXPECTED_IDENTIFIER)?;
                        let refs = self.parse_annotations()?;
                        members.push(IrMember::Segment(DslSegment {
                            name: seg_name,
                            source_rule_refs: refs,
                        }));
                    }
                    "JOINT" => {
                        members.push(IrMember::Joint(self.parse_joint()?));
                    }
                    _ => {
                        let span = self.span_here();
                        return Err(syntax_error(
                            span,
                            DslSyntaxErrorKind::InvalidKeyword,
                            EXPECTED_KEYWORDS,
                            format!("unknown keyword '{id}' (expected role, SEGMENT or JOINT)"),
                        ));
                    }
                },
                other => return Err(self.unexpected_token(&other, EXPECTED_KEYWORDS)),
            }
        }
        self.expect_token(&Token::RBrace, EXPECTED_BRACE)?;
        Ok(IrPart {
            name,
            role,
            members,
            source_rule_refs,
        })
    }

    /// 解析 `JOINT joint_type`
    fn parse_joint(&mut self) -> Result<DslJoint, DslError> {
        self.expect_keyword("JOINT", "JOINT")?;
        let span = self.span_here();
        let joint_value = self.expect_ident(EXPECTED_JOINT_TYPE)?;
        let Some(joint_type) = JointType::parse(&joint_value) else {
            return Err(syntax_error(
                span,
                DslSyntaxErrorKind::InvalidJointType,
                EXPECTED_JOINT_TYPE,
                format!("unknown joint type '{joint_value}'"),
            ));
        };
        let source_rule_refs = self.parse_annotations()?;
        Ok(DslJoint {
            joint_type,
            source_rule_refs,
        })
    }
}

// ==================== 源码顺序 IR（内部） ====================

/// 解析中间表示：保留 `PART` 内成员的**源码顺序**
struct IrStructure {
    /// 结构名
    name: String,
    /// 部件列表
    parts: Vec<IrPart>,
    /// 顶层孤悬关节（CASE-054）
    orphan_joints: Vec<DslJoint>,
    /// 结构级规则引用
    source_rule_refs: Vec<String>,
}

/// IR 部件
struct IrPart {
    /// 部件名
    name: String,
    /// 部件角色（缺省时为 `None`，由语义层判为 `MissingPartRole`）
    role: Option<PartRole>,
    /// 成员（源码顺序）
    members: Vec<IrMember>,
    /// 部件级规则引用
    source_rule_refs: Vec<String>,
}

/// IR 成员（源码顺序）
enum IrMember {
    /// 段
    Segment(DslSegment),
    /// 关节
    Joint(DslJoint),
}

/// IR 中某部件的段列表（源码顺序）
fn ir_segments(part: &IrPart) -> Vec<&DslSegment> {
    part.members
        .iter()
        .filter_map(|member| match member {
            IrMember::Segment(seg) => Some(seg),
            IrMember::Joint(_) => None,
        })
        .collect()
}

/// 解析文本 -> IR（仅语法层）
fn parse_ir(text: &str) -> Result<IrStructure, DslError> {
    let tokens = lex(text)?;
    let mut parser = Parser::new(tokens);
    let structure = parser.parse_structure()?;
    if let Some(token) = parser.peek().cloned() {
        let span = parser.span_here();
        let kind = if token == Token::RBrace {
            DslSyntaxErrorKind::UnbalancedBraces
        } else {
            DslSyntaxErrorKind::TrailingContent
        };
        return Err(syntax_error(
            span,
            kind,
            "end of input",
            "unexpected trailing content after STRUCTURE".to_string(),
        ));
    }
    Ok(structure)
}

/// IR -> 公开 AST 投影
fn project(ir: &IrStructure) -> Result<DslStructure, DslError> {
    check_has_parts(ir)?;
    Ok(DslStructure {
        name: ir.name.clone(),
        parts: ir
            .parts
            .iter()
            .map(project_part)
            .collect::<Result<Vec<DslPart>, DslError>>()?,
        source_rule_refs: ir.source_rule_refs.clone(),
    })
}

/// IR 部件 -> 公开 AST 部件（投影）
fn project_part(part: &IrPart) -> Result<DslPart, DslError> {
    let role = part.role.ok_or_else(|| {
        semantic_error(
            DslSemanticErrorKind::MissingPartRole,
            format!("PART '{}' declares no role", part.name),
        )
    })?;
    Ok(DslPart {
        name: part.name.clone(),
        role,
        segments: ir_segments(part).into_iter().cloned().collect(),
        joints: part
            .members
            .iter()
            .filter_map(|member| match member {
                IrMember::Joint(joint) => Some(joint.clone()),
                IrMember::Segment(_) => None,
            })
            .collect(),
        source_rule_refs: part.source_rule_refs.clone(),
    })
}

// ==================== 语义校验 ====================

/// DSL 语义校验器（`UAI-DD-DSL-006`：独立于编译执行，且与语法错误**分码**）
///
/// 校验顺序是确定的：结构级（`OrphanJoint` -> `DuplicatePartName`）-> 逐 part
/// （`MissingPartRole` -> `PartWithoutSegment` -> `JointWithoutSegment` -> `DuplicateSegmentName`）。
///
/// 校验器**不解析引用**（CASE-058）：`@` 规则 ID 等引用不做存在性检查。
pub struct DslValidator;

impl DslValidator {
    /// 语法 + 语义校验，返回公开 AST
    ///
    /// 语法错误返回 [`DslError::Syntax`]（`UAI-E-6001`），语义错误返回
    /// [`DslError::Semantic`]（`UAI-E-6002`）。
    pub fn validate(text: &str) -> Result<DslStructure, DslError> {
        let ir = parse_ir(text)?;
        Self::validate_ir(&ir)?;
        project(&ir)
    }

    /// 语义校验（源码顺序口径）
    ///
    /// **含 S2**（`STRUCTURE` 内 0 个 `PART`）：该检查此前只挂在 `project()` 上，
    /// 导致 `compile_dsl` 绕过它 ⇒ 空结构被编译成 0 part / 0 joint 的 rig。
    /// 挂到 `validate_ir` 后，`parse_dsl` / `validate` / `compile_dsl` **三个入口口径一致**。
    fn validate_ir(ir: &IrStructure) -> Result<(), DslError> {
        check_has_parts(ir)?;
        check_orphan_joints(ir)?;
        check_unique_part_names(ir)?;
        for part in &ir.parts {
            check_part_has_role(part)?;
            check_part_has_segment(part)?;
            check_joint_has_segment(part)?;
            check_unique_segment_names(part)?;
        }
        Ok(())
    }
}

/// V6：顶层孤悬 `JOINT`（CASE-054）
fn check_orphan_joints(ir: &IrStructure) -> Result<(), DslError> {
    if let Some(joint) = ir.orphan_joints.first() {
        return Err(semantic_error(
            DslSemanticErrorKind::OrphanJoint,
            format!(
                "JOINT {} appears outside any PART container",
                joint.joint_type.as_str()
            ),
        ));
    }
    Ok(())
}

/// V3：`PART` 名重复（结构级）
fn check_unique_part_names(ir: &IrStructure) -> Result<(), DslError> {
    let mut seen: Vec<&str> = Vec::new();
    for part in &ir.parts {
        if seen.contains(&part.name.as_str()) {
            return Err(semantic_error(
                DslSemanticErrorKind::DuplicatePartName,
                format!("duplicate PART name '{}'", part.name),
            ));
        }
        seen.push(part.name.as_str());
    }
    Ok(())
}

/// V5：`PART` 缺 `role`（CASE-055）
fn check_part_has_role(part: &IrPart) -> Result<(), DslError> {
    if part.role.is_none() {
        return Err(semantic_error(
            DslSemanticErrorKind::MissingPartRole,
            format!("PART '{}' declares no role", part.name),
        ));
    }
    Ok(())
}

/// V1：`PART` 内 0 个 `SEGMENT`
fn check_part_has_segment(part: &IrPart) -> Result<(), DslError> {
    if ir_segments(part).is_empty() {
        return Err(semantic_error(
            DslSemanticErrorKind::PartWithoutSegment,
            format!("PART '{}' declares no SEGMENT", part.name),
        ));
    }
    Ok(())
}

/// V2：`JOINT` 之前该 `PART` 内无 `SEGMENT`（源码顺序）
fn check_joint_has_segment(part: &IrPart) -> Result<(), DslError> {
    let mut seen_segment = false;
    for member in &part.members {
        match member {
            IrMember::Segment(_) => seen_segment = true,
            IrMember::Joint(_) => {
                if !seen_segment {
                    return Err(semantic_error(
                        DslSemanticErrorKind::JointWithoutSegment,
                        format!(
                            "PART '{}' has a JOINT without an adjacent SEGMENT",
                            part.name
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// V4：同一 `PART` 内 `SEGMENT` 名重复
fn check_unique_segment_names(part: &IrPart) -> Result<(), DslError> {
    let mut seen: Vec<&str> = Vec::new();
    for seg in ir_segments(part) {
        if seen.contains(&seg.name.as_str()) {
            return Err(semantic_error(
                DslSemanticErrorKind::DuplicateSegmentName,
                format!(
                    "PART '{}' declares duplicate SEGMENT name '{}'",
                    part.name, seg.name
                ),
            ));
        }
        seen.push(seg.name.as_str());
    }
    Ok(())
}

/// S2：`STRUCTURE` 内 0 个 `PART`（EBNF 要求 `part+`）
fn check_has_parts(ir: &IrStructure) -> Result<(), DslError> {
    if ir.parts.is_empty() {
        return Err(syntax_error(
            Span { line: 1, col: 1 },
            DslSyntaxErrorKind::EmptyStructure,
            EXPECTED_PART,
            "STRUCTURE must declare at least one PART (EBNF: part+)".to_string(),
        ));
    }
    Ok(())
}

// ==================== 编译 ====================

/// 编译 IR -> [`CompiledRig`]
///
/// 语义校验已在上游执行；此处再做一次 V2 防御性复检，保证编译层**绝不**产出
/// 「关节无锚点」的非法 rig。
fn compile_structure(ir: &IrStructure) -> Result<CompiledRig, DslError> {
    for part in &ir.parts {
        check_joint_has_segment(part)?;
    }
    Ok(build_rig(ir))
}

/// 编译 IR -> [`CompiledRig`]（不做任何校验）
///
/// 仅供「缺少语义校验会产出非法 rig」的回归用例使用（见测试模块）。
fn build_rig(ir: &IrStructure) -> CompiledRig {
    CompiledRig {
        name: ir.name.clone(),
        parts: compile_parts(ir),
        joints: compile_joints(ir),
        constraints: build_constraints(ir),
        skinning_regions: ir.parts.iter().map(|part| part.name.clone()).collect(),
        source_rule_refs: collect_rule_refs(ir),
    }
}

/// 编译部件列表
fn compile_parts(ir: &IrStructure) -> Vec<CompiledPart> {
    ir.parts
        .iter()
        .map(|part| CompiledPart {
            name: part.name.clone(),
            role: part.role,
            segments: ir_segments(part)
                .into_iter()
                .map(|seg| CompiledSegment {
                    name: seg.name.clone(),
                    part: part.name.clone(),
                    source_rule_refs: seg.source_rule_refs.clone(),
                })
                .collect(),
            source_rule_refs: part.source_rule_refs.clone(),
        })
        .collect()
}

/// 编译关节列表
fn compile_joints(ir: &IrStructure) -> Vec<CompiledJoint> {
    let mut out = Vec::new();
    for part in &ir.parts {
        let mut joint_index = 0usize;
        let mut anchor: Option<String> = None;
        for member in &part.members {
            match member {
                IrMember::Segment(seg) => anchor = Some(seg.name.clone()),
                IrMember::Joint(joint) => {
                    out.push(CompiledJoint {
                        name: format!("{}.{}", part.name, joint_index),
                        joint_type: joint.joint_type,
                        part: part.name.clone(),
                        segment: anchor.clone(),
                        source_rule_refs: joint.source_rule_refs.clone(),
                    });
                    joint_index += 1;
                }
            }
        }
    }
    out
}

/// 编译约束列表（`Hierarchy` -> `Chain` -> `Symmetry`）
fn build_constraints(ir: &IrStructure) -> Vec<CompiledConstraint> {
    let mut out = Vec::new();
    out.push(hierarchy_constraint(ir));
    out.extend(chain_constraints(ir));
    out.extend(symmetry_constraints(ir));
    out
}

/// `Hierarchy` 约束（恒 1 条）
fn hierarchy_constraint(ir: &IrStructure) -> CompiledConstraint {
    let mut refs: Vec<String> = Vec::new();
    for part in &ir.parts {
        push_unique(&mut refs, &part.source_rule_refs);
    }
    CompiledConstraint {
        kind: ConstraintKind::Hierarchy,
        targets: ir.parts.iter().map(|part| part.name.clone()).collect(),
        source_rule_refs: refs,
    }
}

/// `Chain` 约束（每个含 >= 2 个 `SEGMENT` 的 part 1 条）
fn chain_constraints(ir: &IrStructure) -> Vec<CompiledConstraint> {
    let mut out = Vec::new();
    for part in &ir.parts {
        let segments = ir_segments(part);
        if segments.len() >= 2 {
            let mut refs = part.source_rule_refs.clone();
            for seg in &segments {
                push_unique(&mut refs, &seg.source_rule_refs);
            }
            out.push(CompiledConstraint {
                kind: ConstraintKind::Chain,
                targets: segments.iter().map(|seg| seg.name.clone()).collect(),
                source_rule_refs: refs,
            });
        }
    }
    out
}

/// `Symmetry` 约束（每个 `role` 为 `hub` / `extremity` 的 part 1 条）
fn symmetry_constraints(ir: &IrStructure) -> Vec<CompiledConstraint> {
    let mut out = Vec::new();
    for part in &ir.parts {
        if matches!(part.role, Some(PartRole::Hub | PartRole::Extremity)) {
            let segments = ir_segments(part);
            let mut refs = part.source_rule_refs.clone();
            for seg in &segments {
                push_unique(&mut refs, &seg.source_rule_refs);
            }
            out.push(CompiledConstraint {
                kind: ConstraintKind::Symmetry,
                targets: segments.iter().map(|seg| seg.name.clone()).collect(),
                source_rule_refs: refs,
            });
        }
    }
    out
}

/// 收集规则引用并集（structure -> part -> segment -> joint，去重且保持首次出现顺序）
fn collect_rule_refs(ir: &IrStructure) -> Vec<String> {
    let mut out = ir.source_rule_refs.clone();
    for part in &ir.parts {
        push_unique(&mut out, &part.source_rule_refs);
    }
    for part in &ir.parts {
        for member in &part.members {
            if let IrMember::Segment(seg) = member {
                push_unique(&mut out, &seg.source_rule_refs);
            }
        }
    }
    for part in &ir.parts {
        for member in &part.members {
            if let IrMember::Joint(joint) = member {
                push_unique(&mut out, &joint.source_rule_refs);
            }
        }
    }
    out
}

/// 去重追加（保持首次出现顺序）
fn push_unique(target: &mut Vec<String>, refs: &[String]) {
    for r in refs {
        if !target.contains(r) {
            target.push(r.clone());
        }
    }
}

// ==================== 序列化 ====================

/// DSL 序列化器（`UAI-DD-MOD-006` 的 `DslSerializer`）
pub struct DslSerializer;

impl DslSerializer {
    /// 序列化为 DSL 文本
    ///
    /// 强制校验（CASE-060）：任一节点缺 `source_rule_refs` 时返回
    /// [`DslError::Semantic`]（[`DslSemanticErrorKind::MissingSourceRuleRefs`]），
    /// **不**产出无追溯信息的 DSL。
    ///
    /// 往返一致（CASE-056）：`serialize` -> `parse` 得到等价 AST
    /// （`source_rule_refs` 字段除外）。
    pub fn serialize(structure: &DslStructure) -> Result<String, DslError> {
        check_rule_refs_present(structure)?;
        let mut out = String::new();
        out.push_str("STRUCTURE ");
        out.push_str(&structure.name);
        push_annotations(&mut out, &structure.source_rule_refs);
        out.push_str(" {\n");
        for part in &structure.parts {
            out.push_str("    PART ");
            out.push_str(&part.name);
            push_annotations(&mut out, &part.source_rule_refs);
            out.push_str(" {\n");
            out.push_str("        role: ");
            out.push_str(part.role.as_str());
            out.push('\n');
            for seg in &part.segments {
                out.push_str("        SEGMENT ");
                out.push_str(&seg.name);
                push_annotations(&mut out, &seg.source_rule_refs);
                out.push('\n');
            }
            for joint in &part.joints {
                out.push_str("        JOINT ");
                out.push_str(joint.joint_type.as_str());
                push_annotations(&mut out, &joint.source_rule_refs);
                out.push('\n');
            }
            out.push_str("    }\n");
        }
        out.push_str("}\n");
        Ok(out)
    }
}

/// 序列化为 DSL 文本（自由函数形式）
///
/// 语义见 [`DslSerializer::serialize`]。
pub fn serialize_dsl(structure: &DslStructure) -> Result<String, DslError> {
    DslSerializer::serialize(structure)
}

/// 追加 `@` 规则引用注解
fn push_annotations(out: &mut String, refs: &[String]) {
    if refs.is_empty() {
        return;
    }
    out.push_str(" @");
    out.push_str(&refs.join(","));
}

/// CASE-060：任一节点缺 `source_rule_refs` 即拒绝序列化
fn check_rule_refs_present(structure: &DslStructure) -> Result<(), DslError> {
    if structure.source_rule_refs.is_empty() {
        return Err(semantic_error(
            DslSemanticErrorKind::MissingSourceRuleRefs,
            format!(
                "STRUCTURE '{}' has no source_rule_refs (UAI-DD-DSL-005 traceability)",
                structure.name
            ),
        ));
    }
    for part in &structure.parts {
        if part.source_rule_refs.is_empty() {
            return Err(semantic_error(
                DslSemanticErrorKind::MissingSourceRuleRefs,
                format!("PART '{}' has no source_rule_refs", part.name),
            ));
        }
        for seg in &part.segments {
            if seg.source_rule_refs.is_empty() {
                return Err(semantic_error(
                    DslSemanticErrorKind::MissingSourceRuleRefs,
                    format!("SEGMENT '{}' has no source_rule_refs", seg.name),
                ));
            }
        }
        for joint in &part.joints {
            if joint.source_rule_refs.is_empty() {
                return Err(semantic_error(
                    DslSemanticErrorKind::MissingSourceRuleRefs,
                    format!(
                        "JOINT {} of PART '{}' has no source_rule_refs",
                        joint.joint_type.as_str(),
                        part.name
                    ),
                ));
            }
        }
    }
    Ok(())
}

// ==================== 错误构造 ====================

/// 期望 `STRUCTURE` 关键字
const EXPECTED_STRUCTURE: &str = "STRUCTURE";
/// 期望的关键字集合（CASE-053）
const EXPECTED_KEYWORDS: &str = "PART|JOINT|SEGMENT|STRUCTURE";
/// 期望 `}`
const EXPECTED_BRACE: &str = "}";
/// 期望 `PART`
const EXPECTED_PART: &str = "PART";
/// 期望标识符
const EXPECTED_IDENTIFIER: &str = "identifier";
/// 期望 `role` 取值
const EXPECTED_ROLE_VALUE: &str = "hub|appendage|trunk|extremity";
/// 期望 `JOINT` 类型
const EXPECTED_JOINT_TYPE: &str = "rotational|hinge|ball|slider|fixed";

/// 构造语法错误
fn syntax_error(
    span: Span,
    kind: DslSyntaxErrorKind,
    expected: &str,
    reason: impl Into<String>,
) -> DslError {
    DslError::Syntax {
        line: span.line,
        col: span.col,
        expected: expected.to_string(),
        kind,
        reason: format!("{span}: {}", reason.into()),
    }
}

/// 构造语义错误
fn semantic_error(kind: DslSemanticErrorKind, reason: impl Into<String>) -> DslError {
    DslError::Semantic {
        kind,
        reason: reason.into(),
    }
}

// ==================== 公开入口 ====================

/// 解析 DSL 文本（**语法层** + AST 投影）
///
/// 语义错误不在此处判定（`UAI-DD-DSL-006` 要求语义校验独立于编译执行），
/// 请使用 [`DslValidator::validate`] 或 [`compile_dsl`]。
///
/// 例外：`role` 必填（CASE-055）与 `STRUCTURE` 至少一个 `PART`（S2）在 AST 投影阶段
/// 才能表达，故分别以语义错误 `MissingPartRole` 与语法错误 `EmptyStructure` 返回。
pub fn parse_dsl(text: &str) -> Result<DslStructure, DslError> {
    let ir = parse_ir(text)?;
    project(&ir)
}

/// 编译 DSL 文本 -> [`CompiledRig`]
///
/// 流水线：语法解析 -> [`DslValidator`] 语义校验 -> 编译。任一阶段失败都**不产出**部分 rig。
pub fn compile_dsl(text: &str) -> Result<CompiledRig, DslError> {
    let ir = parse_ir(text)?;
    DslValidator::validate_ir(&ir)?;
    compile_structure(&ir)
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与 [`test_dsl_module_status_marker`]
/// 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: Structural DSL 编译已实装 (FUNC-006)";

#[cfg(test)]
mod tests {
    use super::*;

    /// 合法 DSL（覆盖 role / 段 / 关节 / `@` 注解 / 注释）
    const VALID_DSL: &str = r"
        // 整体结构：躯干 + 附肢 + 头部 + 手部
        STRUCTURE main @bottleneck {
            /* 躯干：两段一铰 */
            PART trunk @chain,bottleneck {
                role: trunk
                SEGMENT spine0 @chain
                SEGMENT spine1 @chain
                JOINT hinge @bottleneck
            }
            PART arm @chain {
                role: appendage
                SEGMENT upperarm @chain
                JOINT ball @chain
            }
            PART head @chain {
                role: hub
                SEGMENT skull @chain
            }
            PART hand @chain {
                role: extremity
                SEGMENT palm @chain
            }
        }
    ";

    /// 夹具文件目录（相对 **仓库根**，夹具由仓库主控维护）
    const FIXTURE_DIR: &str = "tests/fixtures/dsl";

    /// 读取夹具文件
    ///
    /// 夹具位于**仓库根**的 `tests/fixtures/dsl/`（与 `tests/fixtures/cube.obj` 同级），
    /// 而本 crate 的 `CARGO_MANIFEST_DIR` 是 `uai-core/` ⇒ 需回退一级。
    ///
    /// **夹具缺失即测试失败**，不做内联文本回退：
    /// 静默回退会让"夹具被删 / 改名 / 内容与代码脱节"这件事**测不出来** ——
    /// 测试继续用内联副本跑绿，而夹具本身已成死物。
    fn fixture(name: &str) -> String {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let candidates = [
            manifest.join(FIXTURE_DIR).join(name),
            manifest.join("..").join(FIXTURE_DIR).join(name),
        ];
        for path in &candidates {
            if let Ok(text) = std::fs::read_to_string(path) {
                return text;
            }
        }
        panic!(
            "DSL fixture '{name}' not found; looked in: {}",
            candidates
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// 取错误原因（测试辅助）
    fn err_reason(err: &DslError) -> String {
        match err {
            DslError::Syntax { reason, .. } | DslError::Semantic { reason, .. } => reason.clone(),
        }
    }

    /// 断言实现了 `std::error::Error`（测试辅助）
    fn assert_error<E: std::error::Error>(_: &E) {}

    /// 去掉全部 `source_rule_refs`（用于 AST 等价比较，CASE-056）
    fn without_refs(structure: &DslStructure) -> DslStructure {
        DslStructure {
            name: structure.name.clone(),
            parts: structure
                .parts
                .iter()
                .map(|part| DslPart {
                    name: part.name.clone(),
                    role: part.role,
                    segments: part
                        .segments
                        .iter()
                        .map(|seg| DslSegment {
                            name: seg.name.clone(),
                            source_rule_refs: Vec::new(),
                        })
                        .collect(),
                    joints: part
                        .joints
                        .iter()
                        .map(|joint| DslJoint {
                            joint_type: joint.joint_type,
                            source_rule_refs: Vec::new(),
                        })
                        .collect(),
                    source_rule_refs: Vec::new(),
                })
                .collect(),
            source_rule_refs: Vec::new(),
        }
    }

    #[test]
    fn test_dsl_parse_valid_structure() {
        let structure = parse_dsl(VALID_DSL).expect("valid DSL must parse");
        assert_eq!(structure.name, "main");
        assert_eq!(structure.parts.len(), 4);

        let trunk = &structure.parts[0];
        assert_eq!(trunk.name, "trunk");
        assert_eq!(trunk.role, PartRole::Trunk);
        assert_eq!(trunk.segments.len(), 2);
        assert_eq!(trunk.segments[0].name, "spine0");
        assert_eq!(trunk.joints.len(), 1);
        assert_eq!(trunk.joints[0].joint_type, JointType::Hinge);

        assert_eq!(structure.parts[1].role, PartRole::Appendage);
        assert_eq!(structure.parts[2].role, PartRole::Hub);
        assert_eq!(structure.parts[3].role, PartRole::Extremity);
    }

    #[test]
    fn test_dsl_source_rule_refs_kept_at_every_level() {
        let structure = parse_dsl(VALID_DSL).expect("valid DSL must parse");
        // 结构级
        assert_eq!(structure.source_rule_refs, vec!["bottleneck".to_string()]);
        // part 级
        assert_eq!(
            structure.parts[0].source_rule_refs,
            vec!["chain".to_string(), "bottleneck".to_string()]
        );
        // segment 级
        assert_eq!(
            structure.parts[0].segments[0].source_rule_refs,
            vec!["chain".to_string()]
        );
        // joint 级
        assert_eq!(
            structure.parts[0].joints[0].source_rule_refs,
            vec!["bottleneck".to_string()]
        );
    }

    #[test]
    fn test_dsl_syntax_errors_report_code_6001() {
        // S1-a: 未知关键字
        let err = parse_dsl("STRUCTURE s { FOOBAR x }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        assert!(err.is_syntax());
        assert_eq!(
            err,
            DslError::Syntax {
                line: 1,
                col: 15,
                expected: EXPECTED_KEYWORDS.to_string(),
                kind: DslSyntaxErrorKind::InvalidKeyword,
                reason: err_reason(&err),
            }
        );

        // S1-b: 缺少 `}`
        let err = parse_dsl("STRUCTURE s { PART p { SEGMENT a ").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        match &err {
            DslError::Syntax { kind, expected, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::MissingBrace);
                assert_eq!(expected, EXPECTED_BRACE);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }

        // S1-c: 非法 role 取值
        let err = parse_dsl("STRUCTURE s { PART p { role: wing } }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        match &err {
            DslError::Syntax { kind, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::InvalidRoleValue);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }

        // S1-d: 非法 identifier（数字开头）
        let err = parse_dsl("STRUCTURE s { PART 1p { SEGMENT a } }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        match &err {
            DslError::Syntax { kind, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::InvalidIdentifier);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_empty_structure_is_syntax_error() {
        // S2: EBNF 要求 part+
        let err = parse_dsl("STRUCTURE s { }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        match &err {
            DslError::Syntax { kind, expected, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::EmptyStructure);
                assert_eq!(expected, EXPECTED_PART);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_semantic_errors_report_code_6002() {
        // V1: PART 内 0 个 SEGMENT
        let err = DslValidator::validate("STRUCTURE s { PART p { role: hub } }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::PartWithoutSegment);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }

        // V2: JOINT 之前该 PART 内无 SEGMENT
        let err =
            DslValidator::validate("STRUCTURE s { PART p { role: hub JOINT hinge SEGMENT seg0 } }")
                .unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::JointWithoutSegment);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }

        // V3: PART 名重复
        let err = DslValidator::validate(
            "STRUCTURE s { PART p { role: hub SEGMENT a } PART p { role: hub SEGMENT b } }",
        )
        .unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::DuplicatePartName);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }

        // V4: 同一 PART 内 SEGMENT 名重复
        let err =
            DslValidator::validate("STRUCTURE s { PART p { role: hub SEGMENT a SEGMENT a } }")
                .unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::DuplicateSegmentName);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_syntax_and_semantic_codes_are_distinct() {
        let syntax = parse_dsl("STRUCTURE s { FOOBAR x }").unwrap_err();
        let semantic = DslValidator::validate("STRUCTURE s { PART p { role: hub } }").unwrap_err();
        assert_ne!(syntax.code(), semantic.code());
        assert_eq!(syntax.code(), "UAI-E-6001");
        assert_eq!(semantic.code(), "UAI-E-6002");
        assert!(syntax.is_syntax() && !syntax.is_semantic());
        assert!(semantic.is_semantic() && !semantic.is_syntax());
    }

    #[test]
    fn test_dsl_role_is_mandatory_missing_role_is_semantic_error() {
        // CASE-055: PART 缺 role -> 语义错误（**不是**语法错误）
        let text = "STRUCTURE s { PART p { SEGMENT seg0 } }";
        let err = DslValidator::validate(text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());
        assert!(!err.is_syntax());
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::MissingPartRole);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
        // 编译入口同样拒绝
        assert_eq!(compile_dsl(text).unwrap_err().code(), "UAI-E-6002");
        // 有 role 时通过
        let ok = DslValidator::validate("STRUCTURE s { PART p { role: hub SEGMENT seg0 } }");
        assert!(ok.is_ok());
    }

    #[test]
    fn test_dsl_orphan_top_level_joint_is_semantic_error() {
        // CASE-054: 顶层 JOINT 无 PART 容器 -> 语义错误（**不是**语法错误）
        let text = "STRUCTURE s { JOINT hinge PART p { role: hub SEGMENT seg0 } }";
        let err = DslValidator::validate(text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());
        assert!(!err.is_syntax());
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::OrphanJoint);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
        // 编译入口同样拒绝
        assert_eq!(compile_dsl(text).unwrap_err().code(), "UAI-E-6002");
        // JOINT 放进 PART 容器后即合法
        let ok =
            DslValidator::validate("STRUCTURE s { PART p { role: hub SEGMENT seg0 JOINT hinge } }");
        assert!(ok.is_ok());
    }

    #[test]
    fn test_dsl_all_five_joint_types_parse_and_validate() {
        // CASE-057: 5 种 joint_type 全部可解析并通过校验
        for (literal, expected) in [
            ("rotational", JointType::Rotational),
            ("hinge", JointType::Hinge),
            ("ball", JointType::Ball),
            ("slider", JointType::Slider),
            ("fixed", JointType::Fixed),
        ] {
            let text =
                format!("STRUCTURE s {{ PART p {{ role: hub SEGMENT seg0 JOINT {literal} }} }}");
            let structure =
                DslValidator::validate(&text).unwrap_or_else(|e| panic!("{literal}: {e:?}"));
            assert_eq!(structure.parts[0].joints[0].joint_type, expected);
        }
    }

    #[test]
    fn test_dsl_validator_does_not_resolve_references() {
        // CASE-058: 语法与语义均合法、但引用了不存在的规则/对象 -> 校验通过
        let text = "STRUCTURE s @no_such_rule { PART p @no_such_rule { role: hub SEGMENT seg0 @no_such_rule JOINT hinge @no_such_rule } }";
        let structure = DslValidator::validate(text).expect("references are not resolved");
        assert_eq!(structure.parts[0].segments[0].name, "seg0");
        assert_eq!(structure.parts[0].joints[0].joint_type, JointType::Hinge);
    }

    #[test]
    fn test_dsl_compile_constraints_follow_spec() {
        let rig = compile_dsl(VALID_DSL).expect("valid DSL must compile");

        // Hierarchy x 1：targets = 全部 part 名（声明顺序）
        let hierarchy: Vec<&CompiledConstraint> = rig
            .constraints
            .iter()
            .filter(|c| c.kind == ConstraintKind::Hierarchy)
            .collect();
        assert_eq!(hierarchy.len(), 1);
        assert_eq!(
            hierarchy[0].targets,
            vec![
                "trunk".to_string(),
                "arm".to_string(),
                "head".to_string(),
                "hand".to_string()
            ]
        );

        // Chain x 每个含 >= 2 个 SEGMENT 的 part（此处仅 trunk）
        let chain: Vec<&CompiledConstraint> = rig
            .constraints
            .iter()
            .filter(|c| c.kind == ConstraintKind::Chain)
            .collect();
        assert_eq!(chain.len(), 1);
        assert_eq!(
            chain[0].targets,
            vec!["spine0".to_string(), "spine1".to_string()]
        );

        // Symmetry x 每个 role 为 hub / extremity 的 part（head 与 hand）
        let symmetry: Vec<&CompiledConstraint> = rig
            .constraints
            .iter()
            .filter(|c| c.kind == ConstraintKind::Symmetry)
            .collect();
        assert_eq!(symmetry.len(), 2);
        assert_eq!(symmetry[0].targets, vec!["skull".to_string()]);
        assert_eq!(symmetry[1].targets, vec!["palm".to_string()]);
    }

    #[test]
    fn test_dsl_compile_skinning_regions_are_part_names() {
        let rig = compile_dsl(VALID_DSL).expect("valid DSL must compile");
        assert_eq!(
            rig.skinning_regions,
            vec![
                "trunk".to_string(),
                "arm".to_string(),
                "head".to_string(),
                "hand".to_string()
            ]
        );
    }

    #[test]
    fn test_dsl_compile_joint_naming_and_segment_anchor() {
        let rig = compile_dsl(VALID_DSL).expect("valid DSL must compile");
        assert_eq!(rig.joints.len(), 2);

        // 关节名 = <part>.<joint_index>；锚定段 = 该 JOINT 之前最近的 SEGMENT
        assert_eq!(rig.joints[0].name, "trunk.0");
        assert_eq!(rig.joints[0].part, "trunk");
        assert_eq!(rig.joints[0].joint_type, JointType::Hinge);
        assert_eq!(rig.joints[0].segment, Some("spine1".to_string()));

        assert_eq!(rig.joints[1].name, "arm.0");
        assert_eq!(rig.joints[1].joint_type, JointType::Ball);
        assert_eq!(rig.joints[1].segment, Some("upperarm".to_string()));

        // 段的所属部件
        assert_eq!(rig.parts[0].segments[0].name, "spine0");
        assert_eq!(rig.parts[0].segments[0].part, "trunk");
        assert_eq!(rig.parts[3].segments[0].part, "hand");
    }

    #[test]
    fn test_dsl_parse_and_compile_are_deterministic() {
        let first = parse_dsl(VALID_DSL).expect("parse");
        let second = parse_dsl(VALID_DSL).expect("parse");
        assert_eq!(first, second);

        let rig_a = compile_dsl(VALID_DSL).expect("compile");
        let rig_b = compile_dsl(VALID_DSL).expect("compile");
        assert_eq!(rig_a, rig_b);
    }

    #[test]
    fn test_dsl_comments_are_skipped() {
        let text = r"
            // 行注释
            STRUCTURE s { /* 块注释 */
                PART p { // 段注释
                    role: hub
                    SEGMENT a /* 行内块注释 */
                }
            }
        ";
        let structure = parse_dsl(text).expect("comments must be skipped");
        assert_eq!(structure.name, "s");
        assert_eq!(structure.parts.len(), 1);
        assert_eq!(structure.parts[0].segments.len(), 1);
        assert_eq!(structure.parts[0].segments[0].name, "a");
    }

    #[test]
    fn test_dsl_validator_has_teeth_orphan_joint_is_rejected() {
        // 该文本的 JOINT 之前没有 SEGMENT（违反 V2），但**语法**完全合法。
        let text = "STRUCTURE s { PART p { role: hub JOINT hinge SEGMENT seg0 } }";

        // (1) 语法层放行：仅凭语法检查发现不了「孤悬关节」。
        let parsed = parse_dsl(text).expect("syntax layer must accept");
        assert_eq!(parsed.parts.len(), 1);
        assert_eq!(parsed.parts[0].joints.len(), 1);

        // (2) 没有语义校验就会放过非法结构：直接编译会产出「关节无锚点」的非法 rig。
        let ir = parse_ir(text).expect("parse");
        let unchecked = build_rig(&ir);
        assert_eq!(unchecked.joints.len(), 1);
        assert!(
            unchecked.joints[0].segment.is_none(),
            "无校验编译必须暴露非法的无锚点关节"
        );

        // (3) 语义层拦截，且用的是语义错误码。
        let err = DslValidator::validate(text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());

        // (4) 编译入口同样拒绝，不产出部分 rig。
        assert_eq!(compile_dsl(text).unwrap_err().code(), "UAI-E-6002");
    }

    #[test]
    fn test_dsl_compile_source_rule_refs_deduplicated_union() {
        let rig = compile_dsl(VALID_DSL).expect("valid DSL must compile");
        // structure(bottleneck) -> part(chain) -> segment(chain) -> joint(bottleneck)
        assert_eq!(
            rig.source_rule_refs,
            vec!["bottleneck".to_string(), "chain".to_string()]
        );
        // 约束上的引用：Chain 约束 = part + segment 的并集
        let chain = rig
            .constraints
            .iter()
            .find(|c| c.kind == ConstraintKind::Chain)
            .expect("chain constraint");
        assert_eq!(
            chain.source_rule_refs,
            vec!["chain".to_string(), "bottleneck".to_string()]
        );
    }

    #[test]
    fn test_dsl_error_display_and_error_trait() {
        let syntax = DslError::Syntax {
            line: 3,
            col: 5,
            expected: EXPECTED_BRACE.to_string(),
            kind: DslSyntaxErrorKind::MissingBrace,
            reason: "boom".to_string(),
        };
        assert!(syntax
            .to_string()
            .starts_with("[UAI-E-6001] DSL syntax error"));
        assert_eq!(syntax.code(), "UAI-E-6001");
        let semantic = DslError::Semantic {
            kind: DslSemanticErrorKind::OrphanJoint,
            reason: "bang".to_string(),
        };
        assert_eq!(
            semantic.to_string(),
            "[UAI-E-6002] DSL semantic error: bang"
        );
        assert_error(&syntax);
    }

    #[test]
    fn test_dsl_structure_serde_round_trip() {
        let structure = parse_dsl(VALID_DSL).expect("valid DSL must parse");
        let json = serde_json::to_string(&structure).expect("serialize");
        let back: DslStructure = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(structure, back);
    }

    #[test]
    fn test_dsl_serializer_round_trip_is_stable() {
        // CASE-056: serialize -> parse -> compare（source_rule_refs 除外）
        let structure = parse_dsl(VALID_DSL).expect("valid DSL must parse");
        let text = serialize_dsl(&structure).expect("serialize");
        let back = parse_dsl(&text).expect("re-parse serialized DSL");
        assert_eq!(without_refs(&structure), without_refs(&back));
        // 再序列化一次必须得到同样的文本（稳定）
        let again = serialize_dsl(&back).expect("serialize again");
        assert_eq!(text, again);
    }

    #[test]
    fn test_dsl_serializer_refuses_missing_source_rule_refs() {
        // CASE-060: 缺 source_rule_refs 的节点不得被静默序列化
        let mut structure = parse_dsl(VALID_DSL).expect("valid DSL must parse");
        structure.parts[0].segments[0].source_rule_refs.clear();
        let err = serialize_dsl(&structure).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::MissingSourceRuleRefs);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_fixture_valid_simple_is_accepted() {
        let text = fixture("valid_simple.dsl");
        let structure = DslValidator::validate(&text).expect("fixture must validate");
        // 断言**内容**，不只是"非空"（独立审核 W6：只断言 `!is_empty()` 放行一切）
        assert_eq!(
            structure.parts.len(),
            1,
            "fixture declares exactly one PART"
        );
        let part = &structure.parts[0];
        assert_eq!(part.name, "body");
        assert_eq!(part.role, PartRole::Trunk);
        assert_eq!(part.segments.len(), 1);
        assert_eq!(part.segments[0].name, "seg0");
        assert_eq!(part.joints.len(), 1);
        assert_eq!(part.joints[0].joint_type, JointType::Hinge);
        // 夹具里的 `@` 规则引用必须**保留**（可追溯性）
        assert_eq!(structure.source_rule_refs, vec!["rule-sample".to_string()]);
        assert_eq!(part.source_rule_refs, vec!["rule-bottleneck".to_string()]);
    }

    #[test]
    fn test_dsl_fixture_syntax_missing_brace_is_syntax_error() {
        let text = fixture("syntax_missing_brace.dsl");
        let err = DslValidator::validate(&text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        assert!(err.is_syntax());
        match &err {
            DslError::Syntax { kind, expected, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::MissingBrace);
                assert_eq!(expected, EXPECTED_BRACE);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_fixture_syntax_invalid_keyword_is_syntax_error() {
        let text = fixture("syntax_invalid_keyword.dsl");
        let err = DslValidator::validate(&text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        assert!(err.is_syntax());
        match &err {
            DslError::Syntax { kind, expected, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::InvalidKeyword);
                assert_eq!(expected, EXPECTED_KEYWORDS);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_fixture_semantic_orphan_joint_is_semantic_error() {
        let text = fixture("semantic_orphan_joint.dsl");
        let err = DslValidator::validate(&text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::OrphanJoint);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_fixture_semantic_part_no_role_is_semantic_error() {
        let text = fixture("semantic_part_no_role.dsl");
        let err = DslValidator::validate(&text).unwrap_err();
        assert_eq!(err.code(), "UAI-E-6002");
        assert!(err.is_semantic());
        match &err {
            DslError::Semantic { kind, .. } => {
                assert_eq!(*kind, DslSemanticErrorKind::MissingPartRole);
            }
            other @ DslError::Syntax { .. } => {
                panic!("expected semantic error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_rule_ref_ids_allow_hyphens() {
        // 规则 ID 是**不透明**的追溯标记：允许 `-`（如 LLM 降级路径产出的 `rule-fallback`）
        let text = "STRUCTURE s @rule-fallback { PART p @rule-fallback { role: hub SEGMENT seg0 @rule-fallback JOINT hinge @rule-fallback } }";
        let structure = DslValidator::validate(text).expect("rule refs may contain hyphens");
        assert_eq!(
            structure.source_rule_refs,
            vec!["rule-fallback".to_string()]
        );
        assert_eq!(
            structure.parts[0].source_rule_refs,
            vec!["rule-fallback".to_string()]
        );
        assert_eq!(
            structure.parts[0].segments[0].source_rule_refs,
            vec!["rule-fallback".to_string()]
        );
        assert_eq!(
            structure.parts[0].joints[0].source_rule_refs,
            vec!["rule-fallback".to_string()]
        );
        // 结构性名称仍必须匹配 identifier 规则
        let err = parse_dsl("STRUCTURE s { PART part-0 { role: hub SEGMENT seg0 } }").unwrap_err();
        assert_eq!(err.code(), "UAI-E-6001");
        match &err {
            DslError::Syntax { kind, .. } => {
                assert_eq!(*kind, DslSyntaxErrorKind::InvalidIdentifier);
            }
            other @ DslError::Semantic { .. } => {
                panic!("expected syntax error, got {other:?}")
            }
        }
    }

    #[test]
    fn test_dsl_module_status_marker() {
        assert!(
            crate::dsl::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::dsl::MODULE_STATUS
        );
    }
}
