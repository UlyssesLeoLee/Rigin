# §90. アトラスカード様式 (Atlas Card Templates)

> 📄 **文档 ID**: `G5D-TPL-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [06-i18n 言語マトリクス](../06-i18n/GemArc-5D-Language-Matrix.md) ｜ ➡️ [QA_FINAL.md](../QA_FINAL.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。共通ヘッダと 5 次元のボディ様式を確定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| G5D-D1-001 〜 G5D-D5-001 | 各次元文書 | 上流（ボディの字段定義） |
| G5D-GRD-001 | 借用境界ガード | 前提（`evidence` と `confidence` の条件） |

## 0.4 適用範囲と読者

本書は**カードの型紙**である。実カードは 1 次元につき 1 ファイルで作成する
（[OUT §2](../04-output/GemArc-5D-Atlas-Output-Contract.md)）。
読者：図集ビルド担当、レビュー委員長。

---

## 1. 共通ヘッダ（全次元に共通）

| 字段 | 必須 | 記入規則 |
|---|---|---|
| `card_id` | ✅ | `<dimension>-<slug>`（[OUT §4](../04-output/GemArc-5D-Atlas-Output-Contract.md)） |
| `dimension` | ✅ | `D1` 〜 `D5` |
| `title` | ✅ | 1 行。借用した**手法**の名前。借用元の固有名詞は使わない |
| `source.slot` | ✅ | spec 上のスロットパス |
| `source.locator` | ✅ | URL / 絶対パス / ファイル名 |
| `source.resolved_ref` | ✅ | commit SHA / 取得日時 / 版 |
| `source.role` | ✅ | `pattern` / `baseline` / `visual_reference`（`primary` は不可） |
| `license` | ✅ | SPDX 識別子 or `MISSING` or `NONE`（[guard §2](../03-guard/GemArc-5D-Borrow-Guard.md)） |
| `evidence` | ✅ | [guard §4](../03-guard/GemArc-5D-Borrow-Guard.md) の 4 種のいずれか |
| `confidence` | ✅ | `measured` / `observed` / `assumed`。**`assumed` は採用不可** |
| `scope` | 任意 | `general` / `single-screen`（スクリーンショット由来のものは必ず `single-screen`） |
| `verdict` | ✅ | `adopt` / `reject` / `hold` |
| `recorded_at` | ✅ | ISO 8601 |

## 2. D1 ボデ（Layout）

| 字段 | 記入内容 |
|---|---|
| `layout.skeleton` | グリッド／flex 構成 |
| `layout.spacing_scale` | スペーシング列 |
| `layout.density` | 密度 3 段階の定義と採用場面 |
| `layout.breakpoints` | 境界値と、境界で**何が**変わるか |
| `layout.hierarchy_rules` | 階層を分ける手段の優先順位 |

## 3. D2 ボデ（Color）

| 字段 | 記入内容 |
|---|---|
| `color.token_layers` | primitive / semantic / component の 3 層が成立するか |
| `color.role_map` | semantic token と役割の対応 |
| `color.contrast_pairs` | 組み合わせ別の実測比。**前提（サイズ・太さ・テーマ）必須** |
| `color.theme_mode` | `light` / `dark` / `both` と切替方法 |
| `color.non_color_cues` | 色以外の補助手段 |
| `color.value_source` | `spec-neutral` / `borrowed-value` |

## 4. D3 ボデ（Interaction）

| 字段 | 記入内容 |
|---|---|
| `interaction.state_set` | [D3 §3](../02-dimensions/GemArc-5D-D3-Interaction.md) の基準集合との対応。不足は `missing` |
| `interaction.transitions` | 行為と遷移先の表 |
| `interaction.feedback` | フィードバックの種類と実時間 |
| `interaction.focus_order` | フォーカス順序の規則 |
| `interaction.keyboard_map` | キー割り当て |
| `interaction.recovery` | 失敗からの復帰動線の有無 |

## 5. D4 ボデ（Engineering Model）

| 字段 | 記入内容 |
|---|---|
| `model.layers` | 層と責務 |
| `model.dependency_rule` | 許される参照方向と禁止方向 |
| `model.naming` | 型 / モジュール / ファイルの規約 |
| `model.error_model` | 結果と失敗の表現方針 |
| `model.di` | 注入方式 |
| `model.test_layers` | 層とテスト種別の対応 |
| `model.fixtures` | テストデータの置き場所 |

## 6. D5 ボデ（Technology Solution）

| 字段 | 記入内容 |
|---|---|
| `tech.name` / `tech.version` | 名前と固定版 |
| `tech.license_spdx` | SPDX 識別子 |
| `tech.license_evidence` | ライセンス本文の取得元パス |
| `tech.offline_ok` | オフライン成立性 |
| `tech.maintenance` | 最終更新と運営主体 |
| `tech.fits` | 導入目的への適合 |
| `tech.size_and_deps` | 容量と間接依存 |
| `tech.alternatives` | 代わりの候補 |
| `tech.verdict` | `adopt` / `reject` / `hold` |

## 7. 棄却記録様式

```yaml
discard:
  source: "<参照元スロット>:<箇所>"
  reason: "do_not_borrow:<禁止項目>"
  disposition: "removed | flagged"
  by: "<判定者>"
  at: "<YYYY-MM-DD>"
```

## 8. 投入からカード生成までのチェックリスト

- [ ] スロットに実値が入ったか（空なら自動スキップし、カードを作らない）
- [ ] `source.role` が `primary` でないか
- [ ] `license` が `MISSING` / `NONE` でない場合、証拠があるか
- [ ] `evidence` が 4 種のいずれかで記入されているか
- [ ] `confidence: assumed` でないか
- [ ] 禁止借用 6 項目の違反がないか
- [ ] `verdict` と根拠が対になっているか
- [ ] 画面固有の主張に `scope: single-screen` があるか

## 9. 記入雛形（未記入の状態）

```yaml
card_id: ""
dimension: ""
title: ""
source:
  slot: ""
  locator: ""
  resolved_ref: ""
  role: ""
license: ""
evidence: ""
confidence: ""
scope: ""
verdict: ""
recorded_at: ""
# 次元別のフィールドは全て未記入（""）— 空のまま投入しない
```

> 📌 雛形の空欄は**未記入**を表す。空欄を埋めるために推測を入れない。
> 埋まらない項目は [BACKLOG.md](../BACKLOG.md) へ送る。
