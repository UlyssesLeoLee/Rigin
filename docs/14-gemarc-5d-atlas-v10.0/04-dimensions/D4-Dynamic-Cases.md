# §04-4. D4 — 動的 Case (Dynamic Cases)

> 📄 **文档 ID**: `G5D10-DIM-004` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [D3 空間グラフ](D3-Spatial-Graph.md) ｜ ➡️ [D5 因果ラボ](D5-Causal-Lab.md)

**本輪の実装状態：`NOT_BUILT`** — 本書は仕様であり、動いている製品ではない。

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。離散事件エンジンと Case 分類の仕様（`cases` 9 種／`scenarios` 14 種の**別リスト**として規定） | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

4D は「時間に沿った振舞い」を扱う。読者：検証者、設計者、4D 実装者。

---

## 0.5 上流依存（依存契約）

| 項目 | 内容 |
|---|---|
| **上流** | **3D（空間グラフ）**。`SpatialProjection` と同一 `FactGraph` を前提とする |
| 実行時依存 | **3D と同一シーン**で駆動する。別シーンを作らない |
| 引擎の独立性 | 離散事件エンジンは **Three.js から独立**。描画層は `EventTrace` の表示にすぎない |
| 上流未成立時 | 3D が `BLOCKED` の場合 **4D に入れない**（`BLOCKED`）。3D と切り離された 4D は `hard_fail` |
| 契約 | [次元依存契約](Dimension-Dependency-Contract.md) §3 |

---

## 1. 定義

| 項目 | 内容 |
|---|---|
| 定義 | **同一の 3D Graph / Scene** の上を論理時間で駆動し、Case を再生する |
| 共有 | 3D と**同一シーン**。別シーンの作図は禁止 |
| 本質 | アニメーションは **`EventTrace` の表示**にすぎない |

## 2. 制御（10 種）

`Play` / `Pause` / `StepForward` / `StepBack` / `Seek` / `Speed` / `Reset` / `Snapshot` / `Replay` / `CaseSwitch`

**再現定性**（v10 の明示要求）：

| # | 要求 |
|---|---|
| 1 | **事件順序は論理時間 + 序番号**で決まる |
| 2 | **FPS や `requestAnimationFrame` で業務結果は変わらない** |
| 3 | 種子・モデル版・スナップショット・事件キューを記録する |
| 4 | **同じ入力なら同じ正準軌跡**になる |
| 5 | 離散事件エンジンと状態機械は **Three.js から独立**している |

> 📌 要件 2 を守らないと「見た目の都合で結果が変わる」バグになる。
> エンジンはフレームとは無関係の純関数でなければならない。

## 3. Case 分類（`cases` 9 種 と `scenarios` 14 種）

> 📌 規格は**2 つの別リスト**を持つ。混同せず、合算もしない。

| 系統 | `cases`（**4D の表示単位**。`CaseSwitch` の対象） |
|---|---|
| 基本 | `Normal` / `Abnormal` / `Boundary` / `Concurrent` / `Timeout` / `Retry` / `Recovery` / `Compensation` / `Combined` |

| 系統 | `scenarios`（**シミュレーション対象**。5D の介入対象） |
|---|---|
| 基本 | `Normal` / `Abnormal` / `Boundary` |
| 並行・順序 | `Concurrent` / `Delay` / `DuplicateDelivery` / `OutOfOrder` |
| 故障・伝播 | `FailurePropagation` / `Timeout` |
| 回復 | `Retry` / `Recovery` / `Compensation` |
| 資源 | `ResourceContention` |
| 複合 | `Combined` |

**各 Case に `scenario_origin` を持つ**：`ObservedReplay` / `DesignedSimulation` / `HypotheticalExperiment`。

**Rigin への適用**：観測可能な実行記録は**存在しない**
（`cargo` 未導入で `RuntimeLog` も取得不能 → [出典台帳 §2](../00-source/Source-and-Revision-Ledger.md)）。
したがって **全 Case が `DesignedSimulation` または `HypotheticalExperiment`** である。
`ObservedReplay` を 1 件も作ってはならない。

## 4. `Event` スキーマ

| 字段 | 内容 |
|---|---|
| `eventId` / `caseId` | 識別 |
| `logicalTime` / `sequence` | **順序の決定**（描画時間ではない） |
| `sourceNodeId` / `targetNodeId` / `edgeId` | 位置 |
| `previousState` / `nextState` | 状態遷移。**リング表示と一致**すること |
| `ruleId` | 適用された規則 |
| `evidenceIds` | 根拠。**規則根拠が無い規則は作らない** |

## 5. モーションの文法

| 状態 | 表示規則 |
|---|---|
| `idle` | 静的・低輝度。**装飾アニメなし** |
| `running` | 実 `Event ID` に対応する辺の脈動と外周リング |
| `waiting` | 安定した待機標識。キューと論理時間を問える |
| `timeout` | 規則の期限と**一致する**失効標識と伝播停止 |
| `retry` | 計数可能の有限ループ、退避と終了条件付き |
| `failure` | 断裂リング + 標識 + 文字。**赤だけに頼らない** |
| `blocking` | 経路が合法 Guard か故障境界で停止 |
| `compensation` | **実補償辺**を使う。元アニメの逆再生にしない |
| `branching` | **最初の実差**で双世界軌跡を生成 |
| `convergence` | 等価表明成で合流表示。**差分履歴は消さない** |
| `no_difference` | 差分が無ければ**分岐を作らない** |

## 6. 検収チェックリスト

- [ ] エンジンが Three.js と独立しているか
- [ ] 同一入力 3 回の再生で結果が一致するか（v10 回帰項目）
- [ ] イベント順序が論理時間 + 序番号で決まるか
- [ ] リング表示が `previousState` / `nextState` と一致するか
- [ ] `ObservedReplay` を根拠なく付けていないか
- [ ] 失敗表示が色のみでないか
- [ ] Reduced Motion でもテキストと記号で説明があるか

## 7. 関連文書

- [G5D10-DIM-003 D3 空間グラフ](D3-Spatial-Graph.md)
- [G5D10-DIM-005 D5 因果ラボ](D5-Causal-Lab.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md) — `scenario_origin` の扱い
