#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
IPA 共通フレーム2013 (SLCP-JCF2013) 标准化模块。

为 UAI 项目 9 份设计文档提供统一的 IPA 合规模板与术语规范。
所有生成脚本 (gen_*.py) 与拆分/索引脚本 (split_docs.py, generate_index.py)
均引用本模块, 避免硬编码不一致。

依据: 独立行政法人 信息处理推进机构 (IPA) 共通フレーム2013 (SLCP-JCF2013)
      主要参考过程: 企画/要件定义/系统方式设计/软件方式设计/软件详细设计/
                    単体测试/结合测试/系统测试/开发/导入/运用

本模块不包含任何具体文档内容, 只定义:
  - 文档头部 (改订履历/承認/参照/用語/读者) 模板
  - 各文档类型的标准章节顺序 (要件定义书/基本设计书/详细设计书/...)
  - 标准章节标题 (中文化, 但参考 IPA 章节)
  - 文档身份信息 (Process/成果物类型/前缀)
"""

from typing import Dict, List, Optional


# ============================================================
# IPA 文档身份 (Document Identity)
# ============================================================
# 每个文档类型对应一个 IPA 过程, 用于头部元信息
DOC_IDENTITIES: Dict[str, Dict[str, str]] = {
    "UAI-REQ-001": {
        "process_jp": "要件定义プロセス",
        "process_zh": "要件定义过程",
        "deliverable_jp": "要件定义书",
        "deliverable_zh": "要件定义书",
        "ipa_chapter_range": "要件定义プロセス 4.2",
        "purpose": "定义系统正式要件边界, 提供完整、可追踪、可验收的要件基线。",
        "audience": "要件负责人、架构师、AI 研究人员、Pipeline 工程师、评审委员会",
    },
    "UAI-BD-001": {
        "process_jp": "システム方式设计プロセス / ソフトウェア方式设计プロセス",
        "process_zh": "系统方式设计过程 / 软件方式设计过程",
        "deliverable_jp": "システム方式设计书 / ソフトウェア方式设计书",
        "deliverable_zh": "系统方式设计书 / 软件方式设计书",
        "ipa_chapter_range": "システム方式设计 4.3 / ソフトウェア方式设计 4.4",
        "purpose": "基于要件定义书, 将系统要件转化为系统构成、模块划分、数据概念模型、外部接口契约、核心处理流程、非功能设计方针。",
        "audience": "架构师、Rust/AI 工程师、Pipeline 工程师、评审委员会",
    },
    "UAI-DD-001": {
        "process_jp": "ソフトウェア详细设计プロセス",
        "process_zh": "软件详细设计过程",
        "deliverable_jp": "ソフトウェア详细设计书",
        "deliverable_zh": "软件详细设计书",
        "ipa_chapter_range": "ソフトウェア详细设计 4.5",
        "purpose": "将基本设计的 13 个逻辑模块展开为内部构造、字段级数据结构、字段级接口契约、处理时序、算法方针、错误码体系。",
        "audience": "Rust/AI 实装工程师、QA/测试设计人员、Code Review 负责人",
    },
    "UAI-POC-001": {
        "process_jp": "開発プロセス",
        "process_zh": "开发过程",
        "deliverable_jp": "開発計画書 (PoC)",
        "deliverable_zh": "开发计划书 (PoC)",
        "ipa_chapter_range": "開発プロセス 4.6",
        "purpose": "定义 PoC 最小闭环的开发范围、任务分解、里程碑、退出准则, 作为 PoC 阶段的执行依据。",
        "audience": "项目负责人、技术负责人、QA、开发工程师",
    },
    "UAI-DEPLOY-001": {
        "process_jp": "導入プロセス / 運用プロセス",
        "process_zh": "导入过程 / 运用过程",
        "deliverable_jp": "導入・運用设计书",
        "deliverable_zh": "导入·运用设计书",
        "ipa_chapter_range": "導入 4.9 / 運用 4.10",
        "purpose": "定义 PoC/MVP 阶段的运行环境、进程拓扑、配置管理、构建发布、监控运维方针。",
        "audience": "平台/基础设施工程师、运维工程师、技术负责人",
    },
    "UAI-MOCK-001": {
        "process_jp": "テストプロセス (結合テスト / システムテスト 補助)",
        "process_zh": "测试过程 (集成测试/系统测试辅助)",
        "deliverable_jp": "結合テスト用 Mock プロジェクト设计书",
        "deliverable_zh": "集成测试用 Mock 项目设计书",
        "ipa_chapter_range": "テストプロセス 4.7 / 4.8 (特例: 受限于范围的配套项目)",
        "purpose": "为 PoC 最小闭环提供 Mock Provider、测试资产集与集成测试规格的完整设计。",
        "audience": "Rust 工程师、QA、架构师",
    },
    "UAI-UT-001": {
        "process_jp": "単体テストプロセス",
        "process_zh": "单体测试过程",
        "deliverable_jp": "単体テスト设计书",
        "deliverable_zh": "单体测试设计书",
        "ipa_chapter_range": "単体テスト 4.7",
        "purpose": "为各模块及 V1+ 扩展层定义单体测试设计基线: 测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。",
        "audience": "Rust Core 工程师、QA、架构师、CI 平台维护者",
    },
    "UAI-IT-001": {
        "process_jp": "結合テストプロセス",
        "process_zh": "结合测试过程",
        "deliverable_jp": "結合テスト设计书",
        "deliverable_zh": "结合测试设计书",
        "ipa_chapter_range": "結合テスト 4.7",
        "purpose": "为模块间接口契约、跨模块数据流、Provider 集成、知识库集成、错误传播、端到端链路定义集成测试设计基线。",
        "audience": "Rust Core 工程师、架构师、QA",
    },
    "UAI-ST-001": {
        "process_jp": "システムテストプロセス",
        "process_zh": "系统测试过程",
        "deliverable_jp": "システムテスト设计书",
        "deliverable_zh": "系统测试设计书",
        "ipa_chapter_range": "システムテスト 4.8",
        "purpose": "为端到端业务场景、验收标准、非功能需求、V1+ 扩展定义系统级测试设计基线。",
        "audience": "QA 工程师、性能工程师、安全工程师、技术负责人、业务方",
    },
    "UAI-TECH-001": {
        "process_jp": "システム方式设计プロセス (技術選定补充)",
        "process_zh": "系统方式设计过程 (技术选定补充)",
        "deliverable_jp": "技術選定书",
        "deliverable_zh": "技术选型书",
        "ipa_chapter_range": "システム方式设计 4.3 (技术选定补充: 语言/运行时/中间件/库/CI)",
        "purpose": "为 UAI 项目补充独立的、可执行的技术选型基线: 核心语言、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档、依赖治理。",
        "audience": "技术负责人、架构师、Rust Core 工程师、平台/基础设施工程师、QA",
    },
}


# ============================================================
# 标准章节结构 (Standard Section Structures)
# ============================================================
# 每个文档类型对应一个章节顺序表, 用于生成器和拆分器对齐
# 字段: key(数字或附录) / title(章节标题) / required(是否必备)

SECTION_STRUCTURES: Dict[str, List[Dict[str, str]]] = {
    "UAI-REQ-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "项目背景·现状分析", "required": "true"},
        {"key": "6", "title": "项目目标与非目标", "required": "true"},
        {"key": "7", "title": "利益相关方", "required": "true"},
        {"key": "8", "title": "用户场景与用例", "required": "true"},
        {"key": "9", "title": "系统边界", "required": "true"},
        {"key": "10", "title": "输入·输出范围", "required": "true"},
        {"key": "11", "title": "功能要件", "required": "true"},
        {"key": "12", "title": "非功能要件", "required": "true"},
        {"key": "13", "title": "数据要件", "required": "true"},
        {"key": "14", "title": "接口要件", "required": "true"},
        {"key": "15", "title": "错误处理要件", "required": "true"},
        {"key": "16", "title": "验收标准", "required": "true"},
        {"key": "17", "title": "KPI", "required": "true"},
        {"key": "18", "title": "MVP 范围", "required": "true"},
        {"key": "19", "title": "风险登记", "required": "true"},
        {"key": "20", "title": "开放问题", "required": "true"},
        {"key": "21", "title": "前提与假设", "required": "true"},
        {"key": "22", "title": "未来扩展方向", "required": "true"},
        {"key": "附录A", "title": "输入·输出范围分级", "required": "true"},
        {"key": "23", "title": "要件追踪矩阵", "required": "true"},
        {"key": "24", "title": "要件成熟度自评", "required": "true"},
    ],
    "UAI-BD-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "系统概要", "required": "true"},
        {"key": "6", "title": "系统构成设计", "required": "true"},
        {"key": "7", "title": "机能设计", "required": "true"},
        {"key": "8", "title": "数据设计 (概念模型)", "required": "true"},
        {"key": "9", "title": "外部接口设计", "required": "true"},
        {"key": "10", "title": "处理流程设计", "required": "true"},
        {"key": "11", "title": "非功能设计", "required": "true"},
        {"key": "12", "title": "Rust 技术约束落实设计", "required": "true"},
        {"key": "13", "title": "Structural DSL 设计方针", "required": "true"},
        {"key": "14", "title": "错误处理设计", "required": "true"},
        {"key": "15", "title": "移行设计方针", "required": "true"},
        {"key": "16", "title": "测试方针", "required": "true"},
        {"key": "17", "title": "风险与设计层应对", "required": "true"},
        {"key": "18", "title": "用语表", "required": "true"},
        {"key": "19", "title": "需求·设计追踪矩阵", "required": "true"},
        {"key": "20", "title": "自评", "required": "true"},
    ],
    "UAI-DD-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "模块内部设计", "required": "true"},
        {"key": "6", "title": "数据详细设计 (字段级)", "required": "true"},
        {"key": "7", "title": "数据关系详细设计", "required": "true"},
        {"key": "8", "title": "处理时序详细设计", "required": "true"},
        {"key": "9", "title": "Structural DSL 详细语法设计", "required": "true"},
        {"key": "10", "title": "关键算法设计方针", "required": "true"},
        {"key": "11", "title": "接口详细设计 (字段级)", "required": "true"},
        {"key": "12", "title": "错误码体系", "required": "true"},
        {"key": "13", "title": "非功能详细设计", "required": "true"},
        {"key": "14", "title": "DCC 通用集成设计 (预留扩展)", "required": "true"},
        {"key": "15", "title": "三级追踪矩阵", "required": "true"},
        {"key": "16", "title": "自评与三级文档交叉审核", "required": "true"},
    ],
    "UAI-POC-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "开发体制", "required": "true"},
        {"key": "6", "title": "最小闭环范围定义", "required": "true"},
        {"key": "7", "title": "工作分解结构 (WBS)", "required": "true"},
        {"key": "8", "title": "里程碑", "required": "true"},
        {"key": "9", "title": "退出准则 (完了基准)", "required": "true"},
        {"key": "10", "title": "团队与资源假设", "required": "true"},
        {"key": "11", "title": "后续路线", "required": "true"},
        {"key": "12", "title": "风险登记", "required": "true"},
        {"key": "13", "title": "自评", "required": "true"},
    ],
    "UAI-DEPLOY-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "导入环境", "required": "true"},
        {"key": "6", "title": "进程拓扑设计", "required": "true"},
        {"key": "7", "title": "构建与发布流程", "required": "true"},
        {"key": "8", "title": "配置管理", "required": "true"},
        {"key": "9", "title": "监控与运维方针", "required": "true"},
        {"key": "10", "title": "V1+ 方向性预留", "required": "true"},
        {"key": "11", "title": "自评", "required": "true"},
    ],
    "UAI-MOCK-001": [
        {"key": "0", "title": "文档管理信息 (含定位说明)", "required": "true"},
        {"key": "PartA", "title": "Part A. 需求 (受限于范围的配套项目)", "required": "true"},
        {"key": "PartB", "title": "Part B. 基本设计", "required": "true"},
        {"key": "PartC", "title": "Part C. 详细设计", "required": "true"},
        {"key": "1", "title": "用语定义", "required": "true"},
        {"key": "2", "title": "前提条件·制约条件", "required": "true"},
        {"key": "自审", "title": "自评", "required": "true"},
    ],
    "UAI-UT-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "测试策略", "required": "true"},
        {"key": "6", "title": "测试对象", "required": "true"},
        {"key": "7", "title": "测试技法", "required": "true"},
        {"key": "8", "title": "测试环境", "required": "true"},
        {"key": "9", "title": "测试数据", "required": "true"},
        {"key": "10", "title": "测试用例 (模块单体)", "required": "true"},
        {"key": "11", "title": "V1+ 扩展测试用例", "required": "true"},
        {"key": "12", "title": "完了基准 (Acceptance Criteria)", "required": "true"},
        {"key": "13", "title": "CI/CD 集成", "required": "true"},
        {"key": "14", "title": "需求追踪矩阵", "required": "true"},
        {"key": "15", "title": "自评", "required": "true"},
    ],
    "UAI-IT-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "测试策略 (结合)", "required": "true"},
        {"key": "6", "title": "结合对象与集成点", "required": "true"},
        {"key": "7", "title": "测试技法", "required": "true"},
        {"key": "8", "title": "测试环境", "required": "true"},
        {"key": "9", "title": "测试数据", "required": "true"},
        {"key": "10", "title": "测试用例 (按集成点)", "required": "true"},
        {"key": "11", "title": "错误传播专题", "required": "true"},
        {"key": "12", "title": "完了基准", "required": "true"},
        {"key": "13", "title": "CI/CD 集成", "required": "true"},
        {"key": "14", "title": "需求追踪矩阵", "required": "true"},
        {"key": "15", "title": "自评", "required": "true"},
    ],
    "UAI-ST-001": [
        {"key": "0", "title": "文档管理信息", "required": "true"},
        {"key": "1", "title": "目的", "required": "true"},
        {"key": "2", "title": "对象范围", "required": "true"},
        {"key": "3", "title": "用语定义", "required": "true"},
        {"key": "4", "title": "前提条件·制约条件", "required": "true"},
        {"key": "5", "title": "测试策略 (系统)", "required": "true"},
        {"key": "6", "title": "业务场景 (业务シナリオ)", "required": "true"},
        {"key": "7", "title": "验收测试 (受け入れテスト / AC-01~08)", "required": "true"},
        {"key": "8", "title": "非功能要件测试 (性能/安全/兼容性/可用性)", "required": "true"},
        {"key": "9", "title": "降级路径 E2E", "required": "true"},
        {"key": "10", "title": "测试环境", "required": "true"},
        {"key": "11", "title": "测试数据", "required": "true"},
        {"key": "12", "title": "完了基准 (含 KPI)", "required": "true"},
        {"key": "13", "title": "CI/CD 集成", "required": "true"},
        {"key": "14", "title": "需求追踪矩阵 (按场景/需求/KPI)", "required": "true"},
        {"key": "15", "title": "自评", "required": "true"},
    ],
}


# ============================================================
# 文档管理信息模板 (Standard §0 Header)
# ============================================================
def render_doc_header(doc_id: str, version: str, status: str, date: str) -> str:
    """生成文档头部 (H1 标题 + 元信息行 + IPA 文档身份)"""
    info = DOC_IDENTITIES[doc_id]
    return f"""# {info['deliverable_zh']}

> **文档 ID**: `{doc_id}` &nbsp;|&nbsp; **版本**: {version}  
> **文档状态**: {status}  
> **作成日**: {date}

**适用 IPA 过程**: {info['process_zh']} ({info['process_jp']})  
**IPA 章节范围**: {info['ipa_chapter_range']}  
**成果物类型**: {info['deliverable_zh']} ({info['deliverable_jp']})

**本文档目的**: {info['purpose']}

**适用读者**: {info['audience']}

---

"""


def render_section_zero(doc_id: str, version: str, upstream_docs: list, terms: list,
                        author: str = "AI Research / Architecture (assisted)") -> str:
    """生成 §0 文档管理信息 (IPA 标准改订履历 / 承認 / 参照 / 用語集位置 / 读者)"""
    out = ["## 0. 文档管理信息", ""]
    out.append("### 0.1 改订履历")
    out.append("")
    out.append("| 版本 | 日期 | 变更内容 | 作成者 |")
    out.append("|---|---|---|---|")
    out.append(f"| {version.split()[0]} | 本版 | 初版发布 | {author} |")
    out.append("")
    out.append("### 0.2 承認体系 (承認欄)")
    out.append("")
    out.append("| 角色 | 姓名 | 承認状态 | 日期 |")
    out.append("|---|---|---|---|")
    out.append(f"| 文档负责 ({doc_id.split('-')[0]} 担当) | （待指定） | 未承認 | — |")
    out.append("| 技术负责人 | （待指定） | 未承認 | — |")
    out.append("| 项目负责人 | （待指定） | 未承認 | — |")
    out.append("| 业务方代表 | （待指定） | 未承認 | — |")
    out.append("")
    out.append("> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。承認完成后, 本文档视为基线 (ベースライン) 确立。")
    out.append("")
    out.append("### 0.3 参照文档一覧 (参照文書一覧)")
    out.append("")
    out.append("| 文档 ID | 文档名 | 关系 |")
    out.append("|---|---|---|")
    for did, name, rel in upstream_docs:
        out.append(f"| `{did}` | {name} | {rel} |")
    out.append("")
    out.append("### 0.4 用語集位置 (用語集)")
    out.append("")
    if terms:
        out.append("本文档专有术语定义于 §3 用语定义; 跨文档通用术语 (含 UAI 项目整体通用术语) 见 `UAI-REQ-001 §5 用语定义` (要件定义书)。")
    else:
        out.append("本文档使用 UAI 项目通用术语, 详见 `UAI-REQ-001 §5 用语定义`。")
    out.append("")
    out.append("### 0.5 适用范围与读者")
    out.append("")
    info = DOC_IDENTITIES[doc_id]
    out.append(f"**适用范围**: {info['purpose']}")
    out.append("")
    out.append(f"**适用读者**: {info['audience']}")
    out.append("")
    out.append("---")
    out.append("")
    return "\n".join(out)


def render_scope_section(scope_in: list, scope_out: list, non_goals: list = None) -> str:
    """生成 §2 对象范围 (in/out + 非目标)"""
    out = ["## 2. 对象范围", ""]
    out.append("### 2.1 范围内 (Scope-in)")
    out.append("")
    for s in scope_in:
        out.append(f"- {s}")
    out.append("")
    out.append("### 2.2 范围外 (Scope-out)")
    out.append("")
    for s in scope_out:
        out.append(f"- {s}")
    if non_goals:
        out.append("")
        out.append("### 2.3 非目标 (Non-Goals)")
        out.append("")
        for s in non_goals:
            out.append(f"- {s}")
    out.append("")
    out.append("---")
    out.append("")
    return "\n".join(out)


def render_assumptions_constraints(preconditions: list, constraints: list, assumptions: list = None) -> str:
    """生成 §4 前提条件·制约条件 (+ §21 假设 if provided)"""
    out = ["## 4. 前提条件·制约条件", ""]
    out.append("### 4.1 前提条件 (前提条件)")
    out.append("")
    out.append("> 系统能够实施本文档定义内容所必须满足的前置条件。")
    out.append("")
    for p in preconditions:
        out.append(f"- {p}")
    out.append("")
    out.append("### 4.2 制约条件 (制約条件)")
    out.append("")
    out.append("> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。")
    out.append("")
    for c in constraints:
        out.append(f"- {c}")
    if assumptions:
        out.append("")
        out.append("### 4.3 假设 (Assumptions)")
        out.append("")
        out.append("> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。")
        out.append("")
        for a in assumptions:
            out.append(f"- {a}")
    out.append("")
    out.append("---")
    out.append("")
    return "\n".join(out)


def render_terms_section(terms: list) -> str:
    """生成 §3 用语定义 (文档专有术语表)"""
    out = ["## 3. 用语定义", ""]
    out.append("> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。")
    out.append("")
    out.append("| 术语 | 定义 |")
    out.append("|---|---|")
    for t in terms:
        out.append(f"| {t['term']} | {t['def']} |")
    out.append("")
    out.append("---")
    out.append("")
    return "\n".join(out)


# ============================================================
# 文件名辅助
# ============================================================
import re

def make_filename(key: str, slug: str) -> str:
    """生成拆分文件名 (与 split_docs.py 保持一致)"""
    if key.startswith("附录"):
        stripped = re.sub(r"^appendix-[a-z]-", "", slug)
        return f"appendix-{key[-1].lower()}-{stripped}.md"
    if key.startswith("Part"):
        stripped = re.sub(r"^part-[abc]-", "", slug)
        return f"part-{key[-1].lower()}-{stripped}.md"
    if key == "自审":
        return "zz-self-review.md"
    if "." in key:
        return f"{key}-{slug}.md"
    return f"{int(key):02d}-{slug}.md"


def section_ref(key: str) -> str:
    """生成显示用的章节引用"""
    if key.startswith("附录"):
        return f"附录 {key[-1]}"
    if key.startswith("Part"):
        return f"Part {key[-1]}"
    if key == "自审":
        return "自评"
    if "." in key:
        return f"§{key}"
    return f"§{int(key)}"
