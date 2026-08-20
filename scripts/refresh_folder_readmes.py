#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
refresh_folder_readmes.py — 刷新 docs/ 下每个 0X-folder 的 README.md，
列出该文件夹的全部 UAI-*.md 文档（含原文档 + 新增补充文档）。
"""

from pathlib import Path
import re

DOCS = Path(r"D:\Rigin\docs")

# 目录元信息
FOLDER_META = {
    "00-project-mgmt": {
        "title": "项目综合管理（横切）",
        "purpose": "工作流总览 / 风险登记 / 品质管理 / 变更日志 / 文档总目录 / 实施前 QA 清单。横切全部 15 大阶段。",
        "stage": "全阶段 (Phase 127-144 横切)",
        "doc_id": "UAI-PMGT",
    },
    "01-requirements": {
        "title": "要件定义 (要件定義プロセス)",
        "purpose": "需求边界、用户场景、功能/非功能需求、数据/接口需求、验收标准、风险与约束，并附需求成熟度自审。",
        "stage": "Phase 10-21 (要件定義 4.2)",
        "doc_id": "UAI-REQ-001",
    },
    "02-basic-design": {
        "title": "基本设计 (システム/ソフトウェア方式設計)",
        "purpose": "基本设计书 (BD) + 技术选型书 (TECH) + 架构决策记录 (ADR) — 13 模块的职责划分、接口契约、技术栈、6 项已锁定 ADR。",
        "stage": "Phase 22-41 (基本設計 4.3 / 4.4)",
        "doc_id": "UAI-BD-001 / UAI-TECH-001 / UAI-ADR-001",
    },
    "03-detailed-design": {
        "title": "详细设计 (ソフトウェア詳細設計)",
        "purpose": "详细设计书 (DD) + 数据字典 (DICT) + 错误码目录 (ERR) — 字段级数据结构、错误码体系 (UAI-E-XXXX)、类型不变量。",
        "stage": "Phase 42-52 (詳細設計 4.5)",
        "doc_id": "UAI-DD-001 / UAI-DICT-001 / UAI-ERR-001",
    },
    "04-poc-plan": {
        "title": "PoC 计划 + 实施准备",
        "purpose": "PoC 计划书 (POC) + 编码规范 (CODE) + CI/CD 流水线 (CICD) + 实施前 QA 清单 (PREIMPL-QA) — 启动 PoC 实施的全部准备。",
        "stage": "Phase 53-58 (開発 4.6) + 启动前关卡",
        "doc_id": "UAI-POC-001 / UAI-CODE-001 / UAI-CICD-001 / UAI-PREIMPL-QA-001",
    },
    "05-deployment": {
        "title": "部署 + 运用",
        "purpose": "部署方案书 (DEPLOY) + 运用操作手册 (OPS, V1+ 骨架) — 进程拓扑、配置管理、构建发布、监控运维。",
        "stage": "Phase 102-117 (リリース 4.9 / 運用 4.10)",
        "doc_id": "UAI-DEPLOY-001 / UAI-OPS-001",
    },
    "06-mock-testing": {
        "title": "Mock 测试项目",
        "purpose": "Mock Provider 与测试资产集的需求/基本设计/详细设计。",
        "stage": "Phase 66-75 辅助 (結合テスト 4.7)",
        "doc_id": "UAI-MOCK-001",
    },
    "07-ut-test-design": {
        "title": "单元测试设计",
        "purpose": "170 个 UT 用例，覆盖 13 个核心模块 + V1+ 扩展。",
        "stage": "Phase 59-65 (単体テスト 4.7)",
        "doc_id": "UAI-UT-001",
    },
    "08-it-test-design": {
        "title": "集成测试设计",
        "purpose": "92 个 IT 用例，覆盖 12 个模块间集成点 + Provider 切换 + 错误传播 + 知识库集成。",
        "stage": "Phase 66-75 (結合テスト 4.7)",
        "doc_id": "UAI-IT-001",
    },
    "09-st-test-design": {
        "title": "系统测试设计",
        "purpose": "38 个 ST 场景，含 AC-01~08 验收 + 性能/安全/兼容性/可用性 + 降级路径。",
        "stage": "Phase 76-89 (システムテスト 4.8)",
        "doc_id": "UAI-ST-001",
    },
    "11-migration": {
        "title": "迁移 (V1+ 阶段)",
        "purpose": "V1+ 客户方迁移计划骨架。PoC 阶段不实施。",
        "stage": "Phase 96-101 (導入 4.9)",
        "doc_id": "UAI-MIG-001",
    },
    "12-maintenance": {
        "title": "维护 (V1+ 阶段)",
        "purpose": "V1+ 系统维护计划骨架。PoC 阶段不实施。",
        "stage": "Phase 118-126 (保守 4.11)",
        "doc_id": "UAI-MNT-001",
    },
}


def get_primary_doc(folder_name: str) -> str:
    """每个文件夹的主文档 (用于跨文件夹链接)."""
    mapping = {
        "01-requirements":    "UAI-Requirements-Definition.md",
        "02-basic-design":    "UAI-Basic-Design.md",
        "03-detailed-design": "UAI-Detailed-Design.md",
        "04-poc-plan":        "UAI-PoC-Development-Plan.md",
        "05-deployment":      "UAI-Deployment-Plan.md",
        "06-mock-testing":    "UAI-Mock-Test-Project-Design.md",
        "07-ut-test-design":  "UAI-Unit-Test-Design.md",
        "08-it-test-design":  "UAI-Integration-Test-Design.md",
        "09-st-test-design":  "UAI-System-Test-Design.md",
        "11-migration":       "UAI-Migration-Plan.md",
        "12-maintenance":     "UAI-Maintenance-Plan.md",
    }
    return mapping.get(folder_name, "")


def list_uai_docs(folder_path: Path) -> list:
    """列出文件夹下所有 UAI-*.md 文档 (主文档 + 补充文档)."""
    return sorted(folder_path.glob("UAI-*.md"))


def render_readme(folder_name: str) -> str:
    folder_path = DOCS / folder_name
    meta = FOLDER_META[folder_name]
    primary = get_primary_doc(folder_name)
    uai_docs = list_uai_docs(folder_path)
    splits = sorted([f for f in folder_path.glob("[0-9][0-9]-*.md")])

    # 文档清单
    doc_lines = []
    for d in uai_docs:
        rel = d.name
        size_kb = round(d.stat().st_size / 1024, 1)
        marker = "**(主)**" if d.name == primary else "**(补充)**"
        doc_lines.append(f"- [`{rel}`]({rel}) — {size_kb} KB {marker}")
    doc_list = "\n".join(doc_lines) if doc_lines else "_（暂无 UAI 文档）_"

    # 拆分文件数
    n_splits = len(splits)
    sub_folders = sorted([d for d in folder_path.iterdir() if d.is_dir()])
    sub_lines = []
    for sf in sub_folders:
        sf_readme = sf / "README.md"
        if sf_readme.exists():
            sub_lines.append(f"- [`{sf.name}/`]({sf.name}/) — 见其 [README]({sf.name}/README.md)")
    sub_list = "\n".join(sub_lines) if sub_lines else ""

    # 构造 README
    content = f"""# {meta['title']}

> **目录**: `docs/{folder_name}/` &nbsp;|&nbsp; **阶段**: {meta['stage']} &nbsp;|&nbsp; **文档 ID**: `{meta['doc_id']}`

## 用途

{meta['purpose']}

## UAI 文档清单

{doc_list}

"""
    if sub_list:
        content += f"""## 子目录

{sub_list}

"""
    if n_splits > 0:
        content += f"""## 拆分文件 (按 §N)

共 **{n_splits}** 个按章节拆分的 md 文件，按 IPA 阶段章节顺序命名 (e.g. `00-document-mgmt.md`, `01-purpose.md`)。本目录下的拆分文件均以 [`{primary}`]({primary}) 为源文档。
"""
    content += f"""
## 上一级

[← docs/](../README.md)
"""
    return content


def main():
    print("Refreshing folder READMEs...")
    for folder_name in FOLDER_META.keys():
        folder_path = DOCS / folder_name
        if not folder_path.exists():
            print(f"  [SKIP] {folder_name}/ (not found)")
            continue
        readme = folder_path / "README.md"
        content = render_readme(folder_name)
        readme.write_text(content, encoding="utf-8")
        print(f"  [OK] {folder_name}/README.md")
    print("DONE.")


if __name__ == "__main__":
    main()
