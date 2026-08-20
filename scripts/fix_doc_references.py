#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
fix_doc_references.py — 批量修正所有 .md 文件中的 `docs/UAI-XXX.md` 路径引用。

新位置:
  docs/UAI-XXX.md          →  docs/0X-folder/UAI-XXX.md
  ../UAI-XXX.md (跨 folder) → ../0X-other-folder/UAI-XXX.md (但实际很少见, 多数用 doc ID)
"""

from pathlib import Path

# ============================================================
# 文件名 -> 目标 folder 映射
# ============================================================
FILE_MAPPING = {
    "UAI-Requirements-Definition.md":       "01-requirements",
    "UAI-Basic-Design.md":                 "02-basic-design",
    "UAI-Detailed-Design.md":              "03-detailed-design",
    "UAI-PoC-Development-Plan.md":         "04-poc-plan",
    "UAI-Deployment-Plan.md":              "05-deployment",
    "UAI-Mock-Test-Project-Design.md":     "06-mock-testing",
    "UAI-Unit-Test-Design.md":             "07-ut-test-design",
    "UAI-Integration-Test-Design.md":      "08-it-test-design",
    "UAI-System-Test-Design.md":           "09-st-test-design",
    "UAI-Technology-Selection.md":         "02-basic-design",
    "UAI-Architecture-Decision-Records.md": "02-basic-design",
    "UAI-Data-Dictionary.md":               "03-detailed-design",
    "UAI-Error-Code-Catalog.md":            "03-detailed-design",
    "UAI-Coding-Standards.md":              "04-poc-plan",
    "UAI-CI-CD-Pipeline.md":                "04-poc-plan",
    "UAI-Pre-Implementation-QA.md":         "04-poc-plan",
    "UAI-Operations-Runbook.md":            "05-deployment",
    "UAI-Migration-Plan.md":                "11-migration",
    "UAI-Maintenance-Plan.md":              "12-maintenance",
    "UAI-Project-Workflow.md":              "00-project-mgmt",
    "UAI-Risk-Register.md":                 "00-project-mgmt",
    "UAI-Quality-Plan.md":                  "00-project-mgmt",
    "UAI-Changelog.md":                     "00-project-mgmt",
    "UAI-Documents-Inventory.md":           "00-project-mgmt",
}

# 搜索范围
SEARCH_ROOTS = [
    Path(r"D:\Rigin\README.md"),
    Path(r"D:\Rigin\docs"),
]


def update_references_in_file(md_file: Path) -> int:
    """更新单个 .md 文件中的所有 UAI 文档引用."""
    try:
        content = md_file.read_text(encoding="utf-8")
    except (UnicodeDecodeError, FileNotFoundError, PermissionError):
        return 0
    new_content = content
    updates = 0
    for filename, target_folder in FILE_MAPPING.items():
        # 模式 1: docs/UAI-X.md  (在根 README 或 docs/ 顶层 README 中)
        old1 = f"docs/{filename}"
        new1 = f"docs/{target_folder}/{filename}"
        if old1 in new_content:
            new_content = new_content.replace(old1, new1)
            updates += 1
        # 模式 2: ../docs/UAI-X.md (在子文件夹 README 中, 不太常见)
        old2 = f"../docs/{filename}"
        new2 = f"../docs/{target_folder}/{filename}"
        if old2 in new_content:
            new_content = new_content.replace(old2, new2)
            updates += 1
    if new_content != content:
        md_file.write_text(new_content, encoding="utf-8")
        return 1
    return 0


def main():
    total_files = 0
    total_updates = 0
    files = []
    for root in SEARCH_ROOTS:
        if root.is_file():
            files.append(root)
        else:
            files.extend(root.rglob("*.md"))
    for md_file in files:
        if "scripts" in str(md_file):
            continue
        result = update_references_in_file(md_file)
        total_files += 1
        total_updates += result
    print(f"Scanned: {total_files} files")
    print(f"Updated: {total_updates} files")


if __name__ == "__main__":
    main()
