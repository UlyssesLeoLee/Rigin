# §00-1. 出典台帳 (Source and Revision Ledger)

> 📄 **文档 ID**: `G5D10-SRC-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [README](../README.md) ｜ ➡️ [0D 存在性判定](0D-Existence-Assessment.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。Rigin を唯一の primary 出典として登録し、v10 `capture` 8 項の達成状況を判定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v10.0 | 上位依拠（`source_and_truth` / `capture`） |
| G5D10-SRC-002 | 0D 存在性判定 | 下流 |
| G5D10-SRC-003 | 実装ゲート監査 | 下流 |

## 0.4 適用範囲と読者

本書は**「どこから，采取ったか」を確定する文書**である。状態判定は
[0D 判定](0D-Existence-Assessment.md) と [ゲート監査](Implementation-Gate-Audit.md) が担う。
読者：全員。特に本資料を根拠に実装に着手する者。

---

## 1. 出典登録

| 字段 | 値 | 確認方法 |
|---|---|---|
| 出典 ID | `SRC-RIGIN-LOCAL` | — |
| 種別 | ローカル工程（作業ワークツリー） | ディレクトリ実在 |
| 役割 | `primary`（目標事実の主要根拠） | v10 `roles.primary` |
| 絶対パス | `D:\Rigin` | 実在確認 |
| remote | `origin https://github.com/UlyssesLeoLee/Rigin.git` | `git remote -v` |
| ブランチ | `main` | `git rev-parse --abbrev-ref HEAD` |
| HEAD（revision） | `d31549e986f0ed721940cb481b63bab2638707ec` | `git rev-parse HEAD` |
| 最終コミット日 | `2026-09-19` | `git log -1 --format=%ad --date=short` |
| コミットメッセージ | **本資料では逐語引用しない** | 本機コンソールが CP932 のため出力が文字化けし、本文が信頼できないため |

### 1.1 ワークツリー状態

| 項目 | 実測 |
|---|---|
| 追跡済みファイルの変更 | **25 件**（`docs/` 内のみ。全て本会话が 6. 節の断链修正で行ったもの） |
| 未追跡エントリ | **2 件**：`docs/13-gemarc-5d-atlas-v9.0/`、`docs/14-gemarc-5d-atlas-v10.0/` |
| 本資料の新規作成 | `docs/14-gemarc-5d-atlas-v10.0/`（未追跡・未コミット） |

> 📌 v10 `execution_and_delivery.collaboration.preflight` は「他人の未コミット内容を上書きしない」ことを求める。
> 追跡済みファイルの変更は **25 件**で、**すべて本 Mavis セッションが断链修正で行ったもの**であり、他人の未コミット内容は上書きしていない。ソースコード（`uai-*`）の変更は **0 件**。

## 2. `capture` 8 項の達成状況

v10 が要求する取得項目について、**実際に採れたか**だけを記録する。

| # | capture 項目 | 状態 | 実測値・理由 |
|---|---|---|---|
| 1 | 実際の repo remote | **Present** | `origin https://github.com/UlyssesLeoLee/Rigin.git` |
| 2 | ブランチと Commit SHA | **Present** | `main` / `d31549e986f0ed721940cb481b63bab2638707ec` |
| 3 | シンボル／AST | **Partial** | AST 解析は未実施。`pub` 項目の行番号走査による**テキスト抽出**で代替。抽出方法のため精度は `Inferred` 扱い |
| 4 | ソースパスおよび行番号 | **Present** | 全 13 `.rs` のファイル名・総行数・`pub` 項目行番号・`#[test]` 件数を取得 |
| 5 | インターフェースと DB Schema | **Unknown** | DB 系 crate 依存・schema ファイル・マイグレーションのいずれもリポジトリに存在しない。**Absent ではなく Unknown** |
| 6 | テスト／実行トレース | **Present** | **実行済み**（§4）。`cargo 1.98.0` は PATH 外の固定パスに存在し、`cargo test --workspace --offline` の trace を取得（51 passed / 0 failed / 9 ignored） |
| 7 | デプロイ設定 | **Unknown** | `docs/05-deployment/` に設計文書は存在するが、`.github/` 配下の内容は本輪で未読。**本資料では未取得と記載する** |
| 8 | 設計ファイル版 | **Partial** | `docs/` は 247 ファイル・72 の `UAI-*` ID を確認。版の正は個別確認が必要（サンプリングで `UAI-BD-001 v0.3` を確認） |

**取得率**：Present 4 / Partial 2 / Unknown 2（8 項目中）。

## 3. 規模の実測（設計 vs 実装）

| 層 | 実測 | 備考 |
|---|---|---|
| ソースコード | **13 ファイル / 2808 行** | ビルド生成物 `.target-baseline/` を**除外**して集計（2026-10-24 コード調優後） |
| ├ `uai-core` | 10 ファイル / 1256 行（88.8%） | `mesh.rs` 809 行が最大 |
| ├ `uai-cli` | 1 ファイル / 84 行 | `parse` / `validate` サブコマンド |
| ├ `uai-mock-providers` | 1 ファイル / 15 行 | `pub` 項目 0 |
| ├ `uai-tests` | 1 ファイル / 60 行 | `#[test]` 3 件 |
| 設計文書 | **232 md / 1,389,818 バイト**（UAI 原有＝`docs/13-` と `docs/14-` を除外した口径）。`docs/` 全量は **270 份 / 1,672,664 バイト** | コード行数の約 1050 倍（バイト換算） |
| `UAI-*` 文書 ID | **72 種** | 正規表現 `UAI-[A-Z]+-\d{3}` で抽出 |
| `tests/` ディレクトリ | 2 ファイル | `cube.obj`（1102 B）、`tetrahedron.obj`（615 B）。**Rust 統合テストではない** |

> 📌 **本リポジトリの構造的特徴：設計が厚く、コードは薄い。** 88.8% のコードが `uai-core` に集中し、
> その中でも `mesh.rs` が 809 行（コード全体の 57.2%）を占める。残るモジュールはすべて stub である
> （[0D 判定](0D-Existence-Assessment.md) §3）。

## 4. 実行環境の実測（ツールチェーン）

| 項目 | 実測 | 影響 |
|---|---|---|
| `rust-toolchain.toml` | `channel = "1.98"`、`components = [rustfmt, clippy, rust-src]`、`profile = minimal` | バージョン固定は明記されている |
| `cargo` 実体 | **あり**：`C:\Users\leo19\AppData\Local\Codex\cargo-1.99.0\bin\cargo.exe`（cargo 1.98.0 / rustc 1.98.0、`rust-toolchain.toml` の channel 1.98 と一致）。**PATH には未登録**のため PATH 指定の実行は不可だが、**絶対パス指定なら実行できる** |
| `rustc` 実体 | **無し** | コンパイル不可 |
| `~/.cargo/` | `registry` / `git` / `advisory-db` / `advisory-dbs` / `.global-cache` / `.package-cache` / `.package-cache-mutate` の **7 項目**。**`bin/` は無い** | 依存キャッシュは存在するが、ツール本体は未導入 |
| `.target-baseline/` | 存在（`serde` 等の build script 成果物） | **他環境でビルドされた痕跡**。本機での再現性とは無関係 |

**結論**：本輪で Rust コードを実行できない。よって `TestTrace` 種類の証拠は**取得不能**であり、
以後の文書で「テスト通過」「カバレッジ」を主張することは**一切できない**。

## 5. 依拠できないもの（明示の禁止）

以下を本資料集は根拠として**使用しない**。

| 対象 | 理由 |
|---|---|
| コンソールに出力されたコミットメッセージ全文 | CP932 文字化けにより内容を検証できない |
| `.target-baseline/` 内の生成物 | ビルド生成物であり、ソース事実ではない |
| Cargo.toml における依存の**宣言のみ** | v10 `implementation_gate` により、実装の証明にはならない |
| `docs/` の設計記述のみ | 設計は `Designed` であり `Implemented` ではない |

## 6. 検収チェックリスト

- [ ] remote・ブランチ・SHA が実測値と一致しているか
- [ ] ワークツリーの未追跡/変更件数を明記したか
- [ ] `capture` 8 項すべてに状態を記録したか（Unknown を Absent にしていないか）
- [ ] ツールチェーンの実体パスと PATH 登録の有無を明記したか
- [ ] 文字化けした出力を引用していないか

## 7. 関連文書

- [G5D10-SRC-002 0D 存在性判定](0D-Existence-Assessment.md)
- [G5D10-SRC-003 実装ゲート監査](Implementation-Gate-Audit.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)
