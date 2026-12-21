# §03. 正規工学モデル (Canonical Engineering Model)

> 📄 **文档 ID**: `G5D10-MDL-001` ｜ **版本**: v10.1 ｜ **作成日**: 2026-10-22（v10.0）／ 最終改訂 2026-12-19 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [情報配置マトリクス](../02-ia/Information-Placement-Matrix.md) ｜ ➡️ [D1 Prompt](../04-dimensions/D1-Prompt.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。21 種のレコード、Node / Edge スキーマ、図クエリ、7 種の分離モデルを確定（`graph_requirements` 10 項目を含む） | Mavis |
| v10.1 | 2026-12-19 | 第 21 輪：§3.5 と §4 の「現状／対実装」記述に **HEAD 対照注記**を追記（`uai-mock-providers/src/graph.rs` に実在の `PetgraphGraphProvider` がある一方、`uai-core/src/**` は petgraph 0 命中；旧記述の `lib.rs:7` は現行第 11 行）。**旧記述は不溯及改写せず**、10 項目／11 関数の充足判定は**未判定**のまま（**B-38** の ① 案） | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | GemArc 5D v10.0 `canonical_engineering_model` | 上位依拠 |
| `models/architecture.json` ほか | 図集側の実装先 | 未生成 |

## 0.4 適用範囲と読者

すべての次元が**同じモデル**を共有する。ここが分裂すると 2D と 3D が別の世界になる。
読者：全員。

---

## 1. レコード種別（21 種）

| 系統 | レコード | 主な保持者 |
|---|---|---|
| 出典 | `SourceRevision` / `Evidence` | 共通 |
| 要件 | `Requirement` / `Prompt` | 1D |
| 構造 | `Decision` / `Node` / `Edge` / `Port` / `Container` / `Diagram` | 2D・3D |
| 画面 | `Screen` / `Component` | Prototype・2D |
| 実行 | `Workflow` / `StateMachine` / `EventRule` / `EventTrace` / `Case` | 4D |
| 実験 | `Intervention` / `ScenarioGraphDelta` / `CausalExplanation` | 5D |
| 検証 | `Test` | QA |

**ID 規則**：`Requirement` / `Prompt` / `Node` / `Edge` / `Port` / `Diagram` / `Screen` /
`Component` / `Action` / `Event` / `Rule` / `Case` / `Test` は**それぞれ安定した ID**を持ち、
**次元を跨いでも再採番しない**。

## 2. `Node` / `Edge` スキーマ

| `Node` フィールド | 必須 | 内容 |
|---|---|---|
| `id` | ✅ | 安定 ID |
| `kind` | ✅ | `module` / `service` / `data` / `requirement` / `screen` / `case` など |
| `name` | ✅ | 表示名 |
| `qualifiedName` | ⬜ | 言語付き完全名（Rust のパス等）。**実在する時のみ** |
| `role` | ⬜ | 宝石形状を決める機能役割（[D3 §4](../04-dimensions/D3-Spatial-Graph.md)） |
| `domainId` | ✅ | ビジネス領域（色分け）。**推測で割り当てない** |
| `parentId` | ⬜ | 親 Container |
| `portIds` | ⬜ | 接続ポート |
| `properties` | ✅ | 0D 判定、自由度、等各种メタデータ |
| `verification` | ✅ | `Implemented` / `Designed` / `Inferred` / `Absent` |
| `evidenceIds` | ✅ | 根拠 ID 配列 |

| `Edge` フィールド | 必須 | 内容 |
|---|---|---|
| `id` / `sourceId` / `targetId` | ✅ | 端点 |
| `sourcePortId` / `targetPortId` | ⬜ | 型付きポート接続 |
| `type` | ✅ | 工程関係（呼出・依存和数据流など） |
| `directed` | ✅ | 有向か無向か |
| `guardId` | ⬜ | 条件付き遷移の Guard |
| `properties` / `verification` / `evidenceIds` | ✅ | Node と同規則 |

## 3. `qualifiedName` の真実性規則

Rigin のような Rust 工程では `qualifiedName` に crate パスを入れるのが有用だが、
**存在しないパスを書けば設計の事実を捏造したことになる**。

| 規則 | 内容 |
|---|---|
| 記入の根拠 | `lib.rs` の `pub use`（`uai-core/src/lib.rs:46-48`）や実 `pub` 項目で確認できたもの**だけ** |
| 未確認時 | 欄を**空にする**（推測で `crate::module::Type` を書かない） |
| 例（実在） | `uai_core::Mesh`（`lib.rs:47` の再輸出）、`uai_core::UaiError`（`lib.rs:46`） |

> 📌 現状 `lib.rs:46-48` の再輸出は `error`・`mesh`・`pipeline` の 3 系統のみ。
> `providers` / `skeleton` / `topology` は**モジュール公開のみで型の再輸出がない**ため、
> `qualifiedName` を書ける型は限られる。

## 3.5 図の能力要件（`graph_requirements` 10 項目）

| 要件 | 内容 |
|---|---|
| `MultiEdge` | **多重辺**（同一端点間の平行辺）。誤って「多角形」としない |
| `SelfLoop` | 自己ループ |
| `Directed` / `Undirected` | 有向／無向 |
| `TypedPorts` | 型付きポート |
| `StableIDs` | 安定 ID（次元跨ぎで再採番しない） |
| `SubgraphProjection` | 部分グラフ投影 |
| `Cycles` | 閉路 |
| `DependencyPaths` | 依存経路 |
| `ImpactTraversal` | 影響の走査 |

**現状**：上記 10 項目を**満たす実装は存在しない**（[0D §3](../00-source/0D-Existence-Assessment.md)）。
`petgraph` は宣言のみで、`use` も型も無い。

> ⚠️ **HEAD 対照（2026-12-19 第 21 輪 追記／旧記述は不溯及改写）**
> 上記「現状」は **v10.0 時点（2026-10-22）の記述**であり、HEAD `29af3d1` では**一部が成立しない**：
>
> | 事実（HEAD 実測） | 根拠 |
> |---|---|
> | `uai-mock-providers/src/graph.rs` に**実在の petgraph 実装** `PetgraphGraphProvider` がある（`petgraph::graph::DiGraph` を保持し `impl GraphProvider`、第 58–143 行、付随テスト 2 条） | `git show HEAD:uai-mock-providers/src/graph.rs` |
> | `uai-mock-providers/src/lib.rs:33` が同型を `pub use` している | 同上 |
> | 一方 `uai-core/src/**` は petgraph **0 命中**（`Cargo.toml` の宣言のみ） | 全 28 ファイル走査 |
>
> したがって「`petgraph` は宣言のみで、`use` も型も無い」は**全倉規模では不成立**、`uai-core` に限れば成立。
> **ただし「上記 10 項目（`MultiEdge` / `SelfLoop` / `TypedPorts` / `SubgraphProjection` / `DependencyPaths` /
> `ImpactTraversal` 等）を満たす実装が存在するか」は本輪では未判定** —— `PetgraphGraphProvider` は
> mock crate の**参考実装**であり、10 項目の充足判定は口径判断（**B-38** の ① 案）。本注記は
> **事実のみ**を記し、判定語は与えない。

---

## 4. 図クエリ API（11 関数）

| 関数 | 用途 | 使用箇所 |
|---|---|---|
| `getNode` / `getEdge` | ID 単一取得 | 検査器 |
| `neighbors` / `inEdges` / `outEdges` | 隣接 | 3D の動的退避 |
| `ancestors` / `descendants` | 階層 | 3D のビルディング／フロア構成 |
| `subgraph` | 部分グラフ | 5D の影響範囲 |
| `findPath` | 経路 | 4D の伝播経路 |
| `findCycles` | 閉路 | 5D の終了性検証 |
| `findImpactSubgraph` | 影響分析 | 5D の因果説明 |

**対実装**：本リポジトリに**これらの実装は存在しない**。
`petgraph` は `uai-mock-providers/src/lib.rs:7` の文書コメントに記載があるのみで、`use` も実装もない
（[ゲート監査 §2](../00-source/Implementation-Gate-Audit.md)）。

> ⚠️ **HEAD 対照（2026-12-19 第 21 輪 追記／旧記述は不溯及改写）**
> 上記「対実装」は **v10.0 時点（2026-10-22）の記述**。HEAD `29af3d1` では次の 2 点で不成立：
>
> 1. **行番号がずれている**：`uai-mock-providers/src/lib.rs` の petgraph 言及は **第 7 行ではなく第 11 行**
>    （第 7 行は `graph::MockGraphStore` の説明）。旧記述の「`lib.rs:7`」は**旧版での行番号**。
> 2. **「文書コメントのみ／`use` も実装も無い」が不成立**：`graph.rs` に実在実装 `PetgraphGraphProvider`
>    （第 58–143 行、`petgraph::graph::DiGraph` ＋ `impl GraphProvider`、付随テスト 2 条）があり、
>    `lib.rs:33` が `pub use graph::{MockGraphStore, PetgraphGraphProvider};` で再輸出している。
>
> **ただし 図クエリ API 11 関数（`getNode` / `neighbors` / `findPath` / `findCycles` 等）そのものの実装は
> 本輪でも未確認** —— `PetgraphGraphProvider` は mock crate の参考実装であり、11 関数 API とは別物。
> 本注記は**事実のみ**を記し、判定語は与えない（**B-38**）。

## 5. 分離モデル（7 種）

v10 は「7 種のモデルを分けて版管理し、互いに勝手に変更しない」と定める。

| モデル | 責務 | 他への影響 |
|---|---|---|
| `FactGraph` | 事実グラフ（`Node` / `Edge`） | **不変**。5D の実験で変更しない |
| `DiagramModel` | 図の構造（UML / ER など） | 真源。描画は派生物 |
| `SpatialProjection` | 3D 空間への投影 | View に依存。事実を污さない |
| `RuntimeSnapshot` | 実行状態のスナップショット | 4D の時刻 t の状態 |
| `EventQueue` | 論理イベントキュー | 決定論的再生に使う |
| `ScenarioGraphDelta` | 実験による差分 | **FactGraph を直接変更しない** |
| `VisualState` | 描画状態（カメラ・強調等） | **モデルに影響させない** |

**最重要規則**：5D の実験で `FactGraph` を書き換えてはならない。
変更はすべて `ScenarioGraphDelta` に置き、採用は設計変更提案を通す。

## 6. セマンティクスの禁止事項

| 禁止 | 理由 |
|---|---|
| 実在/明示的な Designed DB Schema が無いのに**実装済み ER** を生成すること | v10 `semantics` の明文禁止 |
| 出典不足を `Unknown` 以外で埋めること | [ゲート §1](../00-source/Implementation-Gate-Audit.md) |

**Rigin への適用**：DB 関連は `UAI-DATA-001〜004`（設計書には存在）だが
**実装もスキーマファイルも無い**ため、図集では `Unknown` のまま表示し、
ER 図は**「設計文書由来・未実装」**と明記する。

## 7. 検収チェックリスト

- [ ] 全レコードに安定した ID があるか（次元跨ぎで再採番していないか）
- [ ] `verification` と `evidenceIds` が全 Node / Edge に付いているか
- [ ] `qualifiedName` を推測で埋めていないか
- [ ] 7 種の分離モデルが独立して版管理されているか
- [ ] `ScenarioGraphDelta` が `FactGraph` を直接変更していないか
- [ ] DB Schema を `Unknown` のまま表示しているか

## 8. 関連文書

- [G5D10-SRC-002 0D 存在性判定](../00-source/0D-Existence-Assessment.md) — `verification` の値
- [G5D10-DIM-002 D2 キャンバス](../04-dimensions/D2-Canvas-and-Diagrams.md)
- [G5D10-DIM-005 D5 因果ラボ](../04-dimensions/D5-Causal-Lab.md) — 分離モデルの使い所
