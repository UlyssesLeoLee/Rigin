# §6. 言語マトリクス (Language Matrix)

> 📄 **文档 ID**: `G5D-I18N-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [05-governance 治理と境界](../05-governance/GemArc-5D-Governance-and-Task-Boundary.md) ｜ ➡️ [90-templates カード様式](../90-templates/GemArc-5D-Atlas-Card-Templates.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。spec の `languages` ブロックを文書単位に展開 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v9.0 | 上位依拠（`languages` ブロック） |
| G5D-OUT-001 | 出力コントラクト | 下流（UI 言語） |

## 0.4 適用範囲と読者

本書は**どの文書をどの言語で書くか**を固定する。読者が迷ったときの実装判断である。
読者：全員。特にレビューで「簡体字で書くべきか」を議論する箇所 ).

---

## 1. spec の言語設定

| 字段 | 値 | 実効 |
|---|---|---|
| `ui` | `zh-CN` | 図集画面（`index.html`）の言語 |
| `supported` | `zh-CN` / `ja-JP` / `en-US` | 図集が扱える 3 言語 |
| `formal_documents` | `ja-JP` | **正式文書の言語** |
| `report` | `zh-CN` | **報告の言語** |

## 2. 文書別言語マトリクス

| 文書 | 言語 | 根拠 |
|---|---|---|
| `README.md` | zh-CN | 入口＝読者の導線。UI に準ずる |
| `00-reference/GemArc-5D-Reference-Index.md` | ja-JP | 正式文書 |
| `01-input/GemArc-5D-Input-Profile.md` | ja-JP | 正式文書 |
| `02-dimensions/GemArc-5D-D1-Layout.md` | ja-JP | 正式文書 |
| `02-dimensions/GemArc-5D-D2-Color.md` | ja-JP | 正式文書 |
| `02-dimensions/GemArc-5D-D3-Interaction.md` | ja-JP | 正式文書 |
| `02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md` | ja-JP | 正式文書 |
| `02-dimensions/GemArc-5D-D5-Technology-Solution.md` | ja-JP | 正式文書 |
| `03-guard/GemArc-5D-Borrow-Guard.md` | ja-JP | 正式文書 |
| `04-output/GemArc-5D-Atlas-Output-Contract.md` | ja-JP | 正式文書 |
| `05-governance/GemArc-5D-Governance-and-Task-Boundary.md` | ja-JP | 正式文書 |
| `06-i18n/GemArc-5D-Language-Matrix.md`（本書） | ja-JP | 正式文書 |
| `90-templates/GemArc-5D-Atlas-Card-Templates.md` | ja-JP | 正式文書 |
| `QA_FINAL.md` | **zh-CN** | 報告（`report: zh-CN`） |
| `BACKLOG.md` | **zh-CN** | 報告に準ずる運用文書 |

## 3. 用語の固定

| 種別 | 規則 | 例 |
|---|---|---|
| `do_not_borrow` の項目 | **原文のまま**保持し、和訳しない | `数据库实体` |
| `borrow` の項目 | 原文保持。日本語訳を括弧で添える | `布局`（レイアウト） |
| 英語の技術用語 | 日本語訳を作らず原綴で書く | `Breakpoint` / `gutter` / `SPDX` |
| 文档 ID | `G5D-<区分>-<連番>` の大文字 | `G5D-D1-001` |
| 図集カード ID | `<dimension>-<slug>` | `D2-token-layers` |

**和訳で意味を動かさない。** 特に `目标业务事实` のような不正確な訳を作り直さないこと。
spec の語はそのまま固定する。

## 4. 表記規則

| 対象 | 規則 | 例 |
|---|---|---|
| 日付 | ISO 8601 | `2026-10-21` |
| 版 | `v<major>.<minor>` | `v9.0` |
| 図集版 | ディレクトリ名に埋め込む | `gemarc-5d-atlas-v9.0` |
| 文末 | 常体（〜する） | 「書き出す」 |
| 図表 | 見出しを `##` に揃え、番号は `§` で示す | `§5` |
| 分隔 | 縦棒 + 半角スペース | `A ｜ B` |
| 禁止 | 創英字・旧字体・簡体字の混入 | — |

## 5. `en-US` の扱い

- `supported` に含まれるが、**今回の資料では使用しない**（対象言語が投入されていない）
- 図集を実装する段階で、UI 文字列にのみ en-US を追加する
- **正式文書を en-US 化しない**（`formal_documents: ja-JP` が優先）

## 6. 未解決事項

| 事項 | 状態 | 参照 |
|---|---|---|
| ja-JP 正文に zh-CN の語（例：`布局`）を併記すること自体が未確定 | 現時点では併記する。**[BACKLOG#B-05](../BACKLOG.md)** で方針を確定する | B-05 |
| 報告（QA / BACKLOG）を ja-JP に揃えるか | 現時点で `report: zh-CN` に従い zh-CN | B-05 |

## 7. 検収チェックリスト

- [ ] 各文書の言語が §2 の割当と一致しているか
- [ ] `do_not_borrow` の語が原文のままか
- [ ] 日付・版・文档 ID が §4 の形式に従っているか
- [ ] 簡体字が ja-JP 正文に混ざっていないか
- [ ] 英語用語が原綴で書かれているか

## 8. 関連文書

- [G5D-OUT-001 出力コントラクト](../04-output/GemArc-5D-Atlas-Output-Contract.md) — UI 言語の適用先
- [G5D-GRD-001 借用境界ガード](../03-guard/GemArc-5D-Borrow-Guard.md) — 用語原文の保持
- [BACKLOG.md](../BACKLOG.md)
