# §07. 産物契約と構築フェーズ (Artifact Contract and Build Phases)

> 📄 **文档 ID**: `G5D10-DEL-001` ｜ **版本**: v10.1 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [真値と出典のガード](../06-truth/Truth-and-Source-Guard.md) ｜ ➡️ [タスク境界](../08-governance/Task-Scope-and-Git-Governance.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。`mandatory_artifacts` 24 項の達成状況と P1〜P6 を規定 | Mavis |
| v10.1 | 2026-12-19 | 第 20 輪：`models/architecture.json` ＋ `models/evidence.json` を生成（HEAD `29af3d1`、`scripts/gen_atlas_architecture.py`）。24 項の達成 **3 → 5**。他項目は**不溯及改写** | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

本書は**成果物の所在と到達条件**を定める。読者：実装者、検証者。

---

## 1. 出力設定

| 字段 | v10 の値 | 本輪 |
|---|---|---|
| `version` | `v10.0` | 採用 |
| `directory` | `./gemarc-5d-atlas-v10.0` | **未生成** |
| `portable_entry` | `index.html` | **未生成** |
| `static_directory` | `dist` | **未生成** |
| `quality_report` | `QA_FINAL.md` | 本資料セット内に作成（[QA_FINAL](../QA_FINAL.md)） |

## 2. 必須産物の達成状況（24 項）

| 群 | 産物 | 状態 |
|---|---|---|
| 入口 | `index.html` / `dist/index.html` | **`NOT_BUILT`** |
| ソース | `src/` | **`NOT_BUILT`** |
| モデル | `models/architecture.json` | **作成済**（2026-12-19 第 20 輪：FactGraph **39 Node / 96 Edge**、HEAD `29af3d1`）。**注**：生成物のため `generated_policy` に従い**未コミット**（B-41） |
| | `models/evidence.json` | **作成済**（2026-12-19 第 20 輪：**139** 証拠レコード、`path` ＋ 行範囲 ＋ `revision`）。**注**：同上**未コミット**（B-41） |
| | `models/schema.json` | **`NOT_BUILT`** |
| | `models/diagram-definitions.json` | **`NOT_BUILT`** |
| | `models/information-placement.yaml` | **`NOT_BUILT`**（仕様は [IA 文書](../02-ia/Information-Placement-Matrix.md) §4） |
| | `models/prompts.json` | **`NOT_BUILT`** |
| | `models/spatial.json` | **`NOT_BUILT`** |
| | `models/cases.json` | **`NOT_BUILT`** |
| | `models/causal-rules.json` | **`NOT_BUILT`** |
| | `models/scenario-deltas.json` | **`NOT_BUILT`** |
| | `models/prototype.json` | **`NOT_BUILT`** |
| | `models/traceability.json` | **`NOT_BUILT`** |
| 設計系 | `design-system/tokens.json` | **`NOT_BUILT`**（仕様は [DS 文書](../09-design-system/Design-System-Contract.md)） |
| | `design-system/visual-dictionary.json` | **`NOT_BUILT`** |
| 文書 | `docs/ja-JP/` | **`NOT_BUILT`** |
| | `docs/AI_IMPLEMENTATION_HANDOFF.md` | **`NOT_BUILT`** |
| テスト | `tests/e2e/` | **`NOT_BUILT`** |
| | `tests/unit/` | **`NOT_BUILT`** |
| 報告 | `QA_FINAL.md` | **作成済** |
| | `ADVERSARIAL_AUDIT.md` | **作成済** |
| | `BACKLOG.md` | **作成済** |

**達成 5 / 24**（2026-12-19 第 20 輪で `models/architecture.json` / `models/evidence.json` を追加）。残り **19** 項は `NOT_BUILT` であり、`hard_fail`「`index.html` 欠落」は**依然として成立**する。

### 2.1 規格拡張に由来する追加産物

以下は **v10 原文には無い**が、利用者要求（2026-10-22）により追加した拡張の産物である。
**必須産物 24 項とは区別して数える**（混同すると `hard_fail` の判定基準が壊れる）。

| 産物 | 状態 | 根拠 |
|---|---|---|
| `models/presentation-scripts.json`（2D 演示スクリプト） | **`NOT_BUILT`** | [D2 プロセスアニメーション](../04-dimensions/D2-Process-Animation.md)（**規格拡張**） |
| 依存契約の実体（`models/information-placement.yaml` の `depends_on`） | **`NOT_BUILT`** | [次元依存契約](../04-dimensions/Dimension-Dependency-Contract.md) |

> 📌 拡張の产物は**必須産物ではない**。未生成でも `hard_fail` とはしないが、
> 拡張の受入基準（依存宣言 5/5、演示スクリプトの 8 指標）は別途満たす必要がある。

## 3. 便携 HTML の制約

| # | 制約 |
|---|---|
| 1 | `file://` で**根目录 `index.html` を直接開く** |
| 2 | 核心閲覧・原型・因果演示を**オフライン**で完了する |
| 3 | 成果物は**保守可能な源代码** ＋ **一体内联的便携 `index.html`** ＋ 単独 `dist` |
| 4 | 構築に npm / esbuild / Vite を**使ってよい**が、**読者に要求しない** |

### 3.1 実行時に禁止されるもの

| 禁止 |
|---|
| ローカル JSON の `fetch` |
| `file://` での ES module import |
| 強制的な動的 Worker ファイル読込 |
| 遠隔フォントと CDN |
| 任意の `eval` |
| 外部サービス無しで起動できないこと |

### 3.2 保存と GPU の退避

| 項目 | 規定 |
|---|---|
| 保存 | IndexedDB は `file://` で確実に使えるとは限らない。**内存モード + JSON 輸出入**を提供し、不可なら明示告知 |
| GPU | WebGL 不可なら **DEGRADED を明示**し**操作可能な 2D** へ切替。CSS 透視や画像で 3D を**偽らない** |

## 4. `bundle_audit`（未実施）

| 項目 | 本輪 |
|---|---|
| 第三者ライセンス一覧 | 該当なし（依存 0 個） |
| 資源 SHA256 | 該当なし |
| オフライン完全性 | **`NOT_TESTED`**（成果物が存在しないため） |
| 成果物とソースの分離 | **`NOT_APPLICABLE`**（成果物が存在しないため） |

## 5. フェーズ（P1〜P6）

| フェーズ | 内容 | 本輪 |
|---|---|---|
| P1 | 出典 / 証拠 / ID / 要件三段 / 情報配置マトリクス / 工程モデル | **完了（本資料セット）** |
| P2 | HTML Shell、1D、2D 無限画布、独立 Diagram Review | 未着手 |
| P3 | Three.js 左手系 3D、フロア / ルーム、宝飾、Node / Edge、動的退避と連動 | 未着手 |
| P4 | 同一シーン 4D Trace と 5D 干預 / 新要素 / 因果分岐 | 未着手 |
| P5 | Konva 多タブ原型、DOM 操作可能プレビュー、跨次元束縛 | 未着手 |
| P6 | IPA 風最終設計、全スタック AI 交接契約、視覚テスト、12 旅程 E2E、対抗復審 | 未着手 |

> 📌 P1 を「完了」とするのは**資料側のみ**を指す。P1 の定義には
> `models/information-placement.yaml` の**実体生成**を含むが、本輪は未生成である。
> したがって厳密には **P1 = 部分完了**（資料は完成、モデルは未生成）。

## 6. 検収チェックリスト

- [ ] 24 項の産物に状態を付けているか
- [ ] `NOT_BUILT` を「空で完了」と書いていないか
- [ ] `file://` 実行時禁止 6 項を実装で守っているか（実装着手後）
- [ ] WebGL 不可時の DEGRADED 表示があるか
- [ ] 成果物のコミット方針が `generated_policy` に従っているか

## 7. 関連文書

- [G5D10-GOV-001 タスク境界](../08-governance/Task-Scope-and-Git-Governance.md)
- [QA_FINAL.md](../QA_FINAL.md)