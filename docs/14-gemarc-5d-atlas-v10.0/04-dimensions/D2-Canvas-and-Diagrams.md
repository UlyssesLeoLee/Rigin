# §04-2. D2 — 全要素キャンバス＋独立工程図 (Infinite Canvas and Diagram Review)

> 📄 **文档 ID**: `G5D10-DIM-002` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [D1 Prompt](D1-Prompt.md) ｜ ➡️ [D3 空間グラフ](D3-Spatial-Graph.md)

**本輪の実装状態：`NOT_BUILT`** — 本書は仕様であり、動いている製品ではない。

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。キャンバス操作と 14 種の独立図窓の意味論規格 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

2D は「全部を 1 枚の図に載せられる」ことが目的ではない。**全部を自由に扱える**ことが目的である。
読者：設計者、レビュー者。

---

## 0.5 上流依存（依存契約）

| 項目 | 内容 |
|---|---|
| **上流** | **1D（Prompt）**。`Requirement` と `Prompt` の ID を構成要素として受け取る |
| 構築時依存 | 1D の `requirementIds` / `nodeEdgeIds` が実在すること |
| 上流未成立時 | 1D が `BLOCKED`、または参照先が 0 件なら **`DEGRADED`**：キャンバスは開くが**初期配置は空** |
| 禁止 | 空キャンバスに**ダミー Node を並べる**こと |
| 追加機能 | [D2 プロセスアニメーション](D2-Process-Animation.md)（**規格拡張**。認知負荷低減のための引导的デモ） |
| 契約 | [次元依存契約](Dimension-Dependency-Contract.md) §3 |

---

## 1. 定義

| 項目 | 内容 |
|---|---|
| 定義 | 全設計要素の無限キャンバス **＋** 独立の専門工程図の審査ユニット |
| 配置 | `2D_canvas` と `2D_diagrams`（[情報配置 §1](../02-ia/Information-Placement-Matrix.md)） |
| 二つの役割 | キャンバス＝配置と追跡 / 独立図＝**図種別を正しく解釈して審査する** |

## 2. キャンバス操作（**12 語彙** / 表は 10 行）

| 操作 | 要件 |
|---|---|
| Pan / Zoom | マウス・ホイール・キーボードの 3 経路。**拡大 10 回の反復で加速が蓄積しない** |
| Minimap | 全体位置と現在ビューの表示 |
| Search | ID・名称・自由文字列 |
| Layer / Filter | 表示条件の切替。**非表示の Node/Edge をクリック不能にするな** |
| Focus | 選択へジャンプ。**文脈（選択位置・履歴）を保持** |
| Group / Collapse | 集約と展開。**ID は不変** |
| MultiSelect | 複数選択と一括操作 |
| Undo / Redo | 履歴。**[!] 监听器が再登録され続ける実装は不可** |
| Node / Edge / Port 独立選択 | 端点・辺・ポートを**別々に**掴む |
| 関係と需求追跡 | [要件契約 §3](../01-requirements/Requirement-Contract-and-Trace.md) の鎖を辿る |

> 📌 v10 `quality_assurance.regression` は上記 2 点を**回帰テスト対象**として明示している。
> 実装時は必ずテスト項目を用意する。

## 3. 図種（14 種）と意味論

| 図種 | 意味論上の必須要素 |
|---|---|
| `UML_Class` | 可視性・抽象/具体・関連端多重度 |
| `UML_Component` | ポート・提供/要求インターフェース |
| `UML_Package` | 包含関係 |
| `UML_Sequence` | **生命線**、`alt/opt/loop/par` フラグメント |
| `UML_State` | 遷移 Guard と発火条件 |
| `UML_Activity` | 制御ノードと分岐条件 |
| `UML_Deployment` | 実行ノードと実行環境 |
| `UML_UseCase` | アクターとInclude/Extend |
| `ER` | **PK/FK**、基数の両端 |
| `DFD` | プロセス・ストア・外部実体・データ流 |
| `BPMN` | -pool/lane、メッセージイベント、ゲートウェイ |
| `Security` | 信頼境界・認証点・認可点 |
| `Network` | ノード種別・接続媒体 |
| `DataFlow` | 変換点とデータ単位 |

### 3.1 意味論の禁止事項

| 禁止 | 理由 |
|---|---|
| 宝飾（宝石）で記号を代用すること | v10 `diagram_semantics` が明文禁止 |
| 指示的な矢印で UML/ER を描くこと | 同上 |
| **すべての図を Sequence として描画すること** | v10 `detachable_review` が明記。図種別ごとに正しいレンダラを選ぶ |
| 図種別ごとのレンダラーが例外を投げる | v10 `regression` 項目 |

## 4. 独立審査（detachable review）

| 要件 | 内容 |
|---|---|
| 展開・浮窓 | 図を単独で開き、他と並べて比較できる |
| 移動・拡縮 | 図窓を自由に動かし、拡縮する |
| 真源 | **構造の真源は `DiagramModel`**。描画結果ではない |
| 相互運用 | 版付き Graph / Workflow JSON Schema。React Flow / tldraw / BPMN 連携は**宣言のみ＋意味損失報告** |
| 編集 | AI は**制御された Patch** でしか編集しない（全置換で書き換えない） |

## 5. 検収チェックリスト

- [ ] 図種別ごとに正しいレンダラーが選択されているか
- [ ] ER に PK/FK と基数があるか（宝石矢印で代用していないか）
- [ ] Sequence に生命線とフラグメントがあるか
- [ ] 図窓が単独で開閉・移動・拡縮できるか
- [ ] Zoom を 10 回反復しても加速が蓄積しないか（回帰）
- [ ] Edge スタイル関数が図庫 API と**同じ形のオブジェクト / ID** を受け取っているか（回帰）
- [ ] 暗化クラスが `toggle(undefined)` ではなく明示 boolean を使っているか（回帰）

## 6. 関連文書

- [G5D10-MDL-001 正規工学モデル](../03-model/Canonical-Engineering-Model.md)
- [G5D10-DIM-003 D3 空間グラフ](D3-Spatial-Graph.md) — 同一 `Node` / `Edge` を共有
- [G5D10-DEL-001 産物契約](../07-delivery/Artifact-Contract-and-Build-Phases.md)
