#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
reorganize_docs.py — 把 24 份 UAI-*.md 文档按 IPA 阶段归类到 docs/ 下的子文件夹。

设计原则：
  - 11 份"原 10" 文档: 进入对应 01-09 主阶段文件夹 (与原 split 文件共存)
  - 13 份"新增 11" 文档: 按其所属 IPA 阶段归类 (横切 → 00-project-mgmt)
  - 10-technology-selection/ 合并到 02-basic-design/20-technology-selection/
  - 全部 split 文件的 `../UAI-XXX.md` 引用统一修正
  - 幂等: 重新运行 = 无操作 (但仍会刷新 README)
"""

import shutil
import sys
from pathlib import Path

DOCS = Path(r"D:\Rigin\docs")

# ============================================================
# 1) 文档 -> 目标文件夹
# ============================================================
FILE_MAPPING = {
    # 10 份原始文档 -> 主阶段文件夹
    "UAI-Requirements-Definition.md":       "01-requirements",
    "UAI-Basic-Design.md":                 "02-basic-design",
    "UAI-Detailed-Design.md":              "03-detailed-design",
    "UAI-PoC-Development-Plan.md":         "04-poc-plan",
    "UAI-Deployment-Plan.md":              "05-deployment",
    "UAI-Mock-Test-Project-Design.md":     "06-mock-testing",
    "UAI-Unit-Test-Design.md":             "07-ut-test-design",
    "UAI-Integration-Test-Design.md":      "08-it-test-design",
    "UAI-System-Test-Design.md":           "09-st-test-design",
    "UAI-Technology-Selection.md":         "02-basic-design",  # 合并到 02

    # 11 份新增综合管理文档 -> 对应阶段 / 横切文件夹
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

# ============================================================
# 2) 阶段文件夹 -> 主文档 (用于修正 split 文件 `../UAI-XXX.md` 引用)
# ============================================================
FOLDER_TO_PRIMARY_DOC = {
    "01-requirements":        "UAI-Requirements-Definition.md",
    "02-basic-design":        "UAI-Basic-Design.md",
    "03-detailed-design":     "UAI-Detailed-Design.md",
    "04-poc-plan":            "UAI-PoC-Development-Plan.md",
    "05-deployment":          "UAI-Deployment-Plan.md",
    "06-mock-testing":        "UAI-Mock-Test-Project-Design.md",
    "07-ut-test-design":      "UAI-Unit-Test-Design.md",
    "08-it-test-design":      "UAI-Integration-Test-Design.md",
    "09-st-test-design":      "UAI-System-Test-Design.md",
}

# 跨文件夹引用 (从 -> 到, 相对路径)
# 当 split 文件引用其他 folder 的原始文档时, `../UAI-X.md` 仍然有效 (因为兄弟文件夹都在 docs/ 下)
# 但当引用 "UAI-X.md" (无 ../) 时, 需要替换为相对路径


# ============================================================
# 3) 通用文档 → 路径前缀
# ============================================================
# 任何文档现在都在某个子文件夹中, 顶层 docs/ 没有 UAI-*.md 了
# 所以引用 `docs/UAI-X.md` 或 `UAI-X.md` (无路径) 都需更新

# 在 split 文件中, 通常的引用形式是 `../UAI-X.md`
# 同一文件夹下, 应改为 `UAI-X.md` (去掉 ../)
# 跨文件夹引用, 形式如 `../02-basic-design/UAI-X.md` (但实际很少见, 多数是 doc ID 形式)

# 在根 README.md 和其他顶层 doc 中, 引用形式是 `docs/UAI-X.md`
# 需要改为 `docs/0X-folder/UAI-X.md`


def move_files():
    """把 24 份 UAI-*.md 移动到目标文件夹."""
    moved = 0
    for filename, target_folder in FILE_MAPPING.items():
        src = DOCS / filename
        if not src.exists():
            continue  # 已经在目标位置, 跳过
        dst_folder = DOCS / target_folder
        dst_folder.mkdir(parents=True, exist_ok=True)
        dst = dst_folder / filename
        if dst.exists():
            continue
        shutil.move(str(src), str(dst))
        print(f"  [MOVE] {filename} -> {target_folder}/")
        moved += 1
    return moved


def merge_10_into_02():
    """把 10-technology-selection/ 合并到 02-basic-design/20-technology-selection/."""
    src_10 = DOCS / "10-technology-selection"
    if not src_10.exists():
        return False
    dst_20 = DOCS / "02-basic-design" / "20-technology-selection"
    if dst_20.exists():
        shutil.rmtree(dst_20)
    shutil.move(str(src_10), str(dst_20))
    print(f"  [MERGE] 10-technology-selection/ -> 02-basic-design/20-technology-selection/")
    return True


def update_split_references():
    """更新所有 split 文件中 `../UAI-XXX.md` 形式的引用, 改为相对路径."""
    updates = 0
    for folder, primary_doc in FOLDER_TO_PRIMARY_DOC.items():
        folder_path = DOCS / folder
        if not folder_path.exists():
            continue
        for md_file in folder_path.rglob("*.md"):
            # 跳过原始文档和 README
            if md_file.name == primary_doc or md_file.name == "README.md":
                continue
            # 跳过嵌套子文件夹中的 README
            rel = md_file.relative_to(folder_path)
            if "README.md" in rel.parts:
                continue
            try:
                content = md_file.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue
            new_content = content
            # 同文件夹的原始文档: ../UAI-X.md -> UAI-X.md
            for other_folder, other_doc in FOLDER_TO_PRIMARY_DOC.items():
                old_ref = f"../{other_doc}"
                if other_folder == folder:
                    # 同文件夹, 去掉 ../
                    new_ref = other_doc
                else:
                    # 跨文件夹, 保留 ../ 但加子文件夹前缀
                    # 实际 split 文件中很少引用其他 folder 的原始文档, 多数用 doc ID (UAI-XXX-001)
                    # 如果有, 保持 ../ 即可 (兄弟文件夹)
                    new_ref = old_ref
                new_content = new_content.replace(old_ref, new_ref)
            if new_content != content:
                md_file.write_text(new_content, encoding="utf-8")
                updates += 1
    return updates


def update_20_subfolder_references():
    """更新 02-basic-design/20-technology-selection/ 中的 split 引用."""
    folder = DOCS / "02-basic-design" / "20-technology-selection"
    if not folder.exists():
        return 0
    primary_doc = "UAI-Technology-Selection.md"
    # 20-technology-selection/ 在 02-basic-design/ 下
    # split 文件引用 ../UAI-Technology-Selection.md (上一层 = 02-basic-design/)
    # 实际位置是 02-basic-design/UAI-Technology-Selection.md
    # 所以 ../UAI-Technology-Selection.md 仍然有效 (上一层 = 02-basic-design/)
    # 不需要修改
    return 0


def create_blank_readmes():
    """为新文件夹 (00, 11, 12) 创建空 README.md."""
    new_folders = [
        ("00-project-mgmt", "项目综合管理（横切）", "工作流 / 风险 / QA / Changelog / Inventory / 实施前 QA"),
        ("11-migration",    "迁移（V1+ 阶段）",     "V1+ 客户方迁移计划 (PoC 阶段不实施)"),
        ("12-maintenance",  "维护（V1+ 阶段）",     "V1+ 系统维护计划 (PoC 阶段不实施)"),
    ]
    for folder, title, desc in new_folders:
        path = DOCS / folder / "README.md"
        if path.exists():
            continue
        # 列出该文件夹下的 UAI-*.md
        folder_path = DOCS / folder
        uai_docs = sorted(folder_path.glob("UAI-*.md"))
        doc_list = "\n".join(
            f"- [`{d.name}`]({d.name})" for d in uai_docs
        )
        if not doc_list:
            doc_list = "_（暂无文档）_"
        content = f"""# {title}

> **目录**: `docs/{folder}/` &nbsp;|&nbsp; **状态**: { 'PoC 阶段使用' if 'project-mgmt' in folder or 'poc' in folder else 'V1+ 占位' }

## 用途

{desc}

## 文档清单

{doc_list}

## 关联 IPA 阶段

"""
        if "00" in folder:
            content += "- 横切（Phase 127-144: 品质管理 / 项目管理）\n- 全阶段贯穿"
        elif "11" in folder:
            content += "- Phase 96-101: 導入プロセス / 移行 (V1+ 推迟)"
        elif "12" in folder:
            content += "- Phase 118-126: 保守プロセス (V1+ 推迟)"
        path.write_text(content, encoding="utf-8")
        print(f"  [README] {folder}/README.md")


def update_root_readme():
    """更新根 README.md 中的文档目录树."""
    root_readme = DOCS.parent / "README.md"
    if not root_readme.exists():
        return
    content = root_readme.read_text(encoding="utf-8")
    # 简单的目录树替换: 找 ```` ``` ```` 块
    # 这里只更新与 docs/ 顶层相关的描述
    # 实际目录树在 README.md 中, 我们留给用户后续更新
    # 这里只做最小的修正: 不修改 README.md 内容, 由用户决定


def main():
    print("=" * 60)
    print("UAI Docs Reorganization")
    print("=" * 60)

    print("\n[1/4] Move files into stage folders...")
    n_move = move_files()
    print(f"  -> {n_move} files moved")

    print("\n[2/4] Merge 10-technology-selection/ into 02-basic-design/...")
    merged = merge_10_into_02()
    if merged:
        print("  -> Merged")

    print("\n[3/4] Update split file references...")
    n_refs = update_split_references()
    n_refs += update_20_subfolder_references()
    print(f"  -> {n_refs} files updated")

    print("\n[4/4] Create README for new folders...")
    create_blank_readmes()

    print("\n" + "=" * 60)
    print("DONE.")
    print("=" * 60)


if __name__ == "__main__":
    main()
