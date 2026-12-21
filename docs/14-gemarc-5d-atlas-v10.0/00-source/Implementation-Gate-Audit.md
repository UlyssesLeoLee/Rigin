# §00-3. 実装ゲート監査 (Implementation Gate Audit)

> 📄 **文档 ID**: `G5D10-SRC-003` ｜ **版本**: v10.1 ｜ **作成日**: 2026-10-22（v10.0）／ 最終改訂 2026-12-19 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [0D 存在性判定](0D-Existence-Assessment.md) ｜ ➡️ [要件契約](../01-requirements/Requirement-Contract-and-Trace.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。v10 `implementation_gate` を Rigin に適用し、テスト実行不能と空 test を記録 | Mavis |
| v10.1 | 2026-12-19 | 第 21 輪：§3「実装状態の機械可読サマリ」に **HEAD 対照注記**を追記 —— 本表は出典 `d31549e`（2026-09-19）のスナップショットであり、5 行が HEAD `29af3d1` と矛盾することを明示。**行の値は不溯及改写せず**、現行状態の一次出典を `17-traceability-matrix.md` §17.1 と明記（**B-37** の ② 案） | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| G5D10-SRC-002 | 0D 存在性判定 | 上流 |
| UAI-UT-001 | 単体テスト設計 | 判定対象（CASE 010〜020） |

## 0.4 適用範囲と読者

本書は**「実装済み」と書いてよいか**の判定基準と、判定結果の記録である。
読者：全員。「完了」と宣言する根拠として本書を読む者。

---

## 1. ゲート規則（v10 原文の適用）

v10 `source_and_truth.implementation_gate` の各句を、本リポジトリに対して判定する。

| # | ゲート規則 | 本リポジトリでの判定 | 根拠 |
|---|---|---|---|
| 1 | `Implemented` には `path:startLine-endLine` と revision が必須 | **適用可能** | FUNC-012 / FUNC-013 の 2 件のみ充足 |
| 2 | pom・依存・目录・インターフェース定義・DTO・Mock・TODO は実装の証明にならない | **該当例あり** | `petgraph` 依存宣言、`RigOutput` DTO、`providers.rs` の Mock 位置づけ |
| 3 | 公開サイトのみでは非公開バックエンドの事実を証明しない | **該当なし** | 出典に公開サイトなし |
| 4 | ソースがない場合 **`Unknown` を `Absent` にしない** | **適用** | DB Schema を `Unknown` 判定（[0D §3.2](0D-Existence-Assessment.md)） |
| 5 | `Observed` は証拠種類であり、実装状態と混用しない | **適用** | 本資料では `evidence_kind` を別軸で管理 |

## 2. テストの真実

### 2.1 実行可否と実測トレース

| 項目 | 実測 | 判定 |
|---|---|---|
| `cargo` 実行 | `C:\Users\leo19\AppData\Local\Codex\cargo-1.99.0\bin\cargo.exe`（1.98.0）。**PATH 未登録**だが絶対パス指定で実行可 | **実行済み** |
| `rustc` 実行 | 同ディレクトリに `rustc.exe`（1.98.0） | **実行済み** |
| `rust-toolchain.toml` | `channel = "1.98"` を固定 | 宣言と実体が**一致** |
| `cargo test --workspace --offline` | **実行済み**（2026-10-24）。`CARGO_HOME=E:\DevCache\cargo`、build 出力は `E:\DevCache\cargo\target`（**リポジトリ汚染なし**） | **PASS**：51 passed / 0 failed / 9 ignored |
| `cargo clippy --workspace --all-targets` | **実行済み**（2026-10-24） | 実害のある警告 **0**（残りは `doc_markdown` スタイル系でリポジトリ既存の慣習） |

> 📌 **訂正（2026-10-24）**：本節は此前「ツールチェーン未導入 → `NOT_TESTED`」と記載していたが、**これが誤り**であった。
> 工具链は PATH 外の固定パスに存在し、実行できていた。`NOT_TESTED` の根拠は**撤回**する。
> 現在の判定は上表の実測トレースに基づく。

### 2.2 `#[test]` の内訳（2026-10-24 調優後）

| ファイル | 総行数 | `#[test]` | `#[ignore]` | 断言ゼロ | 備考 |
|---|---|---|---|---|---|
| `uai-core/src/mesh.rs` | 822 | 21 | 0 | 0 | 実断言あり（OBJ 解析・AABB・退化三角形・validate） |
| `uai-core/src/error.rs` | 180 | 3 | 0 | 0 | 実断言あり（`UAI-E-2030` 追加分含む） |
| `uai-core/src/pipeline.rs` | 104 | 2 | 0 | 0 | **被測関数が stub**（`run_pipeline` は常に `Err`）。断言は実在するが**業務挙動の検証ではない** |
| `uai-core/src/topology.rs` | 90 | 7 | **6** | **5** | 6 件が `#[ignore]`（5 件が `{}`、1 件が注释のみ）＋ 守衛テスト 1 |
| `uai-core/src/evidence.rs` | 54 | 3 | **2** | **2** | 2 件が `#[ignore]` ＋ 守衛テスト 1 |
| `uai-core/src/joint.rs` | 45 | 2 | **1** | **1** | 1 件が `#[ignore]` ＋ 守衛テスト 1 |
| `uai-core/src/providers.rs` | 243 | 0 | 0 | 0 | ポート定義のみ（trait 自体に UT なし） |
| `uai-core/src/lib.rs` | 53 | 0 | 0 | 0 | — |
| `uai-core/src/observability.rs` | 24 | 0 | 0 | 0 | — |
| `uai-core/src/skeleton.rs` | 20 | 0 | 0 | 0 | DTO のみ |
| `uai-cli/src/main.rs` | 84 | 0 | 0 | 0 | — |
| `uai-mock-providers/src/*.rs` | 877 | **19** | 0 | 0 | **本次新設**（同 crate は此前 0 テスト） |
| `uai-tests/tests/integration_test.rs` | 73 | 3 | 0 | 0 | 公開 API 経由の integration |
| **合計** | **2808** | **51** | **9** | **8** | 実実行 **51 passed / 0 failed / 9 ignored** |

> 📌 断言ゼロ 8 件は**すべて `#[ignore]` 済み**であり、`passed` の分子には**含まれない**
> （調優前は 37 passed / 0 ignored で分子を歪らせていた）。

### 2.3 断言ゼロ 9 件の具体

| 関数 | 位置 | 本体 |
|---|---|---|
| `test_case_011_module_skeleton_curvature` | topology.rs:23-26 | 注释のみ（断言 0） |
| `test_case_012_module_skeleton_elongation_cylinder` | topology.rs:33 | `{}` |
| `test_case_013_module_skeleton_elongation_sphere` | topology.rs:40 | `{}` |
| `test_case_014_module_skeleton_thickness` | topology.rs:47 | `{}` |
| `test_case_015_module_skeleton_symmetry` | topology.rs:54 | `{}` |
| `test_case_016_module_skeleton_spatial_relation` | topology.rs:62 | `{}` |
| `test_case_017_module_skeleton_medial_axis` | joint.rs:22 | `{}` |
| `test_case_019_module_skeleton_partial_result` | evidence.rs:22 | `{}` |
| `test_case_020_module_skeleton_schema_version` | evidence.rs:30 | `{}` |

これらの注释は自ら `已知缺口` と `业务实装在 V1+` と記載しており、
**設計側が stub を意図的に置いた位置**である。したがってこれは「隠蔽」ではなく「既知の未実装」であり、
本資料はその**申告内容をそのまま採用する**（推測で補完しない）。

### 2.4 `pipeline.rs` の 2 件は「未実装」の検証

| 関数 | 位置 | 実際の断言内容 |
|---|---|---|
| `test_case_010_…processing_run` | pipeline.rs:52-62 | `PipelineConfig::default().seed == 0xDEADBEEF`、Debug 化、JSON 往復 |
| `test_case_018_…parallel_serial` | pipeline.rs:70-79 | `run_pipeline(...)` が `is_err()` かつ `EmptyMesh` であること |

`run_pipeline` の本体は `uai-core/src/pipeline.rs:25-32` であり、
常に `Err(UaiError::EmptyMesh { reason: "pipeline not yet implemented (PoC stub)" })` を返す。

> 📌 **この 2 件は業務挙動を検証していない。**「未実装である」こと自体を検証している。
> 覆盖率に算入してはならない（v10 `coverage` は実測分母の提示を要求する）。
>
> ラベルを厳密に書くと「**断言 0 件ではないが、被測対象が stub**」である。
> `assert` の有無と**検証対象の意味論**を混同しない。

## 3. 実装状態の機械可読サマリ

| 対象 | `implementation` | 昇格に必要なもの |
|---|---|---|
| OBJ パース・統計（AABB・頂点数・三角形数） | `Implemented` | `uai-core/src/mesh.rs:110,152,181,191,262,267,335` ／ `uai-cli/src/main.rs:51-67` @ `d31549e` |
| Mesh 検証・退化三角形除去 | `Implemented` | `uai-core/src/mesh.rs:292,324` ／ `uai-cli/src/main.rs:68-80` @ `d31549e` |
| エラー分類・コード付与 | `Implemented` | `uai-core/src/error.rs:17,40,82,98,127` @ `d31549e` |
| CLI `parse` / `validate` | `Implemented` | `uai-cli/src/main.rs:31-43,45-84` @ `d31549e` |
| `RigOutput` データ型 | `Designed` | 実際の生成ロジック |
| 幾何・位相特徴抽出 | `Absent` | 実装＋実断言 test |
| グラフ検索（petgraph） | `Absent` | 実装（現在は注释のみ） |
| LLM Provider | `Absent` | trait 定義＋実装 |
| パイプライン編排 | `Absent` | `run_pipeline` の実装 |
| DB / 永続化 | `Unknown` | 出典（schema or 設計の確定） |

> ⚠️ **HEAD 対照（2026-12-19 第 21 輪 追記／本表の旧値は不溯及改写）**
>
> 本表は **出典 `d31549e`（2026-09-19）のスナップショット**であり、**現行の HEAD（`29af3d1`）の状態ではない**。
> 現行の実装状態は [`17-traceability-matrix.md` §17.1](../../02-basic-design/17-traceability-matrix.md) を参照。
> 本表の 5 行は HEAD と矛盾する（**行の値は書き換えない**）：
>
> | 本表の行 | 本表の値 | HEAD 実測（`git show HEAD:<path>`） | §17.1 の判定 |
> |---|---|---|---|
> | 幾何・位相特徴抽出 | `Absent` | `uai-core/src/topology.rs::build_topology_graph` ＋ `uai-core/src/topology_features.rs::extract_topology` が存在 | FUNC-001 / FUNC-002 = `Implemented` |
> | グラフ検索（petgraph） | `Absent` | `uai-core/src/retrieval.rs::retrieve` が存在。**注**：`uai-core/src/**` は petgraph **0 命中**（宣言のみ）。petgraph を実使用しているのは `uai-mock-providers/src/graph.rs` の `PetgraphGraphProvider`（参考実装） | FUNC-004 = `Implemented` |
> | LLM Provider | `Absent` | `uai-core/src/providers/llm.rs` の `pub trait LlmProvider` ＋ `uai-mock-providers/src/llm.rs` の **`MockLlmProvider`（mock のみ、生産 LLM 接入は未実装）** | FUNC-005 = `Implemented`（mock 前提） |
> | パイプライン編排 | `Absent` | `uai-core/src/pipeline.rs::run_pipeline_with` が存在（BACKLOG **B-04** 关闭） | — |
> | `RigOutput` データ型 | `Designed` | `uai-core/src/rig.rs::export_skeleton` ＋ `uai-core/src/skeleton.rs` が存在 | FUNC-011 = `Implemented` |
>
> **判定語の再付与は本注記では行わない** —— 本表は履歴スナップショットとして保持し、
> 現行状態の一次出典を §17.1 と明記するにとどめる（**B-37** の ② 案）。

## 4. 覆盖率の扱い

v10 は `Guard/Transition` 定義済み case の覆盖率 100%、重要分岐 ≥90% を求める。

| 指標 | 本資料の記載 |
|---|---|
| カバレッジ数値 | **記載しない**（測定不能） |
| 分母 | **記載しない**（ツールチェーン不在で算出不能） |
| 静的に数えられるもの | `#[test]` 37 件、うち実断言 26 件（mesh 21 / error 2 / integration 3）、stub 断言 2 件、断言ゼロ 9 件 |
| QA 状態 | **`PASS`**（TestTrace 取得済み。§2.1） |

**coverage 目標値を達成済みと書くことは、v10 `hard_fail`「テストの偽装」に該当する。**

## 5. 検収チェックリスト

- [ ] `Implemented` 判定に `path:startLine-endLine` + revision が有るか
- [ ] 依存宣言・DTO・目录のみを根拠に `Implemented` としていないか
- [ ] 実行できていない test を PASS と書いていないか
- [ ] 断言ゼロ test を有効 test として数えていないか
- [ ] カバレッジ数値を推測で記載していないか
- [ ] stub を隠した形になっていないかを確認したか

## 6. 関連文書

- [G5D10-SRC-002 0D 存在性判定](0D-Existence-Assessment.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)
- [ADVERSARIAL_AUDIT.md](../ADVERSARIAL_AUDIT.md) — 追加の欠陥報告
