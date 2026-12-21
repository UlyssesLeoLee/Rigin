# §01-1. 要件契約と追跡 (Requirement Contract and Trace)

> 📄 **文档 ID**: `G5D10-REQ-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [実装ゲート監査](../00-source/Implementation-Gate-Audit.md) ｜ ➡️ [情報配置マトリクス](../02-ia/Information-Placement-Matrix.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。`requirement_contract` 9 フィールドを定義し、UAI-REQ-001 との接点を実測で確定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | GemArc 5D v10.0 `requirements_and_information_architecture` | 上位依拠 |
| UAI-REQ-001 | 需求定義書 | 実在する対象側の要件出典 |
| UAI-BD-001 §17 | 需求-設計追跡行列 | 既存の追跡の終点 |

## 0.4 適用範囲と読者

本書は**要件の記載形式**と**追跡の終点**を定義する。
読者：要件担当、設計者、図集実装者、レビュー委員長。

---

## 1. `Requirement` レコードの契約

| # | フィールド | 必須 | 内容規則 |
|---|---|---|---|
| 1 | `id` | ✅ | 安定した ID。**跨维度不重編**。既存 ID があれば**そのまま採用**する |
| 2 | `intent` | ✅ | 1 文の意図。「〜できる」形式で記述する |
| 3 | `measurable_acceptance` | ✅ | 測れる受入基準。**「良い」「速い」 alone は不可** |
| 4 | `non_goals` | ✅ | 意図的に**やらない**こと。未記入ではなく空配列で明示する |
| 5 | `provenance` | ✅ | 出典の種類（`Document` / `UserRequirement` / `SourceCode` など） |
| 6 | `evidenceIds` | ✅ | 根拠 ID の配列。**推測で埋めない** |
| 7 | `affectedDimensions` | ✅ | 影響する次元（`2D` / `3D` / …） |
| 8 | `linkedTestIds` | ✅ | 対応するテスト ID。**未着手なら空配列＋`GAP_SOURCE_DOCUMENT`** |

> 📌 v10 の `measurable_acceptance` は**必須**である。UAI-REQ-001 の受入基準が
> 定式化されていない ID は、図集側で受入基準を**補作しない**。`GAP_SOURCE_DOCUMENT` として
> [BACKLOG](../BACKLOG.md) に送る。

## 2. 既存 UAI 要件 ID の実測状況

`docs/01-requirements/` に実在する ID 系列（[出典台帳](../00-source/Source-and-Revision-Ledger.md) §3 より）。

| 系列 | 実在 | 図集での扱い |
|---|---|---|
| `UAI-FR-*` | あり（`UAI-FR-GEO`, `TOP`, `DEC`, `GRAM`, `DSL`, `GRAPH`, `VEC`, `AI`, `PHY`, `RIG`, `CONF`, `HIL`, `LEARN`） | **既存 ID を採用**。新規採番しない |
| `UAI-NFR-*` | あり（`GEN`, `RUST`, `EXT`, `DEPLOY`, `PERF`, `SEC`, `OBS`） | 同上。目標値は **TBD** のまま（v10 `nfr`：`不編造业务 SLA`） |
| `UAI-DATA-001〜004` | あり | **実装なし**（[0D §3.2](../00-source/0D-Existence-Assessment.md)）。`existence_0d = Unknown` |
| `UAI-API-001〜005` | あり（005 は DCC 統合予約） | コード対応 **Unknown**（`http` 出現 0 件） |
| `UAI-ERR-*` | あり | `uai-core/src/error.rs:17-127` に実装あり。**照合可能** |
| `R-01〜R-09` | あり（リスク） | リスク台帳と突合する |

### 2.1 `UAI-API-005` の扱い

基本設計 §17 は `UAI-API-005`（DCC 統合接口予約）について
「本文書未設計具体接口，正式編号回填待下一版本（Open Issue OI-06）」と記載している。

**図集側の扱い**：予約 ID として保持し、`existence_0d = Unknown`、
`implementation = Designed`（設計文書のみ）。**予約を実装済みとして描かない。**

## 3. 追跡鎖（trace_chain）

v10 が要求する鎖と、本リポジトリで**すでに繋がっている範囲**。

| 鎖の区間 | 本リポジトリの状態 | 根拠 |
|---|---|---|
| Requirement ↔ Prompt | **未構築** | 1D 未実装 |
| Prompt ↔ BD | **未構築** | — |
| BD ↔ DD | **部分あり** | `UAI-BD-001` と `UAI-DD-001` が別冊で存在。ID 対応表は未取得 |
| DD ↔ Screen/Node/Edge/Port | **未構築** | 画面設計 Node が存在しない |
| Node/Edge/Port ↔ API/DB/Event | **未構築** | 実装なし（[0D §3](../00-source/0D-Existence-Assessment.md)） |
| API/DB/Event ↔ Case | **未構築** | — |
| Case ↔ UT/IT/ST/UAT | **設計のみ** | `UAI-UT-001` 等の文書は存在。実行証拠なし |

**結論**：**追跡鎖は現時点で 1 段もコードまで到達していない。**
基本設計 §17（`docs/02-basic-design/17-traceability-matrix.md:10-34`）が埋めているのは
Requirement → Design の区間のみで、**Design → Code の区間に対応する列が存在しない**。

> 📌 これは欠陥の指摘ではなく**現状の記述**である。v10 `implementation_gate` に従い、
> Design の存在を Code の証拠として扱わない。

## 4. `Requirement` の図集内表示

| 項目 | 仕様 |
|---|---|
| 配置 | 2D 無限画布の Node（`kind = "requirement"`） |
| 必須表示 | `id`、`intent`、`measurable_acceptance` の有無、`provenance` |
| 状態色 | `existence_0d` が `Unknown` の場合、**塗りつぶさず枠線のみ**（暗示しない） |
| 追跡 | 選択時に 1D Prompt・2D 図・3D Node・4D Case・5D Scenario へ同一 ID で遷移 |
| 未着手段 | `linkedTestIds` が空なら **「未着手」と明示**（空欄で読ませない） |

## 5. 検収チェックリスト

- [ ] 全 `Requirement` に `measurable_acceptance` があるか（無ければ GAP として記録したか）
- [ ] 既存 `UAI-*` ID を新規 ID で置き換えていないか
- [ ] `non_goals` を明示的に空配列で持つようにしたか
- [ ] Design の存在を Code の証拠として扱っていないか
- [ ] NFR の目標値を創作していないか（TBD のままか）
- [ ] 追跡鎖の未構築区間を図に「繋がっているように」描いていないか

## 6. 関連文書

- [G5D10-SRC-002 0D 存在性判定](../00-source/0D-Existence-Assessment.md)
- [G5D10-MDL-001 正規工学モデル](../03-model/Canonical-Engineering-Model.md)
- [G5D10-DIM-001 D1 Prompt](../04-dimensions/D1-Prompt.md)
- [BACKLOG.md](../BACKLOG.md) — `GAP_SOURCE_DOCUMENT` の行き先
