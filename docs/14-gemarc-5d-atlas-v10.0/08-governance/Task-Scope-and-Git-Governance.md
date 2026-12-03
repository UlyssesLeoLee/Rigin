# §08. タスク境界と Git 治理 (Task Scope and Git Governance)

> 📄 **文档 ID**: `G5D10-GOV-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作成者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [産物契約](../07-delivery/Artifact-Contract-and-Build-Phases.md) ｜ ➡️ [デザインシステム契約](../09-design-system/Design-System-Contract.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。`task_scope`・`git_governance`・未授権行為を規定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

本書は**やってよいこと**を定める。読者：全員。

---

## 1. `task_scope`

| 字段 | v10 の値 | 実効 |
|---|---|---|
| `kind` | `DESIGN_ATLAS_ONLY` | 図集と資料のみ |
| `build_target_product` | `false` | 対象製品の実装はしない |
| `deploy_target_product` | `false` | 配置しない |
| `actual_target_technology_only` | `true` | **実際に記入された目標技術スタックだけ**を扱う |

**重要**：`actual_target_technology_only: true` は
「CRM / Flutter / Rust / LINE 等を**無関係に持ち込まない**」ことを意味する。
Rigin は **Rust** プロジェクトであり、これは `actual_target_technology_only` に反しない。
**ただし Rust 靶の Functional design は本資料セットの中心であり、Cargo.toml の宣言だけが根拠ではない。**

## 2. `git_governance`

| 字段 | v10 の値 | 本輪の実効 |
|---|---|---|
| `work_branch` | `""` | 分岐を作らない |
| `merge_target` | `""` | 統廃合先を指定しない |
| `final_checkout_branch` | `""` | 最終ブランチを固定しない |
| `allow_local_commit` | `false` | **ローカル commit をしない** |
| `allow_push` | `false` | push しない |
| `allow_merge` | `false` | merge しない |

**結果**：本資料セットは作業ツリー上の**未コミット**の状態に留まる。
`git status --porcelain` の実測は
`?? docs/13-gemarc-5d-atlas-v9.0/` と `?? docs/14-gemarc-5d-atlas-v10.0/` のみ。

## 3. 未授権行為（`no_unauthorized`）

| 行為 | 本輪 |
|---|---|
| Push | **未実施** |
| Merge | **未実施** |
| Deployment | **未実施** |
| Production modification | **未実施** |
| Secret disclosure | **未実施**（キーは一切記録していない） |

## 4. 协作規則（`collaboration`）

| 項目 | 規定 | 本輪 |
|---|---|---|
| Preflight | Git 状態・作業ツリー・権限・ブランチ・HEAD を**先に読む** | 実施（[出典台帳 §1.1](../00-source/Source-and-Revision-Ledger.md)） |
| ファイル独占 | 多 Agent はディレクトリ / ファイル単位で**排他** | 本輪は単一 Agent |
| Checkpoints | 各段階で作業ログと中間成果、該当テストの実行、WIP 更新 | 本輪は成果物と QA 記録 |
| Local commit | **明確な授権と隔離作業ブランチがある場合のみ** | 授権なし → 未実施 |
| Resume file | `.claude/memory/working/WORK_IN_PROGRESS.md` | **未作成**（v10 の任意規定。該当なし） |

## 5. `generated_policy`

| 規則 | 適用 |
|---|---|
| 生成された `index.html` / `dist` / `results.json` は**構築産物**とし、**デフォルトで commit しない** | 本輪は生成物 0 個 |
| 追跡が必要な場合は**明確な公開方針**の下で行う | 未実施 |

## 6. `uq_hook`

| 規則 | 本輪 |
|---|---|
| 適用される品質規則を**遵守**する | 本資料セットはリポジトリの文書体裁（`§0` 構造、`UAI-*` 参照）に準拠 |
| 豁免は**書面的承認と代替門禁**が必要で、**「適用外」を既定にしてはならない** | 豁免 0 件 |

## 7. 検収チェックリスト

- [ ] `allow_*` が `false` であることを前提に作業したか
- [ ] commit をしていないか
- [ ] 他人の未コミット内容を上書きしていないか（追跡済み変更 0 件を確認）
- [ ] 秘密値を記録していないか
- [ ] 「無関係な技術スタックの持ち込み」をしていないか

## 8. 関連文書

- [G5D10-DEL-001 産物契約](../07-delivery/Artifact-Contract-and-Build-Phases.md)
- [G5D10-SRC-001 出典台帳](../00-source/Source-and-Revision-Ledger.md)