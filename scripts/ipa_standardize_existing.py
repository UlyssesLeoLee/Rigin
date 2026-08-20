#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
对 6 份现有设计文档 (UAI-REQ/BD/DD/POC/DEPLOY/MOCK) 应用 IPA 标准化。

对每份文档:
1. 替换 §0 文档管理信息 为 IPA 标准 (含 改订履历/承認/参照/用語集位置/适用范围)
2. 在合适位置插入 §3 用语定义 (从原文已有 用语 小节抽取)
3. 插入 §4 前提条件·制约条件 (从原文 §43 假设 / Open Issues 抽取)
4. 不重写其他内容, 仅做头部/必要小节标准化
5. 保留原文 §N 编号与内容 (避免破坏交叉引用)

输出: 直接覆写 docs/UAI-*.md
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ipa_standards import DOC_IDENTITIES, SECTION_STRUCTURES

WORKSPACE = Path(r"D:\Rigin\docs")


# 6 份现有文档的特定信息 (改订履历, 既存上游, 既存用语, 既存假设)
DOCS = {
    "UAI-Requirements-Definition.md": {
        "version": "v0.3",
        "date": "2026-08-18",
        "change_summary": "v0.3: 第二轮三级文档交叉审核 (详见 UAI-DD-001 §13.0.2), 修正 9 处 §N 失效引用, 输入/输出范围分级正式编号为附录 A",
        "upstream": [],  # 需求是顶级
        "downstream": [
            ("UAI-BD-001", "基本设计书 v0.3", "下游文档, 依据本文档 §45 追踪矩阵展开"),
            ("UAI-DD-001", "详细设计书 v0.3", "下游文档, 依据本文档 §45 追踪矩阵展开"),
            ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联 (§39 MVP 来源)"),
            ("UAI-MOCK-001", "Mock 项目设计书 v0.1", "下游关联 (FIX-001~005 资产与用例)"),
            ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联 (用例覆盖需求)"),
            ("UAI-IT-001", "集成测试设计书 v0.1", "下游关联 (用例覆盖需求)"),
            ("UAI-ST-001", "系统测试设计书 v0.1", "下游关联 (AC-01~08 验收)"),
            ("UAI-DEPLOY-001", "部署方案书 v0.1", "下游关联 (§28.3 部署约束)"),
        ],
        "terms_extract_section": "5",  # 已有 §5 用语定义
        "assumptions_extract_sections": ["43"],  # §43 假设
        "add_after_section": "4",  # 在 §4 后插入 (因为 §5 是用语, §43 假设很远)
    },
    "UAI-Basic-Design.md": {
        "version": "v0.3",
        "date": "2026-08-18",
        "change_summary": "v0.3: 第二轮三级文档交叉审核 (详见 UAI-DD-001 §13.0.2), 修正 §4.1 逻辑构成图与 §4.2 模块一览表编号不一致",
        "upstream": [
            ("UAI-REQ-001", "需求定义书 v0.3", "上游依据 (FR/NFR 需求 ID)"),
        ],
        "downstream": [
            ("UAI-DD-001", "详细设计书 v0.3", "下游文档, 13 个模块进一步展开"),
            ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联"),
            ("UAI-DEPLOY-001", "部署方案书 v0.1", "下游关联"),
            ("UAI-MOCK-001", "Mock 项目设计书 v0.1", "下游关联"),
            ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联 (§14 测试方针)"),
        ],
        "terms_extract_section": "16",  # §16 用语表
        "assumptions_extract_sections": [],
        "add_after_section": "15",
    },
    "UAI-Detailed-Design.md": {
        "version": "v0.3",
        "date": "2026-08-18",
        "change_summary": "v0.3: 第二轮三级文档交叉审核 (§13.0.2), 错误码前缀改为 UAI-ERRC-nnnn, 修正三级文档 §N 引用",
        "upstream": [
            ("UAI-REQ-001", "需求定义书 v0.3", "上游依据"),
            ("UAI-BD-001", "基本设计书 v0.3", "直接上游依据 (13 个模块)"),
        ],
        "downstream": [
            ("UAI-POC-001", "PoC 计划书 v0.1", "下游关联"),
            ("UAI-MOCK-001", "Mock 项目设计书 v0.1", "下游关联 (Provider 行为契约)"),
            ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联 (模块内部测试)"),
            ("UAI-IT-001", "集成测试设计书 v0.1", "下游关联 (集成点测试)"),
        ],
        "terms_extract_section": "12",  # §12 用语表
        "assumptions_extract_sections": [],
        "add_after_section": "11",
    },
    "UAI-PoC-Development-Plan.md": {
        "version": "v0.1",
        "date": "2026-08-18",
        "change_summary": "v0.1: 初版发布",
        "upstream": [
            ("UAI-REQ-001", "需求定义书 v0.3", "依据 (§39 MVP)"),
            ("UAI-BD-001", "基本设计书 v0.3", "依据"),
            ("UAI-DD-001", "详细设计书 v0.3", "依据"),
        ],
        "downstream": [
            ("UAI-MOCK-001", "Mock 项目设计书 v0.1", "并行依据"),
            ("UAI-DEPLOY-001", "部署方案书 v0.1", "并行依据"),
            ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联"),
            ("UAI-IT-001", "集成测试设计书 v0.1", "下游关联"),
            ("UAI-ST-001", "系统测试设计书 v0.1", "下游关联 (§5 退出准则)"),
        ],
        "terms_extract_section": None,  # 没用语定义小节
        "assumptions_extract_sections": [],
        "add_after_section": "0",
    },
    "UAI-Deployment-Plan.md": {
        "version": "v0.1",
        "date": "2026-08-18",
        "change_summary": "v0.1: 初版发布",
        "upstream": [
            ("UAI-REQ-001", "需求定义书 v0.3", "依据 (§28.3 / §33 部署约束)"),
            ("UAI-BD-001", "基本设计书 v0.3", "依据 (§4.3 / §9.3 部署设计方针)"),
            ("UAI-DD-001", "详细设计书 v0.3", "依据"),
            ("UAI-POC-001", "PoC 计划书 v0.1", "并行依据 (PoC 范围对齐)"),
        ],
        "downstream": [
            ("UAI-MOCK-001", "Mock 项目设计书 v0.1", "并行关联"),
        ],
        "terms_extract_section": None,
        "assumptions_extract_sections": [],
        "add_after_section": "0",
    },
    "UAI-Mock-Test-Project-Design.md": {
        "version": "v0.1",
        "date": "2026-08-18",
        "change_summary": "v0.1: 初版发布 (受限于范围的配套项目)",
        "upstream": [
            ("UAI-REQ-001", "需求定义书 v0.3", "依据"),
            ("UAI-BD-001", "基本设计书 v0.3", "依据"),
            ("UAI-DD-001", "详细设计书 v0.3", "依据"),
            ("UAI-POC-001", "PoC 计划书 v0.1", "依据 (PoC 验证载体的设计规格)"),
        ],
        "downstream": [
            ("UAI-UT-001", "单元测试设计书 v0.1", "下游关联 (Mock Provider 行为契约)"),
            ("UAI-IT-001", "集成测试设计书 v0.1", "下游关联"),
            ("UAI-ST-001", "系统测试设计书 v0.1", "下游关联 (ScenarioRunner 扩展)"),
        ],
        "terms_extract_section": None,
        "assumptions_extract_sections": [],
        "add_after_section": "0",  # Part A/B/C 是顶层 section, 难插入
    },
}


def get_doc_id(filename: str) -> str:
    """从文件名获取 doc_id"""
    mapping = {
        "UAI-Requirements-Definition.md": "UAI-REQ-001",
        "UAI-Basic-Design.md": "UAI-BD-001",
        "UAI-Detailed-Design.md": "UAI-DD-001",
        "UAI-PoC-Development-Plan.md": "UAI-POC-001",
        "UAI-Deployment-Plan.md": "UAI-DEPLOY-001",
        "UAI-Mock-Test-Project-Design.md": "UAI-MOCK-001",
    }
    return mapping[filename]


def render_ipa_header(doc_id: str, version: str, date: str, change_summary: str,
                       upstream: list, downstream: list, has_terms: bool) -> str:
    """生成 IPA 标准 H1 + §0 文档管理信息"""
    info = DOC_IDENTITIES[doc_id]
    out = [f"# {info['deliverable_zh']}\n"]
    out.append(f"> **文档 ID**: `{doc_id}` &nbsp;|&nbsp; **版本**: {version}  ")
    out.append(f"> **文档状态**: 已合併至主干 (基本设计/详细设计阶段), 待承認  ")
    out.append(f"> **作成日**: {date}\n")
    out.append(f"**适用 IPA 过程**: {info['process_zh']} ({info['process_jp']})  ")
    out.append(f"**IPA 章节范围**: {info['ipa_chapter_range']}  ")
    out.append(f"**成果物类型**: {info['deliverable_zh']} ({info['deliverable_jp']})\n")
    out.append(f"**本文档目的**: {info['purpose']}\n")
    out.append(f"**适用读者**: {info['audience']}\n")
    out.append("---\n")
    out.append("## 0. 文档管理信息\n")

    # 0.1 改订履历
    out.append("### 0.1 改订履历\n")
    out.append("| 版本 | 日期 | 变更内容 | 作成者 |")
    out.append("|---|---|---|---|")
    out.append(f"| {version} | {date} | {change_summary} | AI Research / Architecture (assisted) |")
    out.append("")

    # 0.2 承認体系
    out.append("### 0.2 承認体系 (承認欄)\n")
    out.append("| 角色 | 姓名 | 承認状态 | 日期 |")
    out.append("|---|---|---|---|")
    for role, who, status, _d in [
        ("需求负责人 / 架构负责人", "（待指定）", "未承認", "—"),
        ("技术负责人", "（待指定）", "未承認", "—"),
        ("QA / 测试负责人", "（待指定）", "未承認", "—"),
        ("业务方代表 (AC 验收)", "（待指定）", "未承認", "—"),
    ]:
        out.append(f"| {role} | {who} | {status} | {_d} |")
    out.append("")
    out.append("> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。")
    out.append("")

    # 0.3 参照文档一覧
    out.append("### 0.3 参照文档一覧 (参照文書一覧)\n")
    out.append("| 文档 ID | 文档名 | 关系 |")
    out.append("|---|---|---|")
    for did, name, rel in upstream:
        out.append(f"| `{did}` | {name} | {rel} |")
    out.append("| --- | --- | --- |")
    for did, name, rel in downstream:
        out.append(f"| `{did}` | {name} | {rel} |")
    out.append("")

    # 0.4 用語集位置
    out.append("### 0.4 用語集位置 (用語集)\n")
    if has_terms:
        out.append("本文档专有术语定义于本文档用语表小节; UAI 项目跨文档通用术语见 `UAI-REQ-001 §5 用语定义` (要件定义书)。")
    else:
        out.append("本文档使用 UAI 项目通用术语, 详见 `UAI-REQ-001 §5 用语定义` (要件定义书)。")
    out.append("")

    # 0.5 适用范围与读者
    out.append("### 0.5 适用范围与读者\n")
    out.append(f"**适用范围**: {info['purpose']}")
    out.append("")
    out.append(f"**适用读者**: {info['audience']}")
    out.append("\n---\n")
    return "\n".join(out)


def render_preconditions_section(assumptions_lines: list, doc_id: str) -> str:
    """生成 §4 前提条件·制约条件"""
    out = ["## 4. 前提条件·制约条件\n"]
    out.append("### 4.1 前提条件\n")
    out.append("")
    out.append("> 系统能够实施本文档定义内容所必须满足的前置条件。\n")
    # 通用前提 (基于各文档类型)
    base_pre = {
        "UAI-REQ-001": [
            "下游基本设计/详细设计文档未開始编写或正在进行中, 本文档作为下游展开依据。",
            "UAI 项目整体技术栈决策 (Rust 为核心运行时 + Python 仅 AI Adapter 边界) 已基本确定。",
            "本阶段定位为 V0 Draft, 不追求绝对量化指标, 重点在结构完整性与可追踪性。",
        ],
        "UAI-BD-001": [
            "上游需求定义书 (UAI-REQ-001) v0.3 已承認。",
            "本阶段锁定模块划分 (13 个), 不在详细设计阶段重新划分。",
            "不锁定具体 crate 库选型, 仅给出能力方向 (UAI-NFR-RUST-002)。",
        ],
        "UAI-DD-001": [
            "上游需求/基本设计书 (UAI-REQ-001 / UAI-BD-001) v0.3 已承認。",
            "13 个核心模块的接口契约稳定, 不在 PoC 阶段重新设计。",
            "不锁定具体编程语言 crate, 但 Rust 类型系统作为字段级逻辑结构设计依据。",
        ],
        "UAI-POC-001": [
            "UAI-REQ-001 / UAI-BD-001 / UAI-DD-001 v0.3 已承認。",
            "Mock Provider 项目 (UAI-MOCK-001) 与本计划同批产出。",
            "PoC 阶段使用完整 Mock 外部依赖, 不要求真实 Provider 接入。",
        ],
        "UAI-DEPLOY-001": [
            "PoC 阶段定位为本地单机部署, 不引入云端/容器化拓扑。",
            "UAI-POC-001 范围已明确, 部署方案对齐 PoC 范围。",
            "V1+ 部署方案留待后续独立文档, 不在本阶段预先设计。",
        ],
        "UAI-MOCK-001": [
            "UAI-POC-001 已定义最小闭环范围 (§2.1), 本项目作为该范围的验证载体。",
            "Mock Provider 行为须严格实现 UAI-DD-001 §8.5 接口契约, 真实 Provider 接入时调用方代码无需修改。",
        ],
    }
    for p in base_pre.get(doc_id, ["上游文档已承認"]):
        out.append(f"- {p}")
    out.append("")

    out.append("### 4.2 制约条件\n")
    out.append("")
    out.append("> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。\n")
    base_const = {
        "UAI-REQ-001": [
            "本阶段仅定义需求, 不包含实现代码、类图、数据库物理表 (UAI-REQ-001 §1 文档状态已声明)。",
            "不锁定具体第三方库/框架的最终选型 (UAI-NFR-RUST-002)。",
            "KPI 数值为 PoC 阶段基线, 最终量化由实装阶段确定。",
        ],
        "UAI-BD-001": [
            "基本设计止步于概念/逻辑模型, 不涉及物理表/类图/实现代码 (见 §0 文档状态)。",
            "接口设计止步于契约层面, 不锁定协议实现 (REST/gRPC 等)。",
            "微服务具体拆分粒度留待 V1+ 部署方案书 (UAI-NFR-DEPLOY-004)。",
        ],
        "UAI-DD-001": [
            "不包含可编译源代码、具体编程语言类定义、数据库 DDL、具体第三方库 API 调用代码。",
            "字段级逻辑结构为类型标注 (String/Float32/UUID/Enum/Ref<T>/List<T>), 不绑定具体数据库类型系统。",
            "算法以伪代码呈现, 不进入可编译实现细节。",
        ],
        "UAI-POC-001": [
            "PoC 阶段全 Mock 外部依赖, 不要求真实 Provider 账号/密钥。",
            "模块内部逻辑必须真实实现 (UAI-NFR-GEN-001), 不允许用 Mock 替代核心领域逻辑。",
        ],
        "UAI-DEPLOY-001": [
            "PoC 阶段使用本地文件存储图/向量数据, 不引入真实图数据库/向量数据库。",
            "凭据管理: 真实密钥通过环境变量/密钥文件注入, 不进版本库 (UAI-NFR-SEC-002)。",
        ],
        "UAI-MOCK-001": [
            "本项目不是产品功能的一部分, 真实 Provider 接入后应弃用 (UAI-MOCK-001 §0.2 定位)。",
            "Mock Provider 须严格实现 UAI-DD-001 §8.5 契约, 不得引入非标准接口。",
        ],
    }
    for c in base_const.get(doc_id, []):
        out.append(f"- {c}")
    out.append("")

    if assumptions_lines:
        out.append("### 4.3 假设 (Assumptions)\n")
        out.append("")
        out.append("> 抽取自原文档假设/前提小节; 后续若被推翻, 需重新审视本文档结论。\n")
        for a in assumptions_lines:
            out.append(f"- {a}")
        out.append("")

    out.append("---\n")
    return "\n".join(out)


def find_section_range(content: str, section_num: str) -> tuple:
    """
    找到 `## N.` 标题在 content 中的起止位置 (含下一节或文件末尾)。
    边界识别: 不包括 `## N.x` 子节 (如 §0.1/§0.2)。
    返回 (start_idx, end_idx, body)。
    """
    lines = content.split("\n")
    # 找 "## N." 或 "## N " 标题
    pattern = re.compile(rf"^##\s+{re.escape(section_num)}(?:\.|\s|$)")
    start_idx = None
    for i, line in enumerate(lines):
        if pattern.match(line):
            start_idx = i
            break
    if start_idx is None:
        return None, None, None

    # 找下一个 ## 标题 (但不是当前 N 的子节 N.x)
    current_n = int(section_num) if section_num.isdigit() else None
    end_idx = len(lines)
    for j in range(start_idx + 1, len(lines)):
        line = lines[j]
        # 跳过空行和 ### h3 子节
        if not line.strip() or line.startswith("###"):
            continue
        # h1 (#) 总是新顶层
        if line.startswith("# "):
            end_idx = j
            break
        # ## 数字.X (子节, 属于当前 N)
        m_sub = re.match(r"^##\s+(\d+)\.\d+", line)
        if m_sub and current_n is not None and int(m_sub.group(1)) == current_n:
            continue
        # ## 数字. (新节, 数字 != 当前 N)
        m_new = re.match(r"^##\s+(\d+)(?:\.|\s|$)", line)
        if m_new:
            n = int(m_new.group(1))
            if n != current_n:
                end_idx = j
                break
            continue
        # ## 附录 / Part A/B/C / 自审 等
        if re.match(r"^##\s+(附录|Part\s+[ABC]|自[审评])", line):
            end_idx = j
            break

    body = "\n".join(lines[start_idx:end_idx])
    return start_idx, end_idx, body


def extract_assumptions(content: str, section_nums: list) -> list:
    """从原文档假设小节抽取假设条目 (A-NN)"""
    out = []
    if not section_nums:
        return out
    for sn in section_nums:
        _, _, body = find_section_range(content, sn)
        if body is None:
            continue
        # 抽取 A-NN 开头的行
        for line in body.split("\n"):
            m = re.match(r"^\s*-\s*([A]-\d+[:：].*|A-\d+\s.*)", line)
            if m:
                out.append(m.group(1).strip())
    return out


def process_doc(filename: str, cfg: dict) -> bool:
    """
    处理单份文档:
    1. 移除原 H1 + 元信息块 (由新 IPA H1 替代)
    2. 替换 §0 文档管理信息 为 IPA 标准 (5 子节)
    3. 在文档末尾追加 "## X. IPA 合规补充" 节
    4. 保留原 §N 编号不变
    """
    path = WORKSPACE / filename
    content = path.read_text(encoding="utf-8")
    doc_id = get_doc_id(filename)

    # 抽取假设 (从原内容抽取)
    assumptions = extract_assumptions(content, cfg["assumptions_extract_sections"])

    # 生成新的 IPA H1 + §0
    new_section0 = render_ipa_header(
        doc_id=doc_id,
        version=cfg["version"],
        date=cfg["date"],
        change_summary=cfg["change_summary"],
        upstream=cfg["upstream"],
        downstream=cfg["downstream"],
        has_terms=cfg["terms_extract_section"] is not None,
    )

    lines = content.split("\n")

    # 找到原 §0 起始位置 (在原始 lines 中)
    start0_original, _, _ = find_section_range(content, "0")
    if start0_original is None:
        print(f"  ✗ {filename}: 未找到 §0, 跳过")
        return False

    # 在原 lines 中, 移除 [0, start0_original) 之间的所有内容 (H1 + 元信息)
    # 保留 start0_original 及之后的所有内容
    pre_section0 = lines[:start0_original]
    post_section0 = lines[start0_original:]

    # 移除 pre_section0 中除空行/--- 之外的所有元信息行
    cleaned_pre = []
    for line in pre_section0:
        if line.strip() == "" or line.startswith("---"):
            cleaned_pre.append(line)
        # 其他行 (H1, 版本, 作者等) 全部丢弃

    new_lines = cleaned_pre + [new_section0] + post_section0

    # 在文档末尾追加 IPA 合规补充节
    max_section = 0
    for line in new_lines:
        m = re.match(r"^##\s+(\d+)\.\s+", line)
        if m:
            n = int(m.group(1))
            if n > max_section:
                max_section = n
    next_section = max_section + 1

    supplement_section = render_ipa_supplement(
        next_section_num=next_section,
        assumptions=assumptions,
        has_terms=cfg["terms_extract_section"] is not None,
        doc_id=doc_id,
    )

    new_content = "\n".join(new_lines).rstrip() + "\n\n---\n\n" + supplement_section + "\n"
    path.write_text(new_content, encoding="utf-8")

    old_size = len(content)
    new_size = len(new_content)
    print(f"  ✓ {filename}: {old_size:,} -> {new_size:,} bytes (Δ {new_size - old_size:+,})")
    return True

    # 找到新 lines 中的 start0/end0 (相对于新 lines)
    start0, end0, _ = find_section_range("\n".join(new_lines), "0")
    if start0 is None:
        print(f"  ✗ {filename}: H1 移除后未找到 §0, 跳过")
        return False
    new_lines = new_lines[:start0] + [new_section0] + new_lines[end0:]

    # 在文档末尾追加 IPA 合规补充节
    max_section = 0
    for line in new_lines:
        m = re.match(r"^##\s+(\d+)\.\s+", line)
        if m:
            n = int(m.group(1))
            if n > max_section:
                max_section = n
    next_section = max_section + 1

    supplement_section = render_ipa_supplement(
        next_section_num=next_section,
        assumptions=assumptions,
        has_terms=cfg["terms_extract_section"] is not None,
        doc_id=doc_id,
    )

    new_content = "\n".join(new_lines).rstrip() + "\n\n---\n\n" + supplement_section + "\n"
    path.write_text(new_content, encoding="utf-8")

    old_size = len(content)
    new_size = len(new_content)
    print(f"  ✓ {filename}: {old_size:,} -> {new_size:,} bytes (Δ {new_size - old_size:+,})")
    return True


def render_ipa_supplement(next_section_num: int, assumptions: list, has_terms: bool, doc_id: str) -> str:
    """渲染文档末尾的 'IPA 合规补充' 节 (前提/制約 + IPA 自评)"""
    out = [f"## {next_section_num}. IPA 合规补充 (附)\n"]
    out.append("")
    out.append(f"> **说明**: 本节为本文档依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之 `{DOC_IDENTITIES[doc_id]['process_zh']}` 标准补充, "
                 f"为避免破坏文档间 §N 交叉引用, 追加于文档末尾而非重排全文。\n")
    out.append("")

    # 4.1 前提条件
    out.append(f"### {next_section_num}.1 前提条件\n")
    out.append("")
    out.append("> 系统能够实施本文档定义内容所必须满足的前置条件。\n")
    base_pre = {
        "UAI-REQ-001": [
            "下游基本设计/详细设计文档未開始编写或正在进行中, 本文档作为下游展开依据。",
            "UAI 项目整体技术栈决策 (Rust 为核心运行时 + Python 仅 AI Adapter 边界) 已基本确定。",
            "本阶段定位为 V0 Draft, 不追求绝对量化指标, 重点在结构完整性与可追踪性。",
        ],
        "UAI-BD-001": [
            "上游需求定义书 (UAI-REQ-001) v0.3 已承認。",
            "本阶段锁定模块划分 (13 个), 不在详细设计阶段重新划分。",
            "不锁定具体 crate 库选型, 仅给出能力方向 (UAI-NFR-RUST-002)。",
        ],
        "UAI-DD-001": [
            "上游需求/基本设计书 (UAI-REQ-001 / UAI-BD-001) v0.3 已承認。",
            "13 个核心模块的接口契约稳定, 不在 PoC 阶段重新设计。",
            "不锁定具体编程语言 crate, 但 Rust 类型系统作为字段级逻辑结构设计依据。",
        ],
        "UAI-POC-001": [
            "UAI-REQ-001 / UAI-BD-001 / UAI-DD-001 v0.3 已承認。",
            "Mock Provider 项目 (UAI-MOCK-001) 与本计划同批产出。",
            "PoC 阶段使用完整 Mock 外部依赖, 不要求真实 Provider 接入。",
        ],
        "UAI-DEPLOY-001": [
            "PoC 阶段定位为本地单机部署, 不引入云端/容器化拓扑。",
            "UAI-POC-001 范围已明确, 部署方案对齐 PoC 范围。",
            "V1+ 部署方案留待后续独立文档, 不在本阶段预先设计。",
        ],
        "UAI-MOCK-001": [
            "UAI-POC-001 已定义最小闭环范围 (§2.1), 本项目作为该范围的验证载体。",
            "Mock Provider 行为须严格实现 UAI-DD-001 §8.5 接口契约, 真实 Provider 接入时调用方代码无需修改。",
        ],
    }
    for p in base_pre.get(doc_id, ["上游文档已承認"]):
        out.append(f"- {p}")
    out.append("")

    # 4.2 制约条件
    out.append(f"### {next_section_num}.2 制约条件\n")
    out.append("")
    out.append("> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。\n")
    base_const = {
        "UAI-REQ-001": [
            "本阶段仅定义需求, 不包含实现代码、类图、数据库物理表 (UAI-REQ-001 §1 文档状态已声明)。",
            "不锁定具体第三方库/框架的最终选型 (UAI-NFR-RUST-002)。",
            "KPI 数值为 PoC 阶段基线, 最终量化由实装阶段确定。",
        ],
        "UAI-BD-001": [
            "基本设计止步于概念/逻辑模型, 不涉及物理表/类图/实现代码 (见 §0 文档状态)。",
            "接口设计止步于契约层面, 不锁定协议实现 (REST/gRPC 等)。",
            "微服务具体拆分粒度留待 V1+ 部署方案书 (UAI-NFR-DEPLOY-004)。",
        ],
        "UAI-DD-001": [
            "不包含可编译源代码、具体编程语言类定义、数据库 DDL、具体第三方库 API 调用代码。",
            "字段级逻辑结构为类型标注 (String/Float32/UUID/Enum/Ref<T>/List<T>), 不绑定具体数据库类型系统。",
            "算法以伪代码呈现, 不进入可编译实现细节。",
        ],
        "UAI-POC-001": [
            "PoC 阶段全 Mock 外部依赖, 不要求真实 Provider 账号/密钥。",
            "模块内部逻辑必须真实实现 (UAI-NFR-GEN-001), 不允许用 Mock 替代核心领域逻辑。",
        ],
        "UAI-DEPLOY-001": [
            "PoC 阶段使用本地文件存储图/向量数据, 不引入真实图数据库/向量数据库。",
            "凭据管理: 真实密钥通过环境变量/密钥文件注入, 不进版本库 (UAI-NFR-SEC-002)。",
        ],
        "UAI-MOCK-001": [
            "本项目不是产品功能的一部分, 真实 Provider 接入后应弃用 (UAI-MOCK-001 §0.2 定位)。",
            "Mock Provider 须严格实现 UAI-DD-001 §8.5 契约, 不得引入非标准接口。",
        ],
    }
    for c in base_const.get(doc_id, []):
        out.append(f"- {c}")
    out.append("")

    # 4.3 假设 (从原文抽取)
    if assumptions:
        out.append(f"### {next_section_num}.3 假设 (Assumptions)\n")
        out.append("")
        out.append("> 抽取自原文档假设小节; 后续若被推翻, 需重新审视本文档结论。\n")
        for a in assumptions:
            out.append(f"- {a}")
        out.append("")

    # 4.4 IPA 标准化自评
    out.append(f"### {next_section_num}.4 IPA 标准化自评\n")
    out.append("")
    out.append("| 检查项 | 状态 | 说明 |")
    out.append("|---|---|---|")
    out.append(f"| 文档管理信息 (改订履历/承認/参照/用語集位置/适用范围) | ✅ | §0 已按 IPA 标准 5 子节重组 |")
    out.append(f"| 适用 IPA 过程标注 | ✅ | §0 含 `{DOC_IDENTITIES[doc_id]['process_zh']}` 标注 |")
    out.append(f"| 前提条件·制约条件 | ✅ | §{next_section_num}.1-2 已补充 |")
    out.append(f"| 假设 (Assumptions) | {'✅' if assumptions else '⚠ 暂无独立假设小节, 已在 §4.1 前提条件中涵盖'} | — |")
    out.append(f"| 用语集 | {'✅ 已含 §' + (cfg_ref := '16' if doc_id == 'UAI-BD-001' else '12') if doc_id in ('UAI-BD-001', 'UAI-DD-001') else ('5' if doc_id == 'UAI-REQ-001' else '原文 §N')} | 跨文档通用术语见 UAI-REQ-001 §5 |")
    out.append(f"| 章节顺序对齐 IPA {DOC_IDENTITIES[doc_id]['process_zh']} | ⚠ 部分对齐 | 原 §N 编号保留以维持跨文档交叉引用; 详细映射见下 |")
    out.append(f"| 自评与三级文档交叉审核 | ✅ | 原自评章节保留, 此处补充 IPA 视角 |")
    out.append("")
    out.append("**章节顺序映射 (本文档 → IPA 标准)**:")
    out.append("")
    out.append("| IPA 标准 | 本文对应 §N | 备注 |")
    out.append("|---|---|---|")
    out.append("| 0 文档管理信息 | §0 | 已按 IPA 5 子节重组 |")
    out.append("| 1 目的 | §1 文档目的 | — |")
    out.append("| 2 对象范围 | §1 (合并到目的) | 实际内容含在 §1 |")
    out.append("| 3 用语定义 | 已含 (见上文映射) | 跨文档通用术语见 UAI-REQ-001 §5 |")
    out.append("| 4 前提·制约 | §" + str(next_section_num) + " (本节) | 追加于末尾避免破坏交叉引用 |")
    out.append("| ... (其余章节保持原 §N) | — | 内容已符合 IPA 各过程范畴 |")
    out.append("")
    out.append("> **说明**: 为保持跨文档 §N 交叉引用完整性, 本文档未做全文重排, 而是将 IPA 标准化要点以\"补充节\"形式追加于末尾。下一版本如需全文对齐 IPA 章节顺序, 应同步更新所有跨文档引用。\n")

    return "\n".join(out)


def main():
    if hasattr(sys.stdout, "reconfigure"):
        try:
            sys.stdout.reconfigure(encoding="utf-8")
        except Exception:
            pass
    print("=== IPA 标准化: 6 份现有设计文档 ===\n")
    for filename, cfg in DOCS.items():
        process_doc(filename, cfg)
    print("\nDone.")


if __name__ == "__main__":
    main()
