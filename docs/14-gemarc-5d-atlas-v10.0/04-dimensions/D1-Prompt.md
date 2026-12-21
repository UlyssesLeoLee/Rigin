# §04-1. D1 — Prompt 空間 (Prompt Space)

> 📄 **文档 ID**: `G5D10-DIM-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [正規工学モデル](../03-model/Canonical-Engineering-Model.md) ｜ ➡️ [D2 キャンバス](D2-Canvas-and-Diagrams.md)

**本輪の実装状態：`NOT_BUILT`** — 本書は仕様であり、動いている製品ではない。

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。Prompt スキーマ・操作・検証規則を規定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

1D は**図ではなく提示語**を扱う。読者：要件担当、実装者、図集利用者。

---

## 0.5 上流依存（依存契約）

| 項目 | 内容 |
|---|---|
| **上流** | **なし（本チェーンの根）**。0D の判定結果のみを前提とする |
| 上流未成立時 | `Requirement` ID が 0 件なら **生成操作を `BLOCKED`** とし、閲覧のみ許可 |
| 契約 | [次元依存契約](Dimension-Dependency-Contract.md) §3 |

---

## 1. 定義

| 項目 | 内容 |
|---|---|
| 定義 | 「プロンプトであって図ではない」 |
| 主題 | 要件・モジュール・Case・段階から**生成**し、**編集・検証・複製・輸出・版差分**し、**証拠に紐付ける** |
| 配置 | 独立ワークスペース（[情報配置 §1](../02-ia/Information-Placement-Matrix.md)） |
| 禁止 | 1D を「プロンプト一覧のギャラリー」にすること。**生成・編集・検証の操作が無くてはならない** |

## 2. `Prompt` スキーマ

| 字段 | 必須 | 内容規則 |
|---|---|---|
| `promptId` | ✅ | 安定 ID。**版跨ぎで再採番しない** |
| `version` | ✅ | 版番号。差分表示の基点 |
| `objective` | ✅ | 目的 |
| `requirementIds` | ✅ | 根拠要件 ID（[要件契約 §1](../01-requirements/Requirement-Contract-and-Trace.md)） |
| `nodeEdgeIds` | ✅ | 対象 Node / Edge の ID |
| `caseIds` | ⬜ | 対象 Case |
| `inputs` / `constraints` / `outputs` | ✅ | 入出力と制約 |
| `acceptance` | ✅ | 検証可能な受入基準 |
| `evidenceIds` | ✅ | 根拠。**推測で埋めない** |

## 3. 操作

| 操作 | 入力 | 出力 |
|---|---|---|
| 生成 | 要件 ID / モジュール ID / Case ID / 段階 | 新規 `Prompt`（`version = 1`） |
| 編集 | `promptId` + 差分 | 新版 `Prompt`（**上書きしない**） |
| 検証 | `Prompt` | §4 の検証結果 |
| 複製 | `promptId` | 複製（**新 ID**） |
| 輸出 | `promptId` | テキスト / JSON |
| 版差分 | `promptId` | 版ごとの差分 |
| 証拠紐付け | `promptId` + `evidenceIds` | 追跡更新 |

**制約**：編集は必ず**新版を作る**。同じ `promptId` の本文を黙って書き換えない。
（差分が壊れると追跡不能になるため。）

## 4. 検証規則

| # | 規則 | 判定 |
|---|---|---|
| 1 | `requirementIds` が実在する | 満たさなければ `FAIL` |
| 2 | `nodeEdgeIds` が `FactGraph` に実在する | 満たさなければ `FAIL` |
| 3 | `evidenceIds` が実在する | 満たさなければ `FAIL` |
| 4 | `acceptance` が測定可能な文言 | 主観語のみなら `FAIL` |
| 5 | 出典のない `objective` が無い | 違反は `GAP_SOURCE_DOCUMENT` |

**Rigin への適用**：現状 `UAI-REQ-001` の ID は実在するが、
**対象 Node / Edge は 1 つも無い**（[0D 判定](../00-source/0D-Existence-Assessment.md)）。
したがって 1D の Rule 2 は**現状すべての Prompt を `FAIL` にする**。
これは不具合ではなく、**対象モデルが存在しないことの帰結**である。

## 5. 検収チェックリスト

- [ ] 1D が Prompt の**生成・編集・検証**を実際にもつか（ギャラリーでないか）
- [ ] 編集が新 version を作るか
- [ ] `nodeEdgeIds` が空の Prompt を「検証済み」にしていないか
- [ ] 版差分が追えるか（同一 ID の上書きでないか）
- [ ] 1D→2D/3D/4D/5D への文脈付き遷移が成立するか（选中 ID・文書・復帰位置を保持）

## 6. 関連文書

- [G5D10-REQ-001 要件契約](../01-requirements/Requirement-Contract-and-Trace.md)
- [G5D10-MDL-001 正規工学モデル](../03-model/Canonical-Engineering-Model.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)