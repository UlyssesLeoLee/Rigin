# §01-0. 入力プロファイル (Input Profile)

> 📄 **文档 ID**: `G5D10-INP-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**：Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [README](../README.md) ｜ ➡️ [要件契約](../01-requirements/Requirement-Contract-and-Trace.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。`project_input` と `product_to_design` の**全スロット**を現況のまま登記 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | GemArc 5D v10.0 `project_input` | 上位依拠 |
| G5D10-REQ-001 | 要件契約 | 下流 |
| G5D10-SRC-002 | 0D 存在性判定 | 横断 |

## 0.4 適用範囲と読者

**「何が図集に入る入力か」を確定し、空入力のときのモードを判定する文書**である。
本書は v9 世代の `Input-Profile` を **v10 仕様に合わせて再構成**したものであり、
**`product_to_design` は 11 項目**（v9 の 9 項目に `screen_specs` と `prototype_requirements` が加わる）。

---

## 1. `project_input` 現況

| フィールド | spec の値 | 実効 | 状態 | 備考 |
|---|---|---|---|---|
| `name` | `auto` | 自動採番 | ⚙ | 図集 ID は採番時に確定 |
| `summary` | `""` | 空 | ⏭ | 未記入 |
| `user_requirements` | `[]` | 空 | ⏭ | 未記入 |
| `website_url` | `""` | 空 | ⏭ | [REF §5.2](../00-source/Source-and-Revision-Ledger.md) |
| `target_git_repositories` | `[]` | 空 | ⏭ | `role` / `purpose` 例も未使用 |
| `local_folders` | `[]` | 空 | ⏭ | — |
| `files_and_designs` | `[]` | 空 | ⏭ | 需求 / UI / 設計 / テスト / ワークフロー |
| `additional_reference_urls` | `[]` | 空 | ⏭ | — |
| `source_roles` | 4 種 | 有効 | ✅ | [REF §3](../00-source/Source-and-Revision-Ledger.md) |
| `source_resolution` | `auto` | 有効 | ⚙ | 解決順序は REF §4 |
| `reference_look_and_feel.path` / `.url` | `""` / `""` | 空 | ⏭ | — |

**集計**：記入 0 件 / スキップ 7 件 / 有効・自動 4 件。

> 📌 **本資料セットは本会话の作業ツリーを唯一の `primary` 出典として採用した**（spec の
> `project_input` には空槽しか無いが、`execution` は実際の出典を読むことを求める）。
> 出典の記録は [出典台帳](../00-source/Source-and-Revision-Ledger.md) §1。

## 2. `product_to_design`（**11 項目**）

| # | 系統 | 値 | 図集への影響 | 未記入時の既定動作 |
|---|---|---|---|---|
| 1 | `clients` | `[]` | D1／D3 の画面・操作前提 | クライアント非依存の抽象仕様として記述 |
| 2 | `backend` | `[]` | D4 の層構造 | 論理層（表現／適用／ドメイン／インフラ）のみ規定 |
| 3 | `database` | `[]` | **借用禁止**（`数据实体` は do_not_borrow） | **一切言及しない** |
| 4 | `messaging` | `[]` | D3 の非同期フィードバック | 同期応答のみ規定、非同期は要確認として保留 |
| 5 | `integrations` | `[]` | D5 の外部依存 | 外部依存なしのオフライン構成を既定 |
| 6 | `deployment_environment` | `[]` | 出力先の前提が未定 | 隔離規則のみで規定（[OUT §1](../07-delivery/Artifact-Contract-and-Build-Phases.md)） |
| 7 | `architecture_constraints` | `[]` | **無制約を意味しない** | **不明**として保留 |
| 8 | `screen_specs` | `[]` | Prototype の画面契約 | 出典が無い場合のみ Designed/Hypothetical の例タブ |
| 9 | `prototype_requirements` | `[]` | Prototype の要求 | 同上。**目標製品を偽装しない** |
| 10 | `nonfunctional_targets` | `[]` | D2 のコントラスト目標・D3 の応答目標 | 業界標準値を**推奨値**として併記（目標値にはしない） |
| 11 | `forbidden_assumptions` | `[]` | 禁止する仮定が未明示 | guard の既定禁止リストのみ適用 |

**集計：記入 0 / 11**。

> 📌 7 番の `architecture_constraints` が空であることは**「制約が無い」ではない**。
> 未記入は**不明**であり、`Absent` とも `無制約` とも書いてはならない（[ガード §7](../06-truth/Truth-and-Source-Guard.md)）。

## 3. 空入力時の図集モード判定

**先に判定し、その後に結論を書く。** 入力 0 件と「問題なし」は別物である。

| 条件 | モード | 出力 | QA 判定 |
|---|---|---|---|
| 参照リンク ≥ 1 かつ `product_to_design` 項目 ≥ 1 | `BUILD` | D1–D5 の借用カード + `index.html` | 判定可能 |
| 参照リンク ≥ 1、`product_to_design` 全て空 | `BUILD-NARROW` | 借用カードのみ（目標実装は書かない） | 条件付き判定 |
| 参照リンク 0、`product_to_design` 項目 ≥ 1 | `SPEC-ONLY` | 入力仕様のみ（借用カードなし） | `INPUT-PARTIAL` |
| **参照リンク 0、`product_to_design` 全空** | **`SPEC-ONLY（INPUT-PENDING）`** | **仕様資料のみ** | **`INPUT-PENDING`（PASS ではない）** |

**今回**：参照リンク 0 件・`product_to_design` 11 項目全空 → `SPEC-ONLY（INPUT-PENDING）`。

### 3.1 判定が誤魔化し易い点

| 誤り | 正しい扱い |
|---|---|
| 入力 0 件だが「完成」と報告する | `INPUT-PENDING` と明示し、未投入スロット数を示す |
| 借用カード 0 枚を「不要だから 0」と報告する | 「來源 0 枚・生成 0 枚」と**別記**する |
| 未検証の参考リンクを補って埋める | 補完しない。未解決として [BACKLOG](../BACKLOG.md) へ |
| 空の `architecture_constraints` を「無制約」と書く | 「不明」と書く |
| 項目数を Deployment フェーズから読み違える | `product_to_design` は **11**（v9 の 9 ではない） |

## 4. 投入登記表（記入例：①／ 空欄：未記入）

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
| 10 | `product_to_design.screen_specs` | | 作業者記入 | |
| 11 | `product_to_design.prototype_requirements` | | 作業者記入 | |
| 12 | `product_to_design.nonfunctional_targets` | | 作業者記入 | |
| 13 | `product_to_design.forbidden_assumptions` | | 作業者記入 | |

**記入済 0 / 13**（`project_input` 2 槽 + `product_to_design` 11 項目）。

## 5. 検収チェックリスト

- [ ] `product_to_design` の項目数が **11** と記載されているか（v9 の 9 と混同していないか）
- [ ] 各項目の既定動作が「無制約/有り」でないか
- [ ] 空入力時に `INPUT-PENDING` を明示しているか
- [ ] 投入登記表が 13 行あるか
- [ ] `screen_specs` / `prototype_requirements` を落としていないか（v9 からの差分）

## 6. 関連文書

- [G5D10-REF 参照リンク索引](../00-source/Source-and-Revision-Ledger.md)
- [G5D10-REQ-001 要件契約](../01-requirements/Requirement-Contract-and-Trace.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)