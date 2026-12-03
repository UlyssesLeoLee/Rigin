# §1. 入力プロファイル (Input Profile)

> 📄 **文档 ID**: `G5D-INP-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [README](../README.md) ｜ ⬅️ [00-reference 参照リンク索引](../00-reference/GemArc-5D-Reference-Index.md) ｜ ➡️ [D1 レイアウト](../02-dimensions/GemArc-5D-D1-Layout.md)

---

## 0.1 改訂履歴

| 版本 | 日期 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。`project_input` / `product_to_design` の全スロットを現況のまま登記し、空入力時モード判定表を定義 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| G5D-REF-001 | 参照リンク索引 | 上流（入力の入口） |
| G5D-GRD-001 | 借用境界ガード | 横切 |
| G5D-OUT-001 | 出力コントラクト | 下流 |

## 0.4 適用範囲と読者

本書は「何が図集に入る入力か」を確定し、**入力が空のときに図集をどのモードで据えるか**を判定する。
読者：図集ビルド担当、レビュー委員長。

---

## 1. `project_input` 現況

| フィールド | spec の値 | 実効値 | 状態 | 備考 |
|---|---|---|---|---|
| `name` | `auto` | 自動採番 | ⚙ 自動 | 図集 ID は採番時に確定（`G5D-<slug>-<seq>`） |
| `summary` | `""` | 空 | ⏭ スキップ | 未記入 |
| `user_requirements` | `[]` | 空 | ⏭ スキップ | 未記入 |
| `website_url` | `""` | 空 | ⏭ スキップ | [REF §5.2](../00-reference/GemArc-5D-Reference-Index.md) |
| `target_git_repositories` | `[]` | 空 | ⏭ スキップ | `role: primary` / `purpose` 例も未使用 |
| `local_folders` | `[]` | 空 | ⏭ スキップ | |
| `files_and_designs` | `[]` | 空 | ⏭ スキップ | |
| `additional_reference_urls` | `[]` | 空 | ⏭ スキップ | |
| `source_roles` | 4 種 | 有効 | ✅ | 割り当て規則は [REF §3](../00-reference/GemArc-5D-Reference-Index.md) |
| `source_resolution` | `auto` | 有効 | ⚙ | 解決順序は [REF §4](../00-reference/GemArc-5D-Reference-Index.md) |

**集計**：記入 0 件 / スキップ 7 件 / 有効・自動 3 件。

---

## 2. `product_to_design` 現況（技術スタック）

spec は「被设计系统的技术栈，全部可选」とし、9 系統すべてを任意とする。**9 系統すべてが空**。

| # | 系統 | 値 | 図集への影響 | 未記入時の既定動作 |
|---|---|---|---|---|
| 1 | `clients` | `[]` | D1／D3 の画面・操作的前提を確定できない | クライアント非依存の抽象仕様として記述する |
| 2 | `backend` | `[]` | D4 の層構造を確定できない | 論理層（表現／適用／ドメイン／インフラ）だけを規定 |
| 3 | `database` | `[]` | **借用禁止**（`数据库实体` は do_not_borrow） | **一切言及しない** |
| 4 | `messaging` | `[]` | D3 の非同期フィードバックを確定できない | 同期応答のみ規定、非同期は要確認として保留 |
| 5 | `integrations` | `[]` | D5 の外部依存を確定できない | 外部依存なしのオフライン構成を既定 |
| 6 | `deployment_environment` | `[]` | 出力先の前提が未定 | [OUT §1](../04-output/GemArc-5D-Atlas-Output-Contract.md) の隔離規則のみで規定 |
| 7 | `architecture_constraints` | `[]` | 制約なしを意味しない（未記入≠制約なし） | **制約なしと解釈しない**、保留 |
| 8 | `nonfunctional_targets` | `[]` | D2 のコントラスト目標・D3 の応答目標が未定 | 業界標準値を「推奨値」として併記（目標値としては書かない） |
| 9 | `forbidden_assumptions` | `[]` | 禁止する仮定が明示されていない | guard の既定禁止リストのみ適用 |

> 📌 **重要**：`architecture_constraints` が空であることを「制約が存在しない」根拠にしてはならない。
> 未記入は「不明」であって「無し」ではない（[guard §7](../03-guard/GemArc-5D-Borrow-Guard.md)）。

---

## 3. 空入力時の図集モード判定

**先に判定し、その後に結論を書く。** 入力 0 件と「問題なし」は別物である。

| 条件 | モード | 出力 | QA 判定 |
|---|---|---|---|
| 参照リンク ≥ 1 かつ `product_to_design` 項目 ≥ 1 | `BUILD` | D1–D5 の借用カード + `index.html` | 判定可能 |
| 参照リンク ≥ 1、`product_to_design` 全て空 | `BUILD-NARROW` | 借用カードのみ（目標実装は書かない） | 条件付き判定 |
| 参照リンク 0、`product_to_design` 項目 ≥ 1 | `SPEC-ONLY` | 入力仕様のみ（借用カードなし） | `INPUT-PARTIAL` |
| **参照リンク 0、`product_to_design` 全空** | **`SPEC-ONLY（INPUT-PENDING）`** | **本資料セットのみ** | **`INPUT-PENDING`（PASS ではない）** |

**今回**: 参照リンク 0 件・技術スタック 0 項目 → `SPEC-ONLY（INPUT-PENDING）`。

### 3.1 判定が誤魔化し易い点（自己点検）

| 誤り | 正しい扱い |
|---|---|
| 入力 0 件だが「図集完成」と報告する | `INPUT-PENDING` と明示し、未投入スロット数を示す |
| 借用カード 0 枚を「不要だから 0」と報告する | 「來源 0 枚・生成 0 枚」と**別記**する |
| 未検証の参考リンクを補って埋める | 補完しない。未解決として [BACKLOG](../BACKLOG.md) へ |
| 空の `architecture_constraints` を「無制約」と書く | 「不明」と書く |

---

## 4. 投入登记表（記入例：①／ 空欄：未記入）

投入は**どの表のどの行に**記入するかを先に確定し、値の確定後に登記する。

| # | スロット | 記入値 | 確定方法 | 記入日 |
|---|---|---|---|---|
| 1 | `project_input.summary` | | 作業者記入 | |
| 2 | `project_input.user_requirements[]` | | 作業者記入 | |
| 3 | `product_to_design.clients` | | 作業者記入 | |
| 4 | `product_to_design.backend` | | 作業者記入 | |
| 5 | `product_to_design.database` | | 作業者記入 | |
| 6 | `product_to_design.messaging` | | 作業者記入 | |
| 7 | `product_to_design.integrations` | | 作業者記入 | |
| 8 | `product_to_design.deployment_environment` | | 作業者記入 | |
| 9 | `product_to_design.architecture_constraints` | | 作業者記入 | |
| 10 | `product_to_design.nonfunctional_targets` | | 作業者記入 | |
| 11 | `product_to_design.forbidden_assumptions` | | 作業者記入 | |

**記入済 0 / 11**。
