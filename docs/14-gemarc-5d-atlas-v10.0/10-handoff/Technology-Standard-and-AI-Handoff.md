# §10. 技術標準と AI 交接 (Technology Standard and AI Handoff)

> 📄 **文档 ID**: `G5D10-HND-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [タスク境界](../08-governance/Task-Scope-and-Git-Governance.md) ｜ ➡️ [QA 報告](../QA_FINAL.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。`technology_standard` と `formal_design_and_handoff` の未-cover 部分を規定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

前版（対抗審査）で**未 cover** と判定された 2 大区画を補完する文書である。
読者：実装者、AI 交接の受け手、レビュー委員長。

---

## 1. `priority`（P0–P5）

**優先度はフェーズ番号ではない。** P1–P6 は開発フェーズであり、本表とは別物である。

| 順位 | 内容 | 本資料での扱い |
|---|---|---|
| **P0** | 安全・権限・出典隔離 | [ガード §3](../06-truth/Truth-and-Source-Guard.md)、§4 の許可検証 |
| **P1** | `file://` ダブルクリックで単一 HTML が使える | [産物契約 §3](../07-delivery/Artifact-Contract-and-Build-Phases.md) |
| **P2** | 事実および工学的意味論の正確性 | [0D 判定](../00-source/0D-Existence-Assessment.md)、[ゲート監査](../00-source/Implementation-Gate-Audit.md) |
| **P3** | 次元・原型・因果の動作が**本当に動く** | D1–D5、[D2 プロセスアニメーション](../04-dimensions/D2-Process-Animation.md) |
| **P4** | AI が実装でき、検証できる設計とテスト | §6 `ai_handoff` |
| **P5** | 統一された商務級の視覚と無障礙 | [DS 契約](../09-design-system/Design-System-Contract.md) |

**P0 が P3 より先**である。演出の見た目を整える前に、事実と安全を確定する。

## 2. `role_separation`（役割分離）

| 規則 | 内容 |
|---|---|
| 入口の混同禁止 | **図集の入口は `index.html`**。被設計システムの入口は**プロトタイプまたは設計対象**である |
| 意味の混同禁止 | 図集を生成しても、**開発・部署・上线・変更授権を意味しない** |
| 出典の分離 | Git 参照 / 目標 Git / 公開 URL / ローカル工程は**役割ごとに読み分けて隔離**する |

> 📌 Rigin への適用：本資料は `primary` 役割で Rigin を読み、**読み取りのみ**。コードを変更していない
> （[治理 §3](../08-governance/Task-Scope-and-Git-Governance.md)）。

## 3. `web_foundation`（7 項目）

`HTML5` / `CSS3` / `TypeScript` / `CSSGrid` / `Flexbox` / `SemanticDOM` / `ARIA`

**無障礙条項（`ARIA`）は装飾ではなく要件**である。[DS §4](../09-design-system/Design-System-Contract.md) の
WCAG 2.2 AA と一体で扱う。

## 4. `libraries`（16 項目）と採否

| # | ライブラリ | 規定上の役割 | 本輪の実採 |
|---|---|---|---|
| 1 | `graphology` | Node/Edge と図クエリの底座 | **候補**（可用性と捆包の検証要） |
| 2 | `dagre` | 通常有向図の 2D 配置 | **候補** |
| 3 | `elkjs` | 複雑・入れ子・ポート配置 | **候補**（EPL/GPL の適用許諾を先に核験。**既定では導入しない**） |
| 4 | `threejs` | 実 3D 幾何・材質・Camera・Raycaster | **候補**（3D の核心） |
| 5 | `konvajs` | 原型編集器の**核** | **必須**（有償 Polotno の代用にしない） |
| 6 | `mermaid` | 表現可能な UML/ER/時序の部分集合 | **候補**（**描画のみ**。`DiagramModel` が真源） |
| 7 | `dexiejs` | IndexedDB の補助キャッシュ | **任意**（失敗しても内存動作と JSON 輸出入は残る） |
| 8 | `xstate` | 複雑な UI/原型の状態機械 | **任意**（自研でも**明示的な状態遷移とテスト**が必要） |
| 9 | `codemirror6` | 複雑な Prompt/JSON 編集 | **任意**（代替は素の `textarea`） |
| 10 | `ajv` | JSON Schema 検証 | **任意**（**構築時に事前コンパイル**し実行時 `eval` しない） |
| 11 | `dompurify` | 受控 HTML | **任意**（既定は `textContent` / 安全 DOM API） |
| 12 | `esbuild` | TypeScript と依存の捆包 | **候補**（単一 HTML への内聯） |
| 13 | `vite` | 開発または HTTP 配信 | **任意**（`file://` 入口を壊してはならない） |
| 14 | `playwright` | E2E・`file://`・撮影・視覚回帰 | **候補** |
| 15 | `vitest` / `node:test` | 単元・状態機械・図論・因果論理のテスト | **候補** |
| 16 | `axe_core` | 自動無障礙検出 | **候補**（人手の鍵盤/読上げ検査を併用） |

### 4.1 採否の原則

| 原則 | 内容 |
|---|---|
| 必須でない | **Konva の原型能力と実 Three.js の 3D は黙って取り消さない** |
| **对照審査を要する** | `elkjs` は許諾未検証のため**既定で採用しない** |
| **許諾審査 必須** | 許諾相性・版固定・オフライン内聯を満たすものだけ採用 |

> 📌 本輪は**採用 0 個**。したがって[ライセンス台帳](../06-truth/Truth-and-Source-Guard.md)は空であり、
> これは「未検証」を意味しない（「未使用」を意味する）。

## 5. `conflict_rules`（4 項目）

| # | 規則 | 適用先 |
|---|---|---|
| 1 | 既定は**素の DOM** がアプリ外殻と実フォームを担当。**Konva** が原型の WYSIWYG 編集。**Three.js** が 3D。**SVG** が専門 2D 記号 | D2 / D3 / Prototype |
| 2 | 技術庫は**職責候補**であり全量導入を強制しない。ただし **Konva 原型能力と実 Three.js 3D は黙って取り消さない** | §4 |
| 3 | **許諾相性・版固定・オフライン内聯**を満たす依存だけ採用し、`license manifest` と `bundle manifest` を生成する | [産物契約 §4](../07-delivery/Artifact-Contract-and-Build-Phases.md) |
| 4 | **実行時 CDN / ローカル JSON の fetch / ローカル ES module import / 必須 npm や server / 任意の `eval` を用いない** | 実行時制約 |

### 5.1 4 と §4 の一部衝突の解消

`elkjs` の **EPL** は §5 の 3 の「許諾相性」を満たすか**項目ごとに審査**する。
審査が終わるまで**採用しない**。審査前に「MIT と同等」と書いてはならない。

## 6. `formal_design_and_handoff`

### 6.1 参照の表現

| 項目 | 内容 |
|---|---|
| 参照 | **日本 IPA 共通フレーム**、非機能要求グレード、適用アーキテクチャ/UML/ER の実践 |
| 禁止 | **「公式固定テンプレート」または「公式認証」であるかのような言方をしない** |

### 6.2 `chapter_manifest` → `docs/ja-JP/CHAPTER_COVERAGE.yaml`

| 字段 | 内容 |
|---|---|
| 採用した標準版 | 使用した IPA の版 |
| 適用章 | 対応する章 |
| TBD 条件 | 未確定の条件 |
| 証拠 | 根拠 |

**状態：`NOT_BUILT`**（[産物契約 §2](../07-delivery/Artifact-Contract-and-Build-Phases.md)）。

### 6.3 正式文書 18 種

要件定義 / 業務要件 / 機能要件 / 非機能要件 / 基本設計 / 詳細設計 / 画面設計 / 画面遷移 /
API 設計 / データモデル / ER / 状態遷移 / シーケンス / セキュリティ / 運用設計 /
テスト設計 / ケース一覧 / 追跡マトリクス

**Rigin との対応**：既に `docs/` に `UAI-REQ-001`（要件）、`UAI-BD-001`（基本設計）、
`UAI-DD-001`（詳細設計）、`UAI-API-001〜005`、`UAI-DICT-001`（データ辞書）、
`UAI-CLASS-001`、`UAI-SEQ-001` 相当が存在する。**ゼロから作る必要はない。**

### 6.4 `detailed_contracts`（20 項目）

`ScreenState` / `Route` / `DTO` / `Validation` / `ErrorCode` / `API` / `AuthN` / `AuthZ` /
`DataOwnership` / `PKFK` / `Transaction` / `Timeout` / `Retry` / `Idempotency` /
`EventEnvelope` / `Ordering` / `Saga` / `Observability` / `Recovery` / `TestAssertion`

| 状態 | 項目 |
|---|---|
| **Rigin に既に実装あり** | `ErrorCode`（`uai-core/src/error.rs:17-127`） |
| **設計文書のみ** | `API` / `PKFK` / `DTO` 系（`UAI-DATA-001〜004`、`UAI-API-001〜005`） |
| **Unknown** | `AuthN` / `AuthZ` / `Saga` / `Idempotency`（出典なし） |

### 6.5 `ai_handoff`（1 実装タスクあたりの 9 フィールド）

| # | 字段 | 内容 |
|---|---|---|
| 1 | `objective` | 目的 |
| 2 | `requirementIds` | 根拠要件 |
| 3 | `sourceEvidence` | 出典（`path:line` + revision） |
| 4 | `targetModules` | 対象モジュール |
| 5 | `inputOutput` | 入出力 |
| 6 | `rules` | 規則 |
| 7 | `failureModes` | 失敗モード |
| 8 | `acceptanceTests` | 受入テスト |
| 9 | `dependency` / `rollback` / `ops` | 依存・巻き戻し・運用 |

> 📌 `sourceEvidence` は**必須**。出典なしの handoff は[ゲート §2](../00-source/Implementation-Gate-Audit.md)により受理しない。

### 6.6 `policy_when_applicable`

AI / Agent と感受性の高い操作を含む場合、`ReadOnly` / `NoAI` / `AirGapped` / `ProductionSafe` は
**不可迴避の統一授権と監査契約**を具える必要がある。**UI のスイッチだけで済ませない。**

| 状態 | Rigin への適用 |
|---|---|
| AI / LLM | `UAI-BD-FUNC-005` は設計のみで**実装なし**（[0D §3](../00-source/0D-Existence-Assessment.md)）。授権契約は**設計不存在** |

### 6.7 `product_scope` / `nfr` / `documents_final_only`

| 項目 | 規定 |
|---|---|
| `product_scope` | 記入された目標スタックに**のみ**具体設計を生成。CRM / Flutter / Rust / LINE 等を**無関係に持ち込まない** |
| `nfr` | 性能・可用性・安全目標が未指定なら **TBD + 責任者 + 受け入れ計画**。業務 SLA を**創作しない** |
| `documents_final_only` | 正式設計は**最終有効状態のみ**。未決は[BACKLOG](../BACKLOG.md)で管理 |

## 7. 検収チェックリスト

- [ ] `priority` P0–P5 と 開発フェーズ P1–P6 を**混同していない**か
- [ ] 役割分離（入口・意味・出典）が明記されているか
- [ ] `libraries` 16 項目と採否理由が記録されているか
- [ ] `conflict_rules` 4 項が.apply 先に適用されているか
- [ ] `elkjs` の許諾未検証のまま採用していないか
- [ ] 正式文書 18 種と Rigin の既存文書の対応が示されているか
- [ ] `detailed_contracts` 20 項が 3 状態（実装/設計/Unknown）に分類されているか
- [ ] `ai_handoff` の `sourceEvidence` 必須性があるか
- [ ] NFR を創作していないか

## 8. 関連文書

- [G5D10-SRC-003 実装ゲート監査](../00-source/Implementation-Gate-Audit.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)
- [G5D10-DEL-001 産物契約](../07-delivery/Artifact-Contract-and-Build-Phases.md)
- [QA_FINAL.md](../QA_FINAL.md) — `hard_fail` 11 項の判定