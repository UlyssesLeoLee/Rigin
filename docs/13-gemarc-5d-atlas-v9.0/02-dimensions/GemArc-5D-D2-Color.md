# §2. D2 色彩 (Color)

> 📄 **文档 ID**: `G5D-D2-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [D1 レイアウト](GemArc-5D-D1-Layout.md) ｜ ➡️ [D3 交互](GemArc-5D-D3-Interaction.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。spec `borrow[1]`「色彩」と `reference_look_and_feel.borrow[1]`「配色」を D2 に集約。semantic token 3 層とコントラスト判定を規定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| G5D-REF-001 | 参照リンク索引 | 上流（借用元） |
| G5D-GRD-001 | 借用境界ガード | 前提（ライセンス未検証の素材禁止） |
| G5D-D1-001 | D1 レイアウト | 上流（D1 確定後に配色） |

## 0.4 適用範囲と読者

D2 は**色の役割と視覚的手`**承担する。目标是「どんな意味の色をいつ使うか」であり、「漂亮的颜色推荐」。
D2 は、**色の役割分担と視覚的手**を規定する。目的は「どんな意味の色をいつ使うか」であって、「好看的颜色推荐」ではない。

---

## 1. 定義と 5D 内の位置づけ

D2 は、色を **primitive（生の値）→ semantic（意味）→ component（部品）** の 3 層で規定する次元である。
3 層分離の理由は、色を hex で直接書くと「意味」がコードに散らばり、後で一括変更できないため。
D2 は D1 の確定に依存する（意味を担わせる場所が決まって初めて、色に役割を付与できる）。

## 2. 借用範囲 / 禁止範囲

| 区分 | 内容 |
|---|---|
| ✅ 借用できる | 色相の**役割分担**（どの色が destructive / success / info を担うか）、コントラスト実測値、明暗テーマの扱い方、Semantic token の命名規則、彩度・明度の相対関係 |
| ❌ 借用できない | 参照元の**実品牌カラー値**（「この赤が Brand Red」等の固有資産）、ロゴ・ tricked asset の色、ライセンス未検証の素材由来の色 |
| 🔒 条件付き | 「この青は大牌」等の**造語**。参照元の命名根拠が確認できない場合 `assumed` として採用不可 |

> 📌 色の hex 値自体は**著作权の対象ではない**が、参照元のブランド資産（ロゴ・配色規定文書・トークン定義） は
> ライセンス未検証なら採用しない（[guard §2](../03-guard/GemArc-5D-Borrow-Guard.md)）。

## 3. 抽出手順（Step）

```
Step 1  token 定義を 3 層に分解して読む（primitive: --red-500 / semantic: --color-danger / component: --btn-danger-bg）
Step 2  semantic token ごとに「役割」を 1 行で書く（何の信号を表すか）
Step 3  主要組み合わせ（text/background, border/background, icon/background）のコントラスト比を実測する
Step 4  明暗両テーマの有無と、切替方法（class / data-attr / media query）を記録する
Step 5 は省略しない。色のみに依存した状態表現（例: 成功が緑だけ）は、借用候補から**除外**する。
```

**Step 5 は省略しない。** 色のみに依存した状態表現（例: 成功が緑だけ）は、借用候補から**除外**する。

## 4. アトラスカード様式

共通ヘッダに加えて、以下得快。

| 字段 | 記入内容 |
|---|---|
| `color.token_layers` | primitive / semantic / component の 3 層が成立しているか（Yes/No） |
| `color.role_map` | semantic token → 役割（1 行 1 役割） |
| `color.contrast_pairs` | 対象組み合わせごとの実測コントラスト比（例: text-on-bg 4.6:1） |
| `color.theme_mode` | `light` / `dark` / `both` ／切替方法 |
| `color.non_color_cues` | 状態表現のうち色以外の補助手段（有無と具体） |
| `color.value_source` | `spec-neutral`（規範値を新規定義）／`borrowed-value`（参照元の実値、ライセンス検証必須） |
| `evidence` | token 定義ファイル + 行番号、コントラスト算出の前提（フォントサイズ・太さ） |
| `confidence` | `measured` / `observed` / `assumed`（採用不可） |

## 5. コントラスト判定（目標値の扱い）

`product_to_design.nonfunctional_targets` は**未記入**（[INP §2](../01-input/GemArc-5D-Input-Profile.md)）である。
したがって本図集では、次を**目標値ではなく業界標準の推奨値**として併記し、目標値としては記録しない。

| 対象 | 推奨下限 | 出典 |
|---|---|---|
| 本文テキスト（通常サイズ） | 4.5:1 | WCAG 2.2 AA |
| 大きなテキスト（18.66px bold 以上、または 24px 以上） | 3:1 | WCAG 2.2 AA |
| UI コンポーネントの境界・アイコン | 3:1 | WCAG 2.2 AA |
| フォーカスインジケータ | 3:1（隣接色比） | WCAG 2.2 AA |

> ⚠️ 上記は**参照先に依存しない固定値**であり、「借用カード」には数えない（[guard §5](../03-guard/GemArc-5D-Borrow-Guard.md)）。
> 目標側の NFR が投入されたら、本表は目標値の記載に置き換わる。

## 6. 空入力時の挙動

| 状況 | 挙動 |
|---|---|
| 参照元なし（今回） | 借用カード **0 枚**。§5 の推奨値のみを「規範値」として保持。Semantic token の具体値は**書かない**。 |
| 参照元はあるがライセンス未検証 | 色値の採用を見送り、**役割分担のみ**を借用可とする（[guard §2](../03-guard/GemArc-5D-Borrow-Guard.md)） |
| 明暗テーマ未対応 | `theme_mode: light` のみ。ただし「両対応が必要」を根拠にはしない（[INP §2](../01-input/GemArc-5D-Input-Profile.md) §2 の注意） |

## 7. 検収チェックリスト

- [ ] semantic token が意味ではなく、一次色値ではなく「役割」で借入していないか
- [ ] コントラスト比に**前提条件**（サイズ・太さ・テーマ）が付いているか
- [ ] `non_color_cues` が記入されているか（色のみ依存の除外判定に必要）
- [ ] 目標 NFR を空欄のまま「達成済み」と書いていないか
- [ ] 参照元のブランド資産由来の色を入れていないか

## 8. 関連文書

- [G5D-D1-001 D1 レイアウト](GemArc-5D-D1-Layout.md) — 上流依存
- [G5D-GRD-001 借用境界ガード](../03-guard/GemArc-5D-Borrow-Guard.md) — ライセンス検証
- [G5D-D5-001 D5 合法复用技术方案](GemArc-5D-D5-Technology-Solution.md) — 色計算ライブラリの採否
- [G5D-TPL-001 カード様式](../90-templates/GemArc-5D-Atlas-Card-Templates.md)
