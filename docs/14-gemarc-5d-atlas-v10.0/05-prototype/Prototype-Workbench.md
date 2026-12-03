# §05. プロトタイプワークスペース (Prototype Workbench)

> 📄 **文档 ID**: `G5D10-PRT-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [D5 因果ラボ](../04-dimensions/D5-Causal-Lab.md) ｜ ➡️ [真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)

**本輪の実装状態：`NOT_BUILT`** — 本書は仕様であり、動いている製品ではない。

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。Konva 編集器・DOM プレビュー・Action DSL の仕様 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

プロトタイプは**製品プロトタイプ**であり、図集の第六次元ではない。
読者：UI 設計者、プロトタイプ実装者。

---

## 1. 位置づけ

| 項目 | 内容 |
|---|---|
| 場所 | 主ナビゲーションの**独立ワークスペース** |
| 次元性 | **次元ではない**（[情報配置 §1](../02-ia/Information-Placement-Matrix.md)） |
| 必須 | 生成時点から**操作可能な多タブ**を持つ。**将来の空メニューにしない** |
| 出典が無い場合 | 最低 **3 つ**の `Designed` / `Hypothetical` と明示した**操作可能な**例タブを生成する。**目標製品を偽装しない** |

## 2. サブタブ（6 種）

`页面と画面` / `可視編集` / `交互プレビュー` / `状態と Case` / `コンポーネントライブラリ` / `設計とテスト`

**複数画面**：Screen タブの切替 / 閉 / 並び替え / 復元。
`Tablist`・`aria-selected`・キーボード操作は**セマンティクス仕様に従う**。

## 3. Konva 編集器（15 項目）

`Stage` / `Layer` / `Transformer` / `Drag` / `Resize` / `Selection` / `MultiSelection` /
`Snap` / `Grid` / `Alignment` / `Group` / `ZOrder` / `Undo` / `Redo` / `Hotspot`

> 📌 **Konva.js のオープンソースのコアを使う。** 有償の Polotno を
> 「Konva の無料モジュール」と偽って表現してはならない（v10 技術規格の明文規定）。

## 4. プレビュー

| 必須 | 内容 |
|---|---|
| 本物の DOM | **本物の HTML DOM / CSS のフォームとコントロール**を使う |
| 禁止 | Konva の shape で**ネイティブ入力のできるふり**をしない |
| IME | テキスト入力は**本物の `input` / `textarea`** を使う |

## 5. コンポーネント（17 種）と Action（16 種）

| コンポーネント | Action |
|---|---|
| Button / Input / Textarea / Select / Radio / Checkbox / Tabs / List / Table / Card / Dialog / Drawer / Toast / Navigation / Loading / Empty / Error | Navigate / OpenTab / SwitchTab / SetState / SetVariable / ShowHide / Validate / SubmitMock / OpenDialog / CloseDialog / Filter / Sort / Load / Fail / Retry / TriggerCase |

## 6. 状態モデルとデータ

| 項目 | 内容 |
|---|---|
| 版管理対象 | Page / Component / Action / Guard / State / Fixture / Route / Variant |
| 序列化 | **Prototype JSON** の規則。**`Konva Stage.toJSON()` だけでは不十分**（Action が落ちる） |
| データ | 宣言的 Action DSL と**決定的**な Mock / Fixture |
| 禁止 | 許可なく**目標の本番 API を呼び出さない** |
| 異常 | 正常 / エラー / タイムアウト / 回復を再現できる |

## 7. 5D 束縛（five_d_binding）

> 5D が計算したエラー / 待機 / 成功 / 補償の状態は、
> **プロトタイプ界面の本物の DOM 状態**に写像されなければならない。

| 状況 | 表示 |
|---|---|
| 束縛あり | 5D の計算結果を実際の DOM 状態へ反映 |
| 束縛なし | **Mock と明示**してよい |

**検証ポイント**：D5 の干渉が「画面の色が変わっただけ」で終わっていないこと。

## 8. 輸出（5 種）

`PrototypeJSON` / `ActionGraphJSON` / `StateTransitionTable` / `ScreenShotOptional` / `ImportAndReplay`

**再輸入の要件**：Action・Guard・Fixture・座標・ホットスポットが**復元**されること。

## 9. 拒否基準（v10 `rejection`）

| # | 拒否理由 |
|---|---|
| 1 | 静的なスクリーンショットのみ |
| 2 | 複数タブが無い |
| 3 | ドラッグ保存後に DOM が同期しない |
| 4 | フォームが入力できない |
| 5 | 輸入後に Action が消える |
| 6 | プロトタイプが 1D〜5D に連結できない |

## 10. 検収チェックリスト

- [ ] 6 サブタブが機能する（空メニューでないか）
- [ ] Konva 編集 → DOM プレビュー联动が成立するか
- [ ] フォームが**実際に入力**できるか
- [ ] Undo / Redo が**編集と DOM の両方**を戻すか
- [ ] 輸入 → 出力 → 再生で Action が残るか
- [ ] 5D の状態が DOM に写像されているか（束縛なしなら Mock 表示があるか）
- [ ] 有償 Polotno を混入していないか

## 11. 関連文書

- [G5D10-DIM-005 D5 因果ラボ](../04-dimensions/D5-Causal-Lab.md) — 5D 束縛
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md) — 出典不在時の 3 タブ規定
