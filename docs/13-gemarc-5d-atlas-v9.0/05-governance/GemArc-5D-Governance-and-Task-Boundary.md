# §5. 治理とタスク境界 (Governance and Task Boundary)

> 📄 **文档 ID**: `G5D-GOV-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [04-output 出力コントラクト](../04-output/GemArc-5D-Atlas-Output-Contract.md) ｜ ➡️ [06-i18n 言語マトリクス](../06-i18n/GemArc-5D-Language-Matrix.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。`task` / `git_delivery` / `execution_environment` / `governance` を登記 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v9.0 | 上位依拠 |
| G5D-GRD-001 | 借用境界ガード | 相互参照（治理項の実行） |
| G5D-OUT-001 | 出力コントラクト | 下流 |

## 0.4 適用範囲と読者

本書は**何をやってよいか**を規定する。設計の内容ではなく、実行の境界である。
読者：全員。特に自動化された作業を行う担当者は §2 と §5 を必ず確認する。

---

## 1. `task` — タスク種別と禁止事項

| 字段 | 値 | 実効 |
|---|---|---|
| `kind` | `DESIGN_ATLAS_ONLY` | **設計資料のみ**runs。製品アプリの実装はしない |
| `issue_title_prefix` | `图集` | 起票・議題の題名接頭辞 |
| `allow_app_implementation` | `false` | アプリ実装・コード生成は禁止 |
| `allow_production_deployment` | `false` | 本番への配置は禁止 |
| `allow_remote_push` | `false` | リモートへの push は禁止 |
| `allow_git_merge` | `false` | merge は禁止 |

**4 つの `allow_*` がすべて `false`** であることは、本フェーズが「読む・書く（資料内）・記録する」に
限定されることを意味する。外部への副作用を伴う操作はすべて対象外。

## 2. `git_delivery` — 成果物の納め方

| 字段 | 値 | 実効 |
|---|---|---|
| `work_branch` | `""` | 分岐を作らない |
| `merge_target` | `""` | 統廃合先を指定しない |
| `final_checkout_branch` | `""` | 最終ブランチを固定しない |
| `commit_after_phase` | `false` | フェーズ終わりの自動 commit をしない |
| `push` | `false` | push しない |
| `merge` | `false` | merge しない |

**結果**：本資料セットは作業ツリー上に**未 commit の状態**で存在する。
利用者からの明示指示があった場合に限り commit する（[§5](#5-逸脱時の処理)）。

## 3. `execution_environment` — 実行環境

| 字段 | 値 | 帰結 |
|---|---|---|
| `preferred_browser` | `Chromium/Edge` | 図集の表示確認はこの 2 系統で行う |
| `require_direct_file_open` | `true` | `file://` で直接開くこと（サーバ必須の方式は不可） |
| `npm_allowed_for_development` | `true` | 開発工程で npm を使ってよい |
| `npm_required_for_reader` | `false` | 閲覧者は npm を要しない |
| `offline_core_required` | `true` | 中核機能はオフラインで完結すること |

`offline_core_required: true` は [D5](../02-dimensions/GemArc-5D-D5-Technology-Solution.md) の
採用判断に直結し、[OUT §5](../04-output/GemArc-5D-Atlas-Output-Contract.md) のビルド条件そのものになる。

## 4. `governance` — 治理項

| 字段 | 値 | 実効 |
|---|---|---|
| `uq_guard` | `inherit_enforced_rules` | 既存のリポジトリ規約を**継承して強制**する。緩めない |
| `reviewer_approval_for_exemption` | `false` | **例外承認の経路が閉じて**いる。guard を弱める裁定はできない |
| `allow_hypothetical_demo_without_sources` | `true` | 出典のない仮想デモは**許可**される（ただし §5 の表示義務がある） |
| `keep_unresolved_in_backlog` | `true` | 未解決項目は**バックログに残す**。握りつぶさない |

### 4.1 仮想デモの表示義務

`allow_hypothetical_demo_without_sources: true` は、**出典を要求しないデモを許す**という設定であり、
**出典を捏造する許可ではない**。仮想のものは必ず次のように表示する。

- 見出しまたは札に `[HYPOTHETICAL]` を付す
- 出典欄は `N/A（hypo）` と書き、`evidence` に**実在しないパスを書かない**
- 借用カードとして数えない（[guard §5](../03-guard/GemArc-5D-Borrow-Guard.md)）

## 5. 逸脱時の処理

| 逸脱 | 処理 |
|---|---|
| 資料の外へ変更を加える必要が生じた | 変更せず [BACKLOG](../BACKLOG.md) に送る |
| guard と既存規約が衝突した | **厳しい方**を適用し、衝突を BACKLOG に記録する |
| commit / push / merge が必要になった | 単独では実行しない。利用者の明示指示を待つ |
| 未解決項目を「解決済み」にしたくなった | 不可。`keep_unresolved_in_backlog: true` に従い BACKLOG に留める |

## 6. 本フェーズの実施記録

| 項目 | 実施状況 |
|---|---|
| 資料の作成 | 実施。`docs/13-gemarc-5d-atlas-v9.0/` に 15 文書を新規作成 |
| 借用カードの生成 | **0 件**。参照元が 0 件のため（[INP §3](../01-input/GemArc-5D-Input-Profile.md)） |
| 図集のビルド | **未実施**。`allow_app_implementation: false` かつ描画対象なし |
| commit / push / merge | **未実施**。§2 のとおり作業ツリー上のみ |
| 未解決項の記録 | 実施。[BACKLOG](../BACKLOG.md) に 8 件 |

## 7. 検収チェックリスト

- [ ] 4 つの `allow_*` が `false` であることを前提に作業したか
- [ ] commit をしていないか（§2）
- [ ] 仮想デモに `[HYPOTHETICAL]` を付けたか（§4.1）
- [ ] 未解決項目を BACKLOG に残したか
- [ ] 既存の広範な規約を緩めていないか（§4 の `uq_guard`）

## 8. 関連文書

- [G5D-GRD-001 借用境界ガード](../03-guard/GemArc-5D-Borrow-Guard.md)
- [G5D-OUT-001 出力コントラクト](../04-output/GemArc-5D-Atlas-Output-Contract.md)
- [BACKLOG.md](../BACKLOG.md) — 未解決項
