#!/usr/bin/env python3
"""Generate the GemArc 5D atlas v10.0 FactGraph model.

Outputs (relative to the atlas artifact root):
  docs/14-gemarc-5d-atlas-v10.0/models/architecture.json
  docs/14-gemarc-5d-atlas-v10.0/models/evidence.json

Rules enforced (see docs/14-gemarc-5d-atlas-v10.0/03-model/Canonical-Engineering-Model.md
and 06-truth/Truth-and-Source-Guard.md):
  * Reads ONLY committed content via `git show HEAD:<path>` — never the working tree.
  * `verification = "Implemented"` requires an evidence record carrying
    `path` + `startLine`/`endLine` + `revision` (the HEAD commit SHA).
  * `qualifiedName` is written only when the Rust path is verified
    (`pub mod <name>;` in the parent module file, or the package/binary name in Cargo.toml);
    otherwise it is left empty. No guessing.
  * `domainId` is `"Unknown"` for every node: no source maps components to the
    8 business domains of the design-system palette, and the model spec forbids guessing.
  * Deterministic: sorted keys, stable ordering, no timestamps, no absolute paths.

Known limitations (recorded in the audit, not silently dropped):
  * Only single-line `use` statements are parsed; multi-line `use` blocks are skipped.
  * `use a::{b, c}` is expanded only for first-level lowercase identifiers inside the braces.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
ATLAS = REPO / "docs" / "14-gemarc-5d-atlas-v10.0"
OUT_DIR = ATLAS / "models"

PUB_ITEM = re.compile(r"^\s*pub\s+(?:async\s+)?(?:fn|struct|enum|trait|const|type|static|mod|use)\b")
FN_ITEM = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+\w+")
USE_SIMPLE = re.compile(r"^\s*use\s+(?:(crate)|(uai_core|uai_mock_providers|uai_cli))::([a-z_][a-z0-9_]*)")
USE_BRACE = re.compile(r"^\s*use\s+(?:(crate)|(uai_core|uai_mock_providers|uai_cli))::\{([^}]*)\}")
PATH_DEP = re.compile(r'^([a-z0-9\-]+)\s*=\s*\{\s*path\s*=\s*"\.\./([^"]+)"')
SECTION = re.compile(r"^\[([^\]]+)\]")


def git(*args: str) -> str:
    result = subprocess.run(
        ["git", "-C", str(REPO), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    return result.stdout


def show(path: str) -> str:
    return git("show", f"HEAD:{path}")


def ls(prefix: str) -> list[str]:
    out = git("ls-tree", "-r", "--name-only", "HEAD", "--", prefix)
    return [line for line in out.splitlines() if line.strip()]


REV = git("rev-parse", "HEAD").strip()


def crate_path(name: str) -> str:
    return name.replace("-", "_")


def parse_members() -> list[str]:
    text = show("Cargo.toml")
    block = re.search(r"members\s*=\s*\[(.*?)\]", text, re.S)
    if not block:
        raise SystemExit("workspace members not found in HEAD:Cargo.toml")
    return [m.strip().strip('"') for m in block.group(1).split(",") if m.strip()]


def parse_manifest(crate: str) -> dict:
    """Section-aware parse of a crate manifest at HEAD."""
    text = show(f"{crate}/Cargo.toml")
    lines = text.splitlines()
    section = ""
    package = None
    bin_name = None
    deps: list[tuple[str, str]] = []
    for line in lines:
        sec = SECTION.match(line)
        if sec:
            section = sec.group(1)
            continue
        m = re.match(r"^name\s*=\s*\"([^\"]+)\"", line)
        if m:
            if section == "package" and package is None:
                package = m.group(1)
            elif section.startswith("bin") and bin_name is None:
                bin_name = m.group(1)
            continue
        if section == "dependencies":
            d = PATH_DEP.match(line)
            if d:
                deps.append((d.group(1), d.group(2)))
    return {
        "package": package,
        "bin": bin_name,
        "pathDeps": deps,
        "lineCount": len(lines),
    }


def module_path(crate: str, path: str) -> str | None:
    """Rust module path for a source file, or None when the file is a crate root."""
    if path in (f"{crate}/src/lib.rs", f"{crate}/src/main.rs"):
        return None
    if path.startswith(f"{crate}/src/"):
        rel = path[len(f"{crate}/src/") :]
    elif path.startswith(f"{crate}/tests/"):
        rel = path[len(f"{crate}/tests/") :]
    else:
        return None
    if rel.endswith(".rs"):
        rel = rel[: -len(".rs")]
    parts = rel.split("/")
    if parts[-1] == "mod":
        parts = parts[:-1]
    return "::".join(parts)


def use_targets(line: str) -> list[tuple[str, str]]:
    """(crate_key, module) pairs referenced by a single-line `use` statement.

    crate_key is the crate directory name (e.g. `uai-core`) or the current crate for `crate::`.
    """
    out: list[tuple[str, str]] = []
    m = USE_SIMPLE.match(line)
    if m:
        out.append((m.group(1) or m.group(2), m.group(3)))
        return out
    m = USE_BRACE.match(line)
    if m:
        for item in m.group(3).split(","):
            item = item.strip()
            ident = re.match(r"^([a-z_][a-z0-9_]*)$", item)
            if ident:
                out.append((m.group(1) or m.group(2), ident.group(1)))
    return out


class Evidence:
    def __init__(self) -> None:
        self.records: dict[str, dict] = {}

    def add(
        self,
        ev_id: str,
        path: str,
        start_line: int,
        end_line: int,
        kind: str,
        note: str,
        lines: list[int] | None = None,
    ) -> str:
        if ev_id in self.records:
            return ev_id
        rec = {
            "id": ev_id,
            "evidenceKind": kind,
            "path": path,
            "startLine": start_line,
            "endLine": end_line,
            "revision": REV,
            "note": note,
        }
        if lines:
            rec["lines"] = sorted(lines)
        self.records[ev_id] = rec
        return ev_id


def main() -> int:
    members = parse_members()
    ev = Evidence()
    nodes: list[dict] = []
    edges: list[dict] = []

    crate_info: dict[str, dict] = {}
    for crate in members:
        crate_info[crate] = {
            "manifest": parse_manifest(crate),
            "files": [p for p in ls(crate) if p.endswith(".rs")],
        }

    def crate_node_id(crate: str) -> str:
        return f"NODE-CRATE-{crate}"

    def module_node_id(crate: str, mod: str) -> str:
        return f"NODE-MOD-{crate}::{mod}"

    pub_mods: dict[str, set[str]] = {}
    for crate in members:
        for path in crate_info[crate]["files"]:
            if path.endswith("lib.rs") or path.endswith("mod.rs"):
                pub_mods[path] = set(
                    re.findall(r"^\s*pub\s+mod\s+([a-z_][a-z0-9_]*)\s*;", show(path), re.M)
                )

    def qualified_module(crate: str, mod: str) -> str:
        """`crate::a::b` only when every segment is a verified `pub mod`."""
        segments = mod.split("::")
        root = f"{crate}/src/lib.rs"
        if root not in pub_mods or segments[0] not in pub_mods[root]:
            return ""
        for depth in range(1, len(segments)):
            candidate = f"{crate}/src/{'/'.join(segments[:depth])}/mod.rs"
            if candidate not in pub_mods or segments[depth] not in pub_mods[candidate]:
                return ""
        return f"{crate_path(crate)}::{mod}"

    # ---- crate nodes ------------------------------------------------------------
    for crate in members:
        info = crate_info[crate]
        manifest = info["manifest"]
        root = next(
            (p for p in info["files"] if p in (f"{crate}/src/lib.rs", f"{crate}/src/main.rs")),
            None,
        )
        evidence_ids: list[str] = []
        if root:
            n = len(show(root).splitlines())
            evidence_ids.append(
                ev.add(f"EV-FILE-{root}", root, 1, n, "SourceCode", f"crate root file at HEAD ({n} lines)")
            )
            if manifest["bin"]:
                qualified = crate_path(manifest["bin"])
                basis = "binary crate path from Cargo.toml [[bin]] name"
            else:
                qualified = crate_path(manifest["package"] or crate)
                basis = "library crate path from Cargo.toml package name"
        else:
            for path in sorted(info["files"]):
                n = len(show(path).splitlines())
                evidence_ids.append(
                    ev.add(
                        f"EV-FILE-{path}",
                        path,
                        1,
                        n,
                        "SourceCode",
                        f"integration test target at HEAD ({n} lines)",
                    )
                )
            qualified = ""
            basis = "test-only package: no lib/bin target, so no crate path is asserted"

        nodes.append(
            {
                "id": crate_node_id(crate),
                "kind": "module",
                "name": manifest["package"] or crate,
                "qualifiedName": qualified,
                "domainId": "Unknown",
                "properties": {
                    "entity": "crate",
                    "manifest": f"{crate}/Cargo.toml",
                    "manifestLineCount": manifest["lineCount"],
                    "sourceFileCount": len(info["files"]),
                    "revision": REV,
                    "qualifiedNameBasis": basis,
                },
                "verification": "Implemented",
                "evidenceIds": evidence_ids,
            }
        )

    # ---- module nodes -----------------------------------------------------------
    for crate in members:
        for path in sorted(crate_info[crate]["files"]):
            mod = module_path(crate, path)
            if mod is None:
                continue
            lines = show(path).splitlines()
            pub_lines = [i + 1 for i, line in enumerate(lines) if PUB_ITEM.match(line)]
            fn_lines = [i + 1 for i, line in enumerate(lines) if FN_ITEM.match(line)]
            is_test = "/tests/" in path
            substance = fn_lines if is_test else pub_lines
            ev_id = ev.add(
                f"EV-FILE-{path}",
                path,
                1,
                len(lines),
                "SourceCode",
                f"module file at HEAD ({len(lines)} lines, {len(pub_lines)} pub items, {len(fn_lines)} fn items)",
            )
            nodes.append(
                {
                    "id": module_node_id(crate, mod),
                    "kind": "module",
                    "name": mod,
                    "qualifiedName": "" if is_test else qualified_module(crate, mod),
                    "domainId": "Unknown",
                    "parentId": crate_node_id(crate),
                    "properties": {
                        "entity": "integration-test" if is_test else "module",
                        "path": path,
                        "lineCount": len(lines),
                        "pubItemCount": len(pub_lines),
                        "fnItemCount": len(fn_lines),
                        "firstItemLine": substance[0] if substance else None,
                        "revision": REV,
                    },
                    "verification": "Implemented" if substance else "Designed",
                    "evidenceIds": [ev_id],
                }
            )

    # ---- crate dependency edges -------------------------------------------------
    for crate in members:
        manifest = crate_info[crate]["manifest"]
        for _dep_name, dep_path in sorted(manifest["pathDeps"]):
            dep_crate = dep_path.rstrip("/").split("/")[-1]
            if dep_crate not in members:
                continue
            dep_crate_path = crate_path(dep_crate)
            hits: dict[str, list[int]] = {}
            for path in sorted(crate_info[crate]["files"]):
                for i, line in enumerate(show(path).splitlines()):
                    if re.match(rf"^\s*use\s+{dep_crate_path}::", line) or re.match(
                        rf"^\s*use\s+{dep_crate_path}\s*;", line
                    ):
                        hits.setdefault(path, []).append(i + 1)
            edge_id = f"EDGE-DEP-{crate}-to-{dep_crate}"
            if not hits:
                edges.append(
                    {
                        "id": edge_id,
                        "sourceId": crate_node_id(crate),
                        "targetId": crate_node_id(dep_crate),
                        "type": "depends_on",
                        "directed": True,
                        "properties": {
                            "declaredIn": f"{crate}/Cargo.toml",
                            "observedUseFiles": 0,
                            "observedUseLines": 0,
                            "revision": REV,
                        },
                        "verification": "Designed",
                        "evidenceIds": [
                            ev.add(
                                f"EV-MANIFEST-{crate}-dep-{dep_crate}",
                                f"{crate}/Cargo.toml",
                                1,
                                manifest["lineCount"],
                                "Manifest",
                                f"path dependency on {dep_crate} declared; no `use {dep_crate_path}::` at HEAD",
                            )
                        ],
                    }
                )
                continue
            ev_ids = []
            for path, hit_lines in sorted(hits.items()):
                ev_ids.append(
                    ev.add(
                        f"EV-USE-{crate}-to-{dep_crate}-{path}",
                        path,
                        min(hit_lines),
                        max(hit_lines),
                        "SourceCode",
                        f"`use {dep_crate_path}::` occurrences in {path}",
                        hit_lines,
                    )
                )
            edges.append(
                {
                    "id": edge_id,
                    "sourceId": crate_node_id(crate),
                    "targetId": crate_node_id(dep_crate),
                    "type": "depends_on",
                    "directed": True,
                    "properties": {
                        "declaredIn": f"{crate}/Cargo.toml",
                        "observedUseFiles": len(hits),
                        "observedUseLines": sum(len(v) for v in hits.values()),
                        "revision": REV,
                    },
                    "verification": "Implemented",
                    "evidenceIds": ev_ids,
                }
            )

    # ---- module use edges (including crate root files) --------------------------
    module_ids = {n["id"] for n in nodes}
    for crate in members:
        for path in sorted(crate_info[crate]["files"]):
            src_mod = module_path(crate, path)
            src_id = module_node_id(crate, src_mod) if src_mod else crate_node_id(crate)
            src_label = f"{crate}::{src_mod}" if src_mod else f"{crate}-root"
            targets: dict[tuple[str, str], list[int]] = {}
            for i, line in enumerate(show(path).splitlines()):
                for crate_key, mod in use_targets(line):
                    key_crate = crate if crate_key == "crate" else crate_key.replace("_", "-")
                    if key_crate not in members:
                        continue
                    targets.setdefault((key_crate, mod), []).append(i + 1)
            for (t_crate, t_mod), hit_lines in sorted(targets.items()):
                target_id = module_node_id(t_crate, t_mod)
                if target_id not in module_ids or target_id == src_id:
                    continue
                edges.append(
                    {
                        "id": f"EDGE-USES-{src_label}-to-{t_crate}::{t_mod}",
                        "sourceId": src_id,
                        "targetId": target_id,
                        "type": "uses",
                        "directed": True,
                        "properties": {
                            "occurrenceCount": len(hit_lines),
                            "revision": REV,
                        },
                        "verification": "Implemented",
                        "evidenceIds": [
                            ev.add(
                                f"EV-USE-{src_label}-to-{t_crate}::{t_mod}",
                                path,
                                min(hit_lines),
                                max(hit_lines),
                                "SourceCode",
                                f"`use` of {t_crate}::{t_mod} in {path}",
                                hit_lines,
                            )
                        ],
                    }
                )

    # ---- write ------------------------------------------------------------------
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    architecture = {
        "model": "FactGraph",
        "spec": "G5D10-MDL-001 v10.0 §2",
        "revision": REV,
        "generatedFrom": "HEAD via `git show HEAD:<path>`; working tree not read",
        "generator": "scripts/gen_atlas_architecture.py",
        "nodes": sorted(nodes, key=lambda n: n["id"]),
        "edges": sorted(edges, key=lambda e: e["id"]),
    }
    evidence_doc = {
        "model": "Evidence",
        "spec": "G5D10-MDL-001 v10.0 §1 (record type); field set defined by the generator",
        "revision": REV,
        "generator": "scripts/gen_atlas_architecture.py",
        "records": sorted(ev.records.values(), key=lambda r: r["id"]),
    }
    (OUT_DIR / "architecture.json").write_text(
        json.dumps(architecture, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    (OUT_DIR / "evidence.json").write_text(
        json.dumps(evidence_doc, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    print(f"revision {REV}")
    print(f"nodes {len(nodes)} / edges {len(edges)} / evidence {len(ev.records)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
