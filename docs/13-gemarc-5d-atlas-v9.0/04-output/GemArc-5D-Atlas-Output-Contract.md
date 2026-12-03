# §4. 出力コントラクト (Atlas Output Contract)

> 📄 **文档 ID**: `G5D-OUT-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [03-guard 借用境界ガード](../03-guard/GemArc-5D-Borrow-Guard.md) ｜ ➡️ [05-governance 治理と境界](../05-governance/GemArc-5D-Governance-and-Task-Boundary.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。`output` 5 項（version / directory / entry / publish_dir / report）を契約として登記 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v9.0 | 上位依拠（`output` ブロック） |
| G5D-I18N-001 | 言語マトリクス | 下流（UI 言語の規定） |
| G5D-D5-001 | D5 合法复用技术方案 | 前提（成果物に実行時依存を残さない） |

## 0.4 適用範囲と読者

本書は**図集の実行成果物**（`index.html` と `dist/`）の置き場所・構成・ビルド条件を規定する。
本資料セット（`docs/13-...`）は**仕様**であり、成果物そのものではない。
読者：図集ビルド担当、レビュー委員長。

---

## 1. 出力隔離（version isolation）

spec の `output` ブロックは次のとおり。

| 字段 | 値 | 本図集での扱い |
|---|---|---|
| `version` | `v9.0` | ディレクトリ名と文書版に必ず含める |
| `directory` | `./gemarc-5d-atlas-v9.0` | 実行時の作業ディレクトリ。**本資料セットの置き場所とは別** |
| `entry` | `index.html` | 図集の入口。`file://` で直接開けること |
| `publish_dir` | `dist` | 公開・配布用の成果物ディレクトリ |
| `report` | `QA_FINAL.md` | 図セット全体の QA 報告 |

**隔離規則**：

1. **版の切替で上書きしない。** `v9.0` の成果物は `gemarc-5d-atlas-v9.0/` に留まり、他版と混在しない。
2. **資料と成果物を同一ディレクトリに置かない。** 仕様（`docs/13-...`）と実行物（`./gemarc-5d-atlas-v9.0`）は別のツリーに分ける。
3. **成果物には版の明記を必須とする。** `index.html` のフッターに `Atlas v9.0` を出す。

## 2. ディレクトリ構成（図集の実行時）

```
gemarc-5d-atlas-v9.0/          作業ルート（spec output.directory）
├── index.html                 入口（UI 言語 zh-CN、参考リンクを先頭に置く）
├── dist/                      公開成果物（publish_dir）
│   ├── index.html             ビルド済み単一ファイル
│   └── assets/                同梱資産（画像・フォント・スタイル）
└── cards/                     借用カードの中身（1 カード 1 ファイル）
    ├── D1-<card-id>.json
    ├── D2-<card-id>.json
    └── ...
```

**`dist/` に出典を含めない。** 出典は `index.html` の先頭と各カード内に記載する
（[REF §1](../00-reference/GemArc-5D-Reference-Index.md)）。

## 3. 生成物と根拠資料のトレーサビリティ

| 成果物の部分 | 根拠資料 | 検証方法 |
|---|---|---|
| 参考リンク表（先頭） | `00-reference` §2 | 登録数と `evidence` の有無を照合 |
| D1 セクション | [G5D-D1-001](../02-dimensions/GemArc-5D-D1-Layout.md) | カード様式 §4 の字段がすべて存在 |
| D2 セクション | [G5D-D2-001](../02-dimensions/GemArc-5D-D2-Color.md) | 同上 + コントラスト比の前提記載 |
| D3 セクション | [G5D-D3-001](../02-dimensions/GemArc-5D-D3-Interaction.md) | 同上 + 状態集合の充足 |
| D4 セクション | [G5D-D4-001](../02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md) | 同上 + 業務用語の不在 |
| D5 セクション | [G5D-D5-001](../02-dimensions/GemArc-5D-D5-Technology-Solution.md) | 同上 + ライセンス証拠 |
| 境界注記（各カード） | [G5D-GRD-001](../03-guard/GemArc-5D-Borrow-Guard.md) | 禁止項目の違反が 0 件 |
| QA 報告 | `QA_FINAL.md` | 判定と入力数の整合 |

**Traceability の原則**：成果物の各節に対応する資料 ID を必ず明示する。
対応が示せない節は、**成果物に含めない**。

## 4. 命名規則

| 対象 | 規則 | 例 |
|---|---|---|
| 図集ディレクトリ | `gemarc-5d-atlas-<version>` | `gemarc-5d-atlas-v9.0` |
| カードファイル | `<dimension>-<card-id>.json` | `D2-token-layers.json` |
| カード ID | `<dimension>-<slug>` | `D2-token-layers` |
| カード内フィールド | 辞書式 `snake_case`、一次キーは `dimension` | `color.contrast_pairs` |

## 5. ビルド手順（オフライン条件）

`execution_environment`（[G5D-GOV-001 §3](../05-governance/GemArc-5D-Governance-and-Task-Boundary.md)）から導かれる必須条件。

| # | 条件 | 検証方法 |
|---|---|---|
| 1 | `file://` で `index.html` が開ける | ブラウザにドラッグして**通信なしで**表示できる |
| 2 | ネットワーク通信が不要 | DevTools の Network で外部リクエストが 0 件 |
| 3 | CDN を参照しない | HTML 内の外部 URL が 0 件 |
| 4 | 閲覧に npm を要しない | 静的 HTML だけで完結する |
| 5 | 参考リンクが先頭にある | 画面上部（ヘッダ直下）に表示 |
| 6 | UI 言語は `zh-CN` | [G5D-I18N-001 §2](../06-i18n/GemArc-5D-Language-Matrix.md) に従う |

**ビルド順**：カード JSON の検収 → 索引の生成 → 単一 HTML への埋め込み → `dist/` への書き出し。
工程に npm を使うのは**開発時のみ**（`npm_allowed_for_development: true`）。

## 6. 今回未生成物の明示

| 成果物 | 今回の状態 | 理由 |
|---|---|---|
| `gemarc-5d-atlas-v9.0/index.html` | **未生成** | 参照元 0 件で描画すべきカードが存在しない。`task.allow_app_implementation: false` |
| `gemarc-5d-atlas-v9.0/dist/` | **未生成** | 同上 |
| 借用カード JSON | **0 件** | 借用元なし |
| QA 報告 | **生成済み** | 本資料セット内に `QA_FINAL.md` として作成 |

**「未生成」を「空で生成済み」と書かない。** 理由と根拠を必ず添える。

## 7. 検収チェックリスト

- [ ] 成果物ディレクトリが版の分離を保っているか
- [ ] 資料と成果物が同一ツリーに混在していないか
- [ ] 各節に根拠資料 ID があるか
- [ ] `dist/` に参考文献が漏れていないか
- [ ] 6 項のビルド条件が全て通っているか（§5）
- [ ] 未生成物とその理由が明記されているか（§6）

## 8. 関連文書

- [G5D-REF-001 参照リンク索引](../00-reference/GemArc-5D-Reference-Index.md)
- [G5D-I18N-001 言語マトリクス](../06-i18n/GemArc-5D-Language-Matrix.md)
- [G5D-TPL-001 カード様式](../90-templates/GemArc-5D-Atlas-Card-Templates.md)
- [QA_FINAL.md](../QA_FINAL.md)
