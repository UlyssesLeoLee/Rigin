# §0. 参照リンク索引 (Reference Index)

> 📄 **文档 ID**: `G5D-REF-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [README](../README.md) ｜ ➡️ [01-input 入力プロファイル](../01-input/GemArc-5D-Input-Profile.md)

---

## 0.1 改訂履歴

| 版本 | 日期 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。参照スロット 15 種を定義し、全スロット空のため自動スキップとして登録 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v9.0 生成プロンプト | 上位依拠 |
| G5D-INV-000 | 本資料セット入口 (README) | 索引 |
| G5D-INP-001 | 入力プロファイル | 下流 |
| G5D-GRD-001 | 借用境界ガード | 下流（全次元の前提） |

## 0.4 適用範囲と読者

本書の対象は「参照元 input の登録と検収」までとする。参照元から内容を引き出す規則は
[03-guard](../03-guard/GemArc-5D-Borrow-Guard.md) と各次元文書が担当する。
読者：設計システム責任者、図集ビルド担当、レビュー委員長。

---

## 1. 参照リンクの位置づけ（最上位固定）

spec の冒頭規則「**参考链接必须放在最顶部**」を、本資料セットでは次の 2 段階で物理的に強制する。

1. **資料セット単位**：[`README.md`](../README.md) の先頭ブロックに参照リンク表を置く。本書の位置は §0 之后的第一个内容章であり、参照データを持たない。
2. **図集成果物単位**：`index.html` の先頭（ヘッダ直下）に参照リンク表を置く（build checklist 事項 [`04-output` §5](../04-output/GemArc-5D-Atlas-Output-Contract.md)）。

参照リンクは**本文中で最初に現れる事実データ**でなければならず、本書以降の出現箇所は「参照元の議論」に限られる。

---

## 2. スロット定義と現況

spec が規定する参照スロットは以下 15 種。**空文字列・空リストは「未記入」を意味し、自動スキップする**（`空字符串表示未填写，自动跳过`）。

| # | スロット（spec パス） | 種別 | 現在の値 | 状態 | 登記先 |
|---|---|---|---|---|---|
| 1 | `reference_github_repositories[].url` | GitHub | `""` | ⏭ 自動スキップ | §5.1 |
| 2 | `reference_github_repositories[].ref` | GitHub | `auto` | ⚙ 自動解決 | §5.1 |
| 3 | `reference_github_repositories[].use_as_target` | GitHub | `false` | ✅ 確定 | §3 |
| 4 | `project_input.website_url` | Web | `""` | ⏭ 自動スキップ | §5.2 |
| 5 | `project_input.target_git_repositories[]` | Git | `[]` | ⏭ 自動スキップ | §5.1 |
| 6 | `project_input.local_folders[]` | ローカル | `[]` | ⏭ 自動スキップ | §5.3 |
| 7 | `project_input.files_and_designs[]` | ファイル | `[]` | ⏭ 自動スキップ | §5.4 |
| 8 | `project_input.additional_reference_urls[]` | Web | `[]` | ⏭ 自動スキップ | §5.2 |
| 9 | `project_input.source_roles` | ロール | 4 種 | ✅ 確定 | §3 |
| 10 | `project_input.source_resolution` | 方針 | `auto` | ⚙ 自動解決 | §4 |
| 11 | `reference_look_and_feel.path` | ローカル | `""` | ⏭ 自動スキップ | §5.3 |
| 12 | `reference_look_and_feel.url` | Web | `""` | ⏭ 自動スキップ | §5.2 |
| 13 | `reference_look_and_feel.borrow` | 借用 | 4 種 | ✅ 確定 | §2.1 |
| 14 | `reference_look_and_feel.do_not_borrow` | 禁止 | 3 種 | ✅ 確定 | §2.2 |
| 15 | `reference_github_repositories.do_not_borrow` | 禁止 | 4 種 | ✅ 確定 | §2.2 |

**現況集計**：記入済み 0 件 / 自動スキップ 10 件 / 確定値 5 件。

### 2.1 `reference_look_and_feel.borrow` の帰属先

| borrow 項目 | 帰属次元 | 処理 |
|---|---|---|
| 布局 | D1 | そのまま D1 の抽出対象 |
| 配色 | D2 | そのまま D2 の抽出対象 |
| 交互方式 | D3 | そのまま D3 の抽出対象 |
| 信息階層 | **D1（横切観点）** | 新規次元を作らず、D1 の「配置順序・強調」節で扱う（§[D1 §5](../02-dimensions/GemArc-5D-D1-Layout.md)） |

### 2.2 `do_not_borrow` の全文（禁止借用清单）

spec 側の原文は次のとおり。**本資料セットでは変更せず、guard 文書へそのまま引き継ぐ**。

```
reference_github_repositories.do_not_borrow:
  - 目标业务事实
  - 数据库实体
  - 目标 API
  - 未核验许可证的素材与代码

reference_look_and_feel.do_not_borrow:
  - 任何目标业务事实
  - 原始项目的实体 ID
  - 未经授权的代码或文案
```

---

## 3. `source_roles` の割り当て規則

spec は 4 ロール（`primary` / `baseline` / `pattern` / `visual_reference`）を定義するが、**割り当て規則は与えていない**。以下を本図集の採用規則とする（未確定分は [`BACKLOG.md#B-02`](../BACKLOG.md)）。

| ロール | 定義 | 1 図集あたりの上限 | 採用条件 |
|---|---|---|---|
| `primary` | 図集が前提とする対象（目標の事実・画面・語彙を持つ） | 1 | 入力が複数ある場合、最も流域が高いもの 1 件のみ |
| `baseline` | 最低水準の比較基準線 | 1 | 「最低限これだけは満たす」の判定地用 |
| `pattern` | 構造・手法の借用元（D4／D5 の主根拠） | 3 | ライセンス検証通過していること |
| `visual_reference` | 外観・視覚の参照元（D1／D2 の主根拠） | 3 | 実訪問またはスクリーンショット証拠があること |

**排他規則**：`primary` は `use_as_target: false` のため、借用対象として D1–D5 のカード証拠に**なれない**（§[guard §3](../03-guard/GemArc-5D-Borrow-Guard.md)）。

---

## 4. `source_resolution: auto` の解決順序

spec は `auto` を指定するがアルゴリズムを与えないため、以下を本図集の解決規則とする。

```
1. files_and_designs      （最も具体的・ versions が固定される）
2. local_folders          （作業者のローカル実体）
3. target_git_repositories（pin 可能なリポジトリ）
4. reference_github_repositories
5. website_url / additional_reference_urls（最も流動的）
```

- **同一 topic の競合**：上の順序で先に登録されたものが勝ち、後続は「補完」ロール（`pattern` 等）に降格する。
- **解決不能時**：そのスロットは「未解決」として [`BACKLOG.md`](../BACKLOG.md) へ送る。**推測で URL／パスを補完してはならない**。
- **pin 義務**：`ref: auto` は解決時に**確定 commit SHA を記録**すること（§6）。

---

## 5. 種別ごとの検証義務

### 5.1 GitHub リポジトリ ／ 対象 Git リポジトリ

- リポジトリ到達可能であること（HTTP 200 / `git ls-remote` 成功）
- 解決した `ref` を **commit SHA** で記録
- ルートにライセンスファイルが存在すること（無ライセンス＝閲覧のみ）
- `role` / `purpose` を必ず記入（spec のコメント例に従う）

### 5.2 公開 Web サイト ／ 追加 URL

- 最終到達 URL を記録（短縮 URL・トラッキング付き URL を禁止）
- 取得日時（ISO 8601）を記録
- robots / アクセス制限大鼠の違反がないこと
- **HTML の見た目だけを理由に D1–D5 の証拠としない**（§[guard §6](../03-guard/GemArc-5D-Borrow-Guard.md)）

### 5.3 ローカルフォルダ ／ look_and_feel.path

- 絶対パスを記録（`ref: auto` の解決結果を添える）
- ビルド生成物（`dist/` / `target/` / `node_modules/`）を含まないこと
- 読取専用である（本資料作成フェーズはソースを変更しない）

### 5.4 設計文書・要件ファイル

- ファイル名・版・更新日を記録
- 文書内 ID 体系を記録（追跡性のため）
- 秘密情報（credential / token）を含まないこと

---

## 6. 証拠記録（Evidence Log）様式

参照元ごとに以下を記録する。**証拠なしのスロットは借用カードに使えない**。

| 字段 | 記入規則 | 例 |
|---|---|---|
| `slot` | spec のパス | `reference_github_repositories[0].url` |
| `locator` | URL / 絶対パス / 文件名 | `https://github.com/<org>/<repo>` |
| `resolved_ref` | commit SHA / 日時 / 版 | `a1b2c3d4…` |
| `role` | §3 の 4 ロール | `pattern` |
| `license` | SPDX 識別子 or `NONE` | `Apache-2.0` |
| `fetched_at` | ISO 8601 | `2026-10-21T12:46+09:00` |
| `verified` | `yes` / `no` + 理由 | `yes (HTTP 200)` |
| `note` | 未解決理由・制約 | `ref auto → main 存在しない、default=dev を使用` |

---

## 7. 投入登记表（記入例：①／ 空欄：未記入）

| # | スロット | 記入値 | role | ref 解決 | license | 備考 |
|---|---|---|---|---|---|---|
| 1 | `reference_github_repositories[0].url` | | | | | |
| 2 | `reference_github_repositories[1].url` | | | | | |
| 3 | `project_input.website_url` | | | | | |
| 4 | `project_input.target_git_repositories[0].url` | | | | | |
| 5 | `project_input.local_folders[0].path` | | | | | |
| 6 | `project_input.files_and_designs[0]` | | | | | |
| 7 | `reference_look_and_feel.path` | | | | | |
| 8 | `reference_look_and_feel.url` | | | | | |
| 9 | `additional_reference_urls[0]` | | | | | |

**記入済 0 / 9**。本表が全て埋まるまで、図集は `INPUT-PENDING` のまま据え置く（[QA_FINAL.md](../QA_FINAL.md)）。
