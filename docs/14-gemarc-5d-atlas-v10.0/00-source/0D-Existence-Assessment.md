# §00-2. 0D 存在性判定 (Existence Assessment)

> 📄 **文档 ID**: `G5D10-SRC-002` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [出典台帳](Source-and-Revision-Ledger.md) ｜ ➡️ [実装ゲート監査](Implementation-Gate-Audit.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。基本設計 §5 の 13 機能に対し 0D 判定を確定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| G5D10-SRC-001 | 出典台帳 | 上流（revision `d31549e…`） |
| UAI-BD-001 §5 | 基本設計 機能設計 | 判定対象（13 機能の典拠） |
| G5D10-SRC-003 | 実装ゲート監査 | 並記 |

## 0.4 適用範囲と読者

0D は**「その能力が存在するか」の判定だけを扱い，独立したページは作らない。
本書は判定結果の**証跡付き台帳**である。読者：全員。特に実装着手者。

---

## 1. 判定の二つの軸（混同しない）

v10 は存在と実装を**別軸**で扱う。本書もそれに従い、一つの生产能力について**両方**を記録する。

| 軸 | 値域 | 意味 |
|---|---|---|
| `existence_0d` | `Present` / `Absent` / `Unknown` | その能力は行えるか（無ければ Absent、不明なら Unknown） |
| `implementation` | `Implemented` / `Designed` / `Inferred` / `Absent` | 実装の度合い |

**混同禁止**：ソースに該当ファイルが存在しても、**ファイルは能力の存在の証明にならない**。
本リポジトリにはこの典型例が複数ある（同名 module が空 test のみ）。

## 2. 判定基準（本資料で採用）

| 判定 | 条件 |
|---|---|
| `Present` / `Implemented` | 能力应由る**実行可能なコード**が `path:startLine-endLine` で示せ、かつ revision が確定している |
| `Designed` | データ型・インターフェース・設計書はあるが、**振る舞いを実装したコードがない** |
| `Inferred` | 設計書・注释からの**推論**で、コードにより裏付けられない |
| `Absent` | 上記いずれにも該当しない（対象経路に実装が無い） |
| `Unknown` | 出典が不足以判断不能。**Absent ではない** |

## 3. 13 機能の判定結果

出典: `docs/02-basic-design/05-function-design.md:12-101`（UAI-BD-001 §5.1〜§5.13）。**機能名は原典が簡体字中文**であり、本表の日本語表記は**訳語**である。
コード出典: `SRC-RIGIN-LOCAL` @ `d31549e986f0ed721940cb481b63bab2638707ec`

| # | 設計 ID | 機能名 | コード上の痕跡 | `existence_0d` | `implementation` | 証拠 |
|---|---|---|---|---|---|---|
| 1 | UAI-BD-FUNC-001 | 幾何特徴抽出 | `uai-core/src/topology.rs`(63行)、`evidence.rs`(31行) の**空 test のみ** | **Absent** | **Absent** | topology.rs:22-62 / evidence.rs:21-30 |
| 2 | UAI-BD-FUNC-002 | 位相特徴抽出 | 同上 `topology.rs` | **Absent** | **Absent** | topology.rs:1-8（`PoC stub` と明記） |
| 3 | UAI-BD-FUNC-003 | 階層的構造分割 | 該当ファイルなし | **Absent** | **Absent** | ソース走査で該当なし |
| 4 | UAI-BD-FUNC-004 | ベクトル＋グラフ検索 | `petgraph` は `uai-mock-providers/src/lib.rs:7` の**文書コメントのみ**。`nalgebra` は `mesh.rs:24,27` の型別名のみ | **Absent** | **Absent** | uai-mock-providers/src/lib.rs:7 / mesh.rs:24,27 |
| 5 | UAI-BD-FUNC-005 | LLM 構造仮説生成 | `providers.rs`(9行) は module ドキュメントのみ、`pub` 項目 0。`uai-mock-providers/src/lib.rs:4` が `MockLlmProvider` に言及するのみ | **Absent** | **Absent** | providers.rs:1-9 / lib.rs:4 |
| 6 | UAI-BD-FUNC-006 | DSL コンパイル | 該当ファイルなし | **Absent** | **Absent** | ソース走査で該当なし |
| 7 | UAI-BD-FUNC-007 | 物理検証 | 該当ファイルなし | **Absent** | **Absent** | ソース走査で該当なし |
| 8 | UAI-BD-FUNC-008 | 信頼度と説明の集約 | `skeleton.rs:13-20` の `RigOutput`。`joint_count`(L17) と `confidence`(L19) に `(PoC stub)` 标注、**`skeleton_id`(L15) には無い**。計算ロジックなし | **Absent** | **Designed** | uai-core/src/skeleton.rs:13-20 |
| 9 | UAI-BD-FUNC-009 | 手動修正入力 | 該当ファイルなし | **Absent** | **Absent** | ソース走査で該当なし |
| 10 | UAI-BD-FUNC-010 | 経験の書き戻し・規則発掘 | 該当ファイルなし | **Absent** | **Absent** | ソース走査で該当なし |
| 11 | UAI-BD-FUNC-011 | Rig 結果出力 | `RigOutput` 構造体 + `Serialize` derive（`skeleton.rs:12-19`）。**出力処理は無し** | **Absent** | **Designed** | uai-core/src/skeleton.rs:12-19 |
| 12 | UAI-BD-FUNC-012 | API／CLI 要求処理 | `uai-cli/src/main.rs:45-84`。`parse`（統計出力）と `validate`（警告出力）が実装済み。**OBJ のみ** | **Present** | **Implemented** | uai-cli/src/main.rs:31-43, 45-84 |
| 13 | UAI-BD-FUNC-013 | 入力検証（Ingestion） | `MeshInput::from_file` `mesh.rs:110`、`Mesh::parse` `mesh.rs:335`、`Mesh::validate` `mesh.rs:292` | **Present** | **Implemented** | uai-core/src/mesh.rs:110,292,335 |

### 3.1 集計

| `implementation` | 件数 | 機能 ID |
|---|---|---|
| `Implemented` | **2** | FUNC-012、FUNC-013 |
| `Designed` | **2** | FUNC-008、FUNC-011 |
| `Inferred` | **0** | — |
| `Absent` | **9** | FUNC-001〜007、FUNC-009、FUNC-010 |

**実装率は 2/13 = 15.4%**（機能数ベース）。設計書は完全に記述されているが、実装は入口の
2 機能（CLI と Ingestion）に限られる。

> 📌 **母集団の注意**：この `2/13` は**機能 13 件の範囲**での値。
> [`17-traceability-matrix.md` §17.1](../../02-basic-design/17-traceability-matrix.md) は
> 「機能 13 ＋ 統一エラー型 ＋ API ＋ データモデル」= **16 行**の範囲で数えるため
> `Implemented = 3` となる。**両者は矛盾しないが、母集団が異なる。**

### 3.1.1 コード調優（2026-10-24）で到達した新しい実装事実

上表は**コード調優前**の値。調優で**新たに**到達した実装可能項目を、
**機能 ID を持たない能力**として追記する（13 機能表の値そのものは改変しない）。

| 能力 | `implementation` | 証拠 | 備考 |
|---|---|---|---|
| Provider **ポート**（4 trait：LLM / 物理 / 向量 / 図） | **Implemented** | `uai-core/src/providers/`（5 ファイル） | 域層ポート。処理契約は `UAI-MOCK-001` §C.1-§C.3 に依る |
| Mock Provider 実装（4 mock + 2 参考実装） | **Implemented** | `uai-mock-providers/src/{llm,physics,vector,graph}.rs`（+ `fixtures/`） | 附 **11 個のテスト**（同 crate は此前 0） |
| 錯誤碼 `UAI-E-2030 SkeletonGenerationFailed` | **Implemented** | `uai-core/src/error.rs`（新変体 + `category()` + `code()` + UT） | **目録に登記済みだがコード欠落**していたもの，本次補完 |
| 夹具路径の CWD 独立性 | **Implemented** | `uai-core/src/mesh.rs` の `fixture()` helper、`uai-tests/tests/integration_test.rs` | `env!("CARGO_MANIFEST_DIR")` で錨定 |
| 占位用例のカバレッジ誠実性 | **Implemented** | `topology.rs` / `evidence.rs` / `joint.rs` の `#[ignore]` + `MODULE_STATUS` 守衛テスト | 9 件が `ignored` に算入（`passed` ではない） |

> 📌 **FUNC-005（LLM 構造仮説生成）は依然 `Absent`**：着地したのは**接口層と mock**であり、
> **実 LLM 接続は未実装**（`openai` / `http` 出現 0 件）。`UAI-MOCK-001` §0.2 は
> mock を**付属検証プロジェクト**と位置づけており、本番経路ではない。

### 3.2 判断保留（Unknown）

| 対象 | 判定 | 理由 |
|---|---|---|
| DB Schema / 永続化 | **Unknown** | DB 系依存・schema・マイグレーションがリポジトリに不在。Absent ではなく**出典不足** |
| HTTP API（UAI-BD-FUNC-012 の API 側） | **Unknown** | `.rs` 中の `http` 出現は **0 件**（根 `Cargo.toml:17` の repository URL に 1 件あるのみ）。API 層の設計は `UAI-API-001〜005` に存在するが**コード対応を確認できない** |
| LLM Provider の実接続 | **Unknown** | mock 層は 2026-10-24 に 653 行・10 テストまで実装済みだが、**実 LLM 接続は無い**（`openai` / `http` 出現 0 件）。本番経路は未実装 || CI/CD 実行 | **Unknown** | `.github/` 配下を本輪で読んでいない |

## 4. 0D の実装方針（図集側）

| 方針 | 内容 |
|---|---|
| 0D には**独立ページを作らない** | v10 `immutable_dimensions.0D.prohibited` に「0D に装飾的アーキテクチャ図を作るな」と明記 |
| 判定は**.Node のメタデータ**として持つ | 例えば `node.properties.existence_0d = "Absent"` |
| `Unknown` を `Absent` に**落とさない** | v10 `implementation_gate` が明文で禁止 |
| 0D 判定は**必ず証拠 ID を伴う** | `evidenceIds` を伴う（§[出典台帳](Source-and-Revision-Ledger.md)） |

## 5. 検収チェックリスト

- [ ] 13 機能すべてに `existence_0d` と `implementation` の**両方**が入っているか
- [ ] ファイル存在を根拠に `Present` と判定していないか
- [ ] `Unknown` を `Absent` に倒していないか
- [ ] `Implemented` 判定に `path:startLine-endLine` と revision が付いているか
- [ ] stub ファイル（`#![allow(dead_code)]` + `PoC stub` 注释）を実装として数えていないか

## 6. 関連文書

- [G5D10-SRC-001 出典台帳](Source-and-Revision-Ledger.md)
- [G5D10-SRC-003 実装ゲート監査](Implementation-Gate-Audit.md)
- [G5D10-MDL-001 正規工学モデル](../03-model/Canonical-Engineering-Model.md) — `Node.properties` への格納規則
