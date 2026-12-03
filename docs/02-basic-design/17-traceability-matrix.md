# §17. 需求-设计追踪矩阵（Requirement-to-Design Traceability Matrix）

> 📄 **来源**: `UAI-BD-001 §17` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [16-terms](16-terms.md) | ➡️ 下一节: [18-self-review](18-self-review.md)

---


| 需求 ID（UAI-REQ-001） | 对应设计 ID（本文档） |
|---|---|
| UAI-FR-GEO-001~006 | UAI-BD-ARC-002, UAI-BD-FUNC-001 |
| UAI-FR-TOP-001~006 | UAI-BD-ARC-003, UAI-BD-FUNC-002 |
| UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003 | UAI-BD-ARC-004, UAI-BD-FUNC-003 |
| UAI-FR-DSL-001~004 | UAI-BD-ARC-006, UAI-BD-ARC-008, UAI-BD-DSL-001~004, UAI-BD-FUNC-006 |
| UAI-FR-GRAPH-001~005 | UAI-BD-ARC-005, UAI-BD-DATA-001~004, UAI-BD-FUNC-004, UAI-BD-FUNC-010 |
| UAI-FR-VEC-001~004 | UAI-BD-ARC-005, UAI-BD-FUNC-004, UAI-BD-IF-005 |
| UAI-FR-AI-001~006 | UAI-BD-ARC-007, UAI-BD-FUNC-005, UAI-BD-IF-005 |
| UAI-FR-PHY-001~009 | UAI-BD-ARC-009, UAI-BD-FUNC-007, UAI-BD-IF-005 |
| UAI-FR-RIG-001~006 | UAI-BD-ARC-008, UAI-BD-FUNC-006, UAI-BD-FUNC-011 |
| UAI-FR-CONF-001~003 | UAI-BD-ARC-010, UAI-BD-FUNC-008 |
| UAI-FR-HIL-001~005 | UAI-BD-ARC-011, UAI-BD-FUNC-009 |
| UAI-FR-LEARN-001~003 | UAI-BD-ARC-012, UAI-BD-FUNC-010 |
| UAI-NFR-GEN-001~003, UAI-NFR-RUST-001~003 | UAI-BD-RUST-001~004 |
| UAI-NFR-EXT-001 | UAI-BD-NFR-004, UAI-BD-IF-005 |
| UAI-NFR-DEPLOY-001~004 | UAI-BD-ARC-014, UAI-BD-NFR-005~006 |
| UAI-NFR-PERF-001~005 | UAI-BD-NFR-001~003 |
| UAI-NFR-SEC-001~003 | UAI-BD-FUNC-013, UAI-BD-NFR-007~008 |
| UAI-NFR-OBS-001~003 | UAI-BD-NFR-009~010 |
| UAI-DATA-001~004 | UAI-BD-DATA-001~004 |
| UAI-API-001~004 | UAI-BD-IF-001~004 |
| UAI-API-005（DCC 集成接口预留） | 本文档未设计具体接口（仅需求侧预留），后续 DCC 通用集成设计见 `UAI-DD-001` §11.5，正式编号回填留待需求/基本设计下一版本（见该文档 Open Issue OI-06） |
| UAI-ERR-001~003 | UAI-BD-ERR-001~003, §8.2 |
| R-01~R-09 | UAI-BD-RISK-001~005（覆盖主要研究/架构风险；R-05/R-07/R-08/R-09 的设计层应对分别体现于 §2 范围控制、§14 测试方针、§5.3 规则可追溯设计、§5.9~5.10） |

---

## §17.1 実装状態列（2026-10-24 追記）

> 📌 **追記の理由**：§17 の表は「需求 → 設計」までで終わり、**設計 → コード**の区間に対応する
> 実装状態列が存在しなかった（对抗審查の A-05 / A-08）。本節は §17 を**補強**するものであり、
> §17 の既存行を改変しない。

**出典**：`SRC-RIGIN-LOCAL` @ `d31549e986f0ed721940cb481b63bab2638707ec`（`main`）
**判定語**：`Implemented` / `Designed` / `Inferred` / `Absent` / `Unknown`
**根拠の種類**：`SourceCode`（`path:line` 付き）/ `TestTrace`（`cargo test` 実測）

| 設計 ID | 名称 | 実装状態 | 根拠（`path:line` / 実測） |
|---|---|---|---|
| UAI-BD-FUNC-001 | 幾何特徴抽取 | `Absent` | `uai-core/src/topology.rs:1-90`（stub）・`evidence.rs:1-53`（stub）。CASES 011-016/019-020 は `#[ignore]` 済み |
| UAI-BD-FUNC-002 | 位相特徴抽出 | `Absent` | 同上 `topology.rs` |
| UAI-BD-FUNC-003 | 階層的構造分割 | `Absent` | 該当ソース無し |
| UAI-BD-FUNC-004 | ベクトル＋グラフ検索 | `Absent` | `petgraph` は `uai-mock-providers/src/lib.rs` の**参考実装**でのみ使用。本番検索は未実装 |
| UAI-BD-FUNC-005 | LLM 構造仮説生成 | `Absent` | ポートは `uai-core/src/providers.rs` に定義、実装は mock のみ。`openai`/`http` 出現 0 件 |
| UAI-BD-FUNC-006 | DSL コンパイル | `Absent` | 該当ソース無し |
| UAI-BD-FUNC-007 | 物理検証 | `Absent` | ポート＋mock のみ。実シミュレーションは未実装 |
| UAI-BD-FUNC-008 | 信頼度と説明の集約 | `Designed` | `uai-core/src/skeleton.rs:13-20`（DTO のみ、計算ロジック無し） |
| UAI-BD-FUNC-009 | 手動修正入力 | `Absent` | 該当ソース無し |
| UAI-BD-FUNC-010 | 経験の書き戻し・規則発掘 | `Absent` | 該当ソース無し |
| UAI-BD-FUNC-011 | Rig 結果出力 | `Designed` | `skeleton.rs:12-20`（構造体＋derive のみ） |
| UAI-BD-FUNC-012 | API／CLI 要求処理 | **`Implemented`** | `uai-cli/src/main.rs:31-43,45-84`（`parse` / `validate` 実動作） |
| UAI-BD-FUNC-013 | 入力検証（Ingestion） | **`Implemented`** | `uai-core/src/mesh.rs:110,292,335` |
| UAI-BD-ERR-001〜003 | 統一エラー型 | **`Implemented`** | `uai-core/src/error.rs:17-127`（8 変体）＋ `UAI-E-2030` 追加 |
| UAI-API-001〜005 | API 設計 | `Unknown` | `http` 出現 0 件。設計文書のみ |
| UAI-DATA-001〜004 | データモデル | `Unknown` | DB 系依存・schema・マイグレーション不在 |

**集計**（本表 **16 行**の範囲）：`Implemented` 3 / `Designed` 2 / `Absent` 9 / `Unknown` 2

> 📌 **口径の注意**：本表の 16 行は「機能 13 ＋ 統一エラー型 1 ＋ API 1 ＋ データモデル 1」。
> 一方 `docs/14-gemarc-5d-atlas-v10.0/00-source/0D-Existence-Assessment.md` の
> `Implemented = 2` は**機能 13 件の範圍**で数えた値であり、双方の母集団が違う。
> **矛盾ではないが、比較する際は母集団を必ず確認すること。**

### 17.1.1 テスト実測（TestTrace）

| 項目 | 実測 |
|---|---|
| コマンド | `cargo test --workspace --offline`（cargo/rustc 1.98.0） |
| 結果 | **51 passed / 0 failed / 9 ignored** |
| `#[test]` 総数 / `#[ignore]` | 60 / 9 |
| 意味 | `ignored` の 9 件は**業務未実装**の占位用例であり、`passed` の分子に**含まれない** |
| 引用 | `uai-mock-providers` 19 件を含む（本 crate は此前 0 テスト） |

### 17.1.2 本節の更新規則

| 局面 | 対応 |
|---|---|
| 設計 ID の追加/削除 | §17 の表と**本節を同時に**更新する |
| 実装状態の変化 | 本節の行と根拠の `path:line` を同時に更新する |
| 状態判定 | `Implemented` は `path:line` ＋ revision が揃う場合のみ。揃わない場合は `Designed` / `Absent` / `Unknown` を使う |

---
