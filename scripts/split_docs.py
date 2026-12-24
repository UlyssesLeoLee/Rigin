#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
按"每节一文件"规则拆分 6 份 UAI 设计文档。

规则:
- 按 ## 一级标题拆分
- 每个 section 写入独立 md 文件
- 文件名格式: {nn}-{slug}.md (nn 是补零的章节号)
- 每个文件头部添加元信息 + 上下节导航
- 原文件保留
"""

import os
import re
from pathlib import Path
from typing import Optional

WORKSPACE = Path(r"D:\Rigin\docs")

# (原文件名, 目标目录, 文档中文名, 文档 ID, slugs 字典)
SOURCES = [
    {
        "src": "01-requirements/UAI-Requirements-Definition.md",
        "out_dir": "01-requirements",
        "doc_title": "Universal Articulation Intelligence — 需求定义书",
        "doc_id": "UAI-REQ-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "background",
            "3": "problem-definition",
            "4": "vision",
            "5": "terms",
            "6": "goals",
            "7": "non-goals",
            "8": "stakeholders",
            "9": "core-users",
            "10": "user-journey",
            "11": "use-cases",
            "12": "system-boundary",
            "13": "input-requirements",
            "14": "output-requirements",
            "15": "geometry-requirements",
            "16": "topology-requirements",
            "17": "decomposition-requirements",
            "18": "dsl-requirements",
            "19": "graph-knowledge-requirements",
            "20": "vector-retrieval-requirements",
            "21": "llm-reasoning-requirements",
            "22": "physics-validation-requirements",
            "23": "rig-generation-requirements",
            "24": "confidence-requirements",
            "25": "human-in-loop-requirements",
            "26": "learning-loop-requirements",
            "27": "functional-summary",
            "28": "non-functional-requirements",
            "29": "performance-requirements",
            "30": "security-requirements",
            "31": "observability-requirements",
            "32": "rust-constraints",
            "33": "deployment-constraints",
            "34": "data-requirements",
            "35": "api-integration-requirements",
            "36": "error-handling-requirements",
            "37": "acceptance-criteria",
            "38": "kpi",
            "39": "mvp-scope",
            "40": "out-of-scope",
            "41": "risk",
            "42": "open-issues",
            "43": "assumptions",
            "44": "future-expansion",
            "附录A": "appendix-a-io-scope",
            "45": "traceability-matrix",
            "46": "self-review",
            "47": "ipa-supplement",
        },
    },
    {
        "src": "02-basic-design/UAI-Basic-Design.md",
        "out_dir": "02-basic-design",
        "doc_title": "Universal Articulation Intelligence — 基本设计书",
        "doc_id": "UAI-BD-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "scope",
            "3": "system-summary",
            "4": "system-architecture",
            "5": "function-design",
            "6": "data-design",
            "7": "external-interface",
            "8": "processing-flow",
            "9": "non-functional-design",
            "10": "rust-constraints",
            "11": "dsl-syntax-design",
            "12": "error-handling-design",
            "13": "migration",
            "14": "test-policy",
            "15": "risk-design-response",
            "16": "terms",
            "17": "traceability-matrix",
            "18": "self-review",
            "19": "ipa-supplement",
        },
    },
    {
        "src": "03-detailed-design/UAI-Detailed-Design.md",
        "out_dir": "03-detailed-design",
        "doc_title": "Universal Articulation Intelligence — 详细设计书",
        "doc_id": "UAI-DD-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose-scope",
            "2": "module-internal-design",
            "3": "data-design",
            "4": "data-relations",
            "5": "processing-sequence",
            "6": "dsl-grammar",
            "7": "algorithm-design",
            "8": "interface-design",
            "9": "error-code-system",
            "10": "non-functional-design",
            "11": "traceability-matrix",
            "11.5": "dcc-integration-design",
            "12": "terms",
            "13": "self-review",
            "14": "ipa-supplement",
        },
    },
    {
        "src": "04-poc-plan/UAI-PoC-Development-Plan.md",
        "out_dir": "04-poc-plan",
        "doc_title": "Universal Articulation Intelligence — PoC 最小闭环开发计划书",
        "doc_id": "UAI-POC-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose-policy",
            "2": "scope-definition",
            "3": "wbs",
            "4": "milestones",
            "5": "exit-criteria",
            "6": "team-resources",
            "7": "followup-roadmap",
            "8": "risk",
            "9": "self-review",
            "10": "ipa-supplement",
        },
    },
    {
        "src": "05-deployment/UAI-Deployment-Plan.md",
        "out_dir": "05-deployment",
        "doc_title": "Universal Articulation Intelligence — 部署方案书",
        "doc_id": "UAI-DEPLOY-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "deployment-scope",
            "2": "runtime-environment",
            "3": "process-topology",
            "4": "build-release",
            "5": "configuration",
            "6": "monitoring-ops",
            "7": "v1-reservation",
            "8": "self-review",
            "9": "ipa-supplement",
        },
    },
    {
        "src": "06-mock-testing/UAI-Mock-Test-Project-Design.md",
        "out_dir": "06-mock-testing",
        "doc_title": "UAI Mock 测试项目设计书",
        "doc_id": "UAI-MOCK-001",
        "slugs": {
            "0": "document-mgmt",
            "PartA": "part-a-requirements",
            "PartB": "part-b-basic-design",
            "PartC": "part-c-detailed-design",
            "自审": "self-review",
            "1": "ipa-supplement",
        },
    },
    {
        "src": "07-ut-test-design/UAI-Unit-Test-Design.md",
        "out_dir": "07-ut-test-design",
        "doc_title": "Universal Articulation Intelligence — 单元测试设计书",
        "doc_id": "UAI-UT-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "scope",
            "3": "terms",
            "4": "preconditions-constraints",
            "5": "strategy",
            "6": "test-targets-coverage",
            "7": "techniques",
            "8": "environment",
            "9": "data",
            "10": "test-cases-modules",
            "11": "test-cases-v1-plus",
            "12": "acceptance",
            "13": "cicd",
            "14": "traceability",
            "15": "self-review",
        },
    },
    {
        "src": "08-it-test-design/UAI-Integration-Test-Design.md",
        "out_dir": "08-it-test-design",
        "doc_title": "Universal Articulation Intelligence — 集成测试设计书",
        "doc_id": "UAI-IT-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "scope",
            "3": "terms",
            "4": "preconditions-constraints",
            "5": "strategy",
            "6": "integration-targets",
            "7": "techniques",
            "8": "environment",
            "9": "data",
            "10": "test-cases",
            "11": "error-propagation",
            "12": "acceptance",
            "13": "cicd",
            "14": "traceability",
            "15": "self-review",
        },
    },
    {
        "src": "09-st-test-design/UAI-System-Test-Design.md",
        "out_dir": "09-st-test-design",
        "doc_title": "Universal Articulation Intelligence — 系统测试设计书",
        "doc_id": "UAI-ST-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "scope",
            "3": "terms",
            "4": "preconditions-constraints",
            "5": "strategy",
            "6": "business-scenarios",
            "7": "acceptance",
            "8": "non-functional",
            "9": "degraded-paths",
            "10": "environment",
            "11": "data",
            "12": "acceptance-kpi",
            "13": "cicd",
            "14": "traceability",
            "15": "self-review",
        },
    },
    {
        "src": "02-basic-design/UAI-Technology-Selection.md",
        "out_dir": "02-basic-design/20-technology-selection",
        "doc_title": "Universal Articulation Intelligence — 技术选型书",
        "doc_id": "UAI-TECH-001",
        "slugs": {
            "0": "document-mgmt",
            "1": "purpose",
            "2": "scope",
            "3": "terms",
            "4": "preconditions-constraints",
            "5": "selection-principles",
            "6": "core-language",
            "7": "runtime-libraries",
            "8": "geometry-topology-math",
            "9": "physics-providers",
            "10": "knowledge-providers",
            "11": "http-rpc",
            "12": "parallelism",
            "13": "testing-toolchain",
            "14": "cicd-quality-gates",
            "15": "documentation-examples",
            "16": "dependency-management",
            "17": "risk-register",
            "18": "adr",
            "19": "cross-references",
            "20": "self-review",
        },
    },
]


def parse_section_number_and_title(body: str):
    """
    解析 "0. 标题" / "附录 A. 标题" / "Part A. 标题" / "11.5 标题" / "自审" / "A.1 标题"
    返回 (key, clean_title) 其中 key 用于在 slugs 中查找
    """
    # 1) "0. 文档管理信息" / "11.5 DCC ..." / "11. 追踪矩阵" / "39. MVP Scope"
    #    数字后可跟 "." 或空格
    m2 = re.match(r"^(\d+(?:\.\d+)?)[\.\s]+(.+)$", body)
    if m2:
        return m2.group(1), m2.group(2).strip()

    # 2) "附录 A. ..." / "附录 A 输入/输出范围分级"
    m3 = re.match(r"^附录\s*([A-Z])(?:\.|\s|$)\s*(.+)?$", body)
    if m3:
        rest = (m3.group(2) or "").strip()
        return f"附录{m3.group(1)}", (rest if rest else body)

    # 3) "Part A. 需求（对应 UAI-REQ-001 层级）" / "Part A ..."
    m4 = re.match(r"^Part\s+([A-Z])(?:\.|\s|$)\s*(.+)?$", body)
    if m4:
        rest = (m4.group(2) or "").strip()
        return f"Part{m4.group(1)}", (rest if rest else body)

    # 4) "自审" / "用語表" 等无编号 — key=body
    return body, body


def is_top_level_heading(body: str, valid_keys: set) -> bool:
    """
    判断一个 heading body 是否应该作为顶级 section 切分。
    条件: 解析出的 key 在 slugs 配置中。
    """
    key, _ = parse_section_number_and_title(body)
    return key in valid_keys


def split_sections(content: str, valid_keys: set):
    """
    按配置切分顶级 section。
    - 第一个顶级 section 之前的内容视为 doc_header (不导出)
    - 只有 key ∈ valid_keys 的 heading 才切分顶级节
    - 其他 ## 标题作为子节包含在当前 section 内
    """
    lines = content.split("\n")
    sections = []

    pre_section_lines = []  # 第一个顶级节之前的内容 -> doc_header
    current_title_raw = None
    current_lines = []
    found_first_section = False

    def emit_doc_header():
        body = "\n".join(pre_section_lines).rstrip("\n")
        if body.strip():
            sections.append(("__doc_header__", "", body, True))

    def emit_section():
        nonlocal current_title_raw, current_lines
        if current_title_raw is not None:
            body = "\n".join(current_lines).rstrip("\n")
            key, clean_title = parse_section_number_and_title(current_title_raw)
            sections.append((key, clean_title, body, False))
        current_title_raw = None
        current_lines = []

    for line in lines:
        stripped = line.rstrip()
        is_h1 = stripped.startswith("# ") and not stripped.startswith("## ")
        is_h2 = stripped.startswith("## ")

        if is_h1 or is_h2:
            body = stripped.lstrip("#").strip()
            if is_top_level_heading(body, valid_keys):
                # flush previous
                if not found_first_section:
                    emit_doc_header()
                    found_first_section = True
                else:
                    emit_section()
                current_title_raw = body
                continue
            # 否则: 非顶级节标题 (如 ## A.1), 不切分, 继续累积内容
        # content line
        if not found_first_section:
            pre_section_lines.append(line)
        else:
            current_lines.append(line)

    # final flush
    if found_first_section:
        emit_section()

    return sections


def make_filename(key: str, slug: str) -> str:
    """
    生成文件名:
    - 数字 (e.g. "0", "11.5"): 补零后 + slug
    - "附录A": "appendix-a-{slug-strip-prefix}"
    - "PartA": "part-{a|b|c}-{slug-strip-prefix}"
    - "自审": "zz-self-review"
    """
    if key.startswith("附录"):
        # slug 形如 "appendix-a-io-scope" -> 去 "appendix-a-" 前缀
        stripped = re.sub(r"^appendix-[a-z]-", "", slug)
        return f"appendix-{key[-1].lower()}-{stripped}.md"
    if key.startswith("Part"):
        stripped = re.sub(r"^part-[abc]-", "", slug)
        return f"part-{key[-1].lower()}-{stripped}.md"
    if key == "自审":
        return "zz-self-review.md"
    # 数字
    if "." in key:
        return f"{key}-{slug}.md"
    return f"{int(key):02d}-{slug}.md"


def render_header(doc_title: str, doc_id: str, src_filename: str,
                  section_key: str, section_title: str,
                  prev_link: str, next_link: str,
                  out_dir: str) -> str:
    """
    生成每个 section 文件的元信息头
    """
    # section 引用: "§0" / "§11.5" / "附录 A" / "Part A" / "自审"
    if section_key.startswith("附录"):
        sec_ref = f"附录 {section_key[-1]}"
    elif section_key.startswith("Part"):
        sec_ref = f"Part {section_key[-1]}"
    elif section_key == "自审":
        sec_ref = "自审"
    elif "." in section_key:
        sec_ref = f"§{section_key}"
    else:
        try:
            sec_ref = f"§{int(section_key)}"
        except ValueError:
            sec_ref = f"§{section_key}"

    nav_parts = []
    if prev_link:
        nav_parts.append(f"⬅️ 上一节: {prev_link}")
    if next_link:
        nav_parts.append(f"➡️ 下一节: {next_link}")
    nav_line = " | ".join(nav_parts) if nav_parts else "(无相邻节)"

    header = f"""# {sec_ref}. {section_title}

> 📄 **来源**: `{doc_id} {sec_ref}` ([返回原文](../{src_filename}))  
> 📑 **所属文档**: {doc_title}  
> {nav_line}

---

"""
    return header


def process_source(spec: dict, dry_run: bool = False) -> list:
    """处理单个源文档，返回生成的 (rel_path, key, title) 列表。"""
    src_path = WORKSPACE / spec["src"]
    out_path = WORKSPACE / spec["out_dir"]
    out_path.mkdir(parents=True, exist_ok=True)

    content = src_path.read_text(encoding="utf-8")
    valid_keys = set(spec["slugs"].keys())
    sections = split_sections(content, valid_keys)

    # 回链路径：**`../` + 源文件相对「out_dir 的父目录」的路径**。
    # 2026-12-23 第 31 轮修正：原实现直接用 `spec["src"]`（相对 docs 根），
    # 对 **嵌套子目录** 的 out_dir（`02-basic-design/20-technology-selection`）
    # 会生成**失效链接**（`../02-basic-design/...` 从 `20-technology-selection/`
    # 解析到 `02-basic-design/02-basic-design/...`）⇒ 该源 22 份产物的链接曾被
    # **手工**修正（commit `d4131bd`）而**生成器未同步** ⇒ 产物不可复现。
    # 本口径与已入库产物的链接逐条一致。
    # ⚠️ 等价实现见 `scripts/split_docs.ps1`（PowerShell；本机无 Python 解释器，
    #    故该 .py 的改动在本机**无法执行验证** ⇒ 登记为 ⏳，由 .ps1 的实测产物背书）。
    parent_dir = os.path.dirname(spec["out_dir"])
    base_dir = (WORKSPACE / parent_dir) if parent_dir else WORKSPACE
    src_link = os.path.relpath(src_path, base_dir).replace(os.sep, "/")

    # 过滤掉文档头(单独不导出) 和 "自审"等保留为正常章节
    exportable = [s for s in sections if s[0] != "__doc_header__"]

    # 生成文件名映射
    section_files = []
    for (key, clean_title, body, _) in exportable:
        if key in spec["slugs"]:
            slug = spec["slugs"][key]
        else:
            # 没在 slugs 中,自动生成
            slug = re.sub(r"[^a-zA-Z0-9]+", "-", clean_title.lower()).strip("-")[:60]
            print(f"  [warn] 未配置 slug: key={key} title={clean_title!r} -> {slug}")
        fname = make_filename(key, slug)
        section_files.append((key, clean_title, body, fname))

    # 写文件
    n = len(section_files)
    for i, (key, title, body, fname) in enumerate(section_files):
        # 构造 prev / next
        prev_md = f"[{section_files[i-1][3][:-3]}]({section_files[i-1][3]})" if i > 0 else ""
        next_md = f"[{section_files[i+1][3][:-3]}]({section_files[i+1][3]})" if i < n-1 else ""
        if i == 0:
            prev_md = ""
        if i == n-1:
            next_md = ""

        header = render_header(
            doc_title=spec["doc_title"],
            doc_id=spec["doc_id"],
            src_filename=src_link,
            section_key=key,
            section_title=title,
            prev_link=prev_md,
            next_link=next_md,
            out_dir=spec["out_dir"],
        )
        full = header + body.rstrip() + "\n"
        target = out_path / fname
        if not dry_run:
            target.write_text(full, encoding="utf-8")
        print(f"  ✓ {spec['out_dir']}/{fname}  ({len(full):,} bytes)")

    return [(f"{spec['out_dir']}/{fname}", key, title) for (key, title, _, fname) in section_files]


def main():
    import sys
    import io
    # 强制 stdout 使用 UTF-8，避免 Windows GBK 控制台编码问题
    if hasattr(sys.stdout, "reconfigure"):
        try:
            sys.stdout.reconfigure(encoding="utf-8")
        except Exception:
            pass
    for spec in SOURCES:
        print(f"\n=== {spec['src']} -> {spec['out_dir']}/ ===")
        process_source(spec)
    print("\nAll done.")


if __name__ == "__main__":
    main()
