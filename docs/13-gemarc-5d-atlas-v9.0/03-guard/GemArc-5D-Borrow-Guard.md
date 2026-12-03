# §3. 借用境界ガード (Borrow Guard)

> 📄 **文档 ID**: `G5D-GRD-001` ｜ **版本**: v9.0 ｜ **作成日**: 2026-10-21 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v9.0 设计资料集
> ⬅️ [README](../README.md) ｜ ➡️ [04-output 出力コントラクト](../04-output/GemArc-5D-Atlas-Output-Contract.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v9.0 | 2026-10-21 | 初版発行。spec の 2 つの `do_not_borrow` を全文登記し、ライセンス検証・証拠要件・棄却記録を規定 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v9.0 | 上位依拠 |
| G5D-REF-001 | 参照リンク索引 | 借用元の記録 |
| G5D-OUT-001 | 出力コントラクト | 下流 |
| G5D-QA-000 | QA 報告 | 本ガードの検収結果 |

## 0.4 適用範囲と読者

本書は**全次元の前提**であり、D1 から D5 のどれについても適用する。
D5（[G5D-D5-001](../02-dimensions/GemArc-5D-D5-Technology-Solution.md)）は本ガードの実行部門にあたる。
読者：全員。

---

## 1. 禁止借用清单（do_not_borrow 原文）

spec は 2 箇所に禁止リストを持つ。**本図集はこれを変更しない。**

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

| 禁止項目 | 判定方法（機械的に確認できる基準） |
|---|---|
| 目标业务事实 | 目標側の用語（業務ドメイン名、機能名、人名、SNS の固有名詞）が混入していないか |
| 数据库实体 | テーブル名、エンティティ名、カラム名、ID 形式が現れていないか |
| 目标 API | エンドポイント名、リクエスト／レスポンスの項目名、API のバージョンが現れていないか |
| 未核验许可证的素材与代码 | `tech.license_evidence` が実パスを指しているか（[D5 §4](../02-dimensions/GemArc-5D-D5-Technology-Solution.md)） |
| 原始项目的实体 ID | 参照元の ID 体系（`PROJ-1234` 等）がそのまま写っていないか |
| 未经授权的代码或文案 | 出典と許諾の記録があるか。**「たぶんオープンソース」を認めない** |

## 2. ライセンス検証義務

| 状態 | 判定 | 扱い |
|---|---|---|
| SPDX 識別子が取れ、実パスが指せる | `verified` | 採用可 |
| ライセンスファイルはあるが SPDX が取れない | `unverified` | **保留**。読取のみは可、複製は不可 |
| ライセンスファイルが無い | `NONE` | 閲覧のみ。**コード・素材の実使用は不可** |

**「たぶん自由」とは記録しない。** 推測で埋めたライセンス欄は `MISSING` とする。

## 3. `primary` の排他（`use_as_target: false`）

`reference_github_repositories.use_as_target` は `false` である。这意味着参照リポジトリは
**借用元に的名称だけ**を持ち、中身を読み取ることを明示的にしていない。したがって、

- `primary` ロールの参照元は、D1 から D5 の**借用カードの証拠にならない**
- `primary` から引用できるのは、`borrow` / `do_not_borrow` の**リストそのもの**だけ
- 目標の実装を「参考_DELETE」の名前で登場させない

## 4. 証拠要件

借用カードには `evidence` が**必ず**付く。証拠の形は 4 種のみ。

| 種別 | 記述例 | 十分性 |
|---|---|---|
| ファイル位置 | `path/to/file.rs:120-138` | 十分 |
| コミット | `a1b2c3d4` | 単独では不足（§5 の内容記述を併記） |
| URL + 取得日 | `https://... (2026-10-21)` | 単独では不足（§5 の内容記述を併記） |
| 実測値 | `コントラスト 4.6:1（16px 通常・白背景）` | 単独で十分 |

**「見たとおり」「たぶん如此」の記述は証拠にならない。** 記録しない。

## 5. 借用語ではないもの（規範値）

以下の値は**参照先に依らない固定値**であり、借用カードに数えない。

- WCAG 2.2 AA のコントラスト比
- 状態集合の基準（[D3 §3](../02-dimensions/GemArc-5D-D3-Interaction.md)）
- 層の基準構成（[D4 §5](../02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md)）
- D5 の判定順序（[D5 §3](../02-dimensions/GemArc-5D-D5-Technology-Solution.md)）

これらは「図集が，规范として定めたもの」であり、「参照元から借りたもの」ではない。
図集には両者を**別枠で**表示し、混ぜない。

## 6. スクリーンショットだけの証拠

| 使える | 使えない |
|---|---|
| 見た目の存在（「この配置が存在する」）、画面固有の事実 | 寸法の一般化、構造の推定、色的推奨値への昇格 |

スクリーンショットに依る主張は必ず `scope: single-screen` を付ける。
**1 枚から規範を作らない。**

## 7. 未記入 ≠ 無し

`product_to_design` の各項目が空であることは「その条件が無い」ことを意味しない。
特に `architecture_constraints` と `nonfunctional_targets` について、

- 未記入 → **不明**
- 無し → 明示的に空と記載された状態

この 2 つを区別できないまま結論を書かない。区別できない場合は `INPUT-PARTIAL` として報告する
（[INP §3](../01-input/GemArc-5D-Input-Profile.md)）。

## 8. 棄却記録（Discard Log）

借用を棄却した場合は、**棄却した事実も記録する**。次の様式を [G5D-TPL-001 §7](../90-templates/GemArc-5D-Atlas-Card-Templates.md) に置く。

| 字段 | 記入内容 |
|---|---|
| `discard.source` | どの参照元のどの箇所か |
| `discard.reason` | §1 のどの禁止項目に触れたか |
| `discard.disposition` | `removed`（除去済み）/ `flagged`（要判断として残置） |
| `discard.by` | 判定者 |
| `discard.at` | 判定日 |

## 9. 例外の可否

`governance.reviewer_approval_for_exemption` は `false`、
`governance.uq_guard` は `inherit_enforced_rules` である。したがって、

- **本ガードに対する例外は作れない**（承認途径が閉じている）
- 既存のリポジトリ規約が本ガードより厳しい場合は、**厳しい方を採用**する
- 衝突が解決できない場合は、規則を緩めない。**[BACKLOG](../BACKLOG.md) へ送って判断を仰ぐ**

## 10. 検収チェックリスト

- [ ] 禁止 6 項目がいずれも判定基準とセットで記載されているか
- [ ] 全カードに `evidence` があるか（§4 の 4 種いずれか）
- [ ] `primary` を証拠に使っていないか（§3）
- [ ] 規範値（§5）が借用カードに混ざっていないか
- [ ] スクリーンショット由来の主張に `scope: single-screen` があるか
- [ ] 未記入を「無し」と書いていないか（§7）
- [ ] 棄却記録が残っているか（§8）
- [ ] 例外の承認経路を勝手に開けていないか（§9）

## 11. 関連文書

- [G5D-REF-001 参照リンク索引](../00-reference/GemArc-5D-Reference-Index.md)
- [G5D-TPL-001 カード様式](../90-templates/GemArc-5D-Atlas-Card-Templates.md)
- [QA_FINAL.md](../QA_FINAL.md) — 本ガードの検収結果
