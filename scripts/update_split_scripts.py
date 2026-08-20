#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
update_split_scripts.py — 同步更新 split_docs.py 和 generate_index.py 中的 src 路径,
使其指向新位置的 UAI 文档 (在子文件夹中).
"""

import re
from pathlib import Path

# 文件名 -> 目标 folder 映射 (与 reorganize_docs.py 一致)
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
}

SCRIPTS = [
    Path(r"D:\Rigin\scripts\split_docs.py"),
    Path(r"D:\Rigin\scripts\generate_index.py"),
]


def update_script(script: Path) -> int:
    content = script.read_text(encoding="utf-8")
    new_content = content
    updates = 0
    for filename, target_folder in FILE_MAPPING.items():
        old = f'"src": "{filename}",'
        new = f'"src": "{target_folder}/{filename}",'
        if old in new_content:
            new_content = new_content.replace(old, new)
            updates += 1
    if new_content != content:
        script.write_text(new_content, encoding="utf-8")
    return updates


def main():
    for s in SCRIPTS:
        n = update_script(s)
        print(f"  {s.name}: {n} src paths updated")


if __name__ == "__main__":
    main()
