# §04-5. D5 — 因果実験ラボ (Causal Lab)

> 📄 **文档 ID**: `G5D10-DIM-005` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [D4 動的 Case](D4-Dynamic-Cases.md) ｜ ➡️ [プロトタイプ](../05-prototype/Prototype-Workbench.md)

**本輪の実装状態：`NOT_BUILT`** — 本書は仕様であり、動いている製品ではない。

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。干預操作・分岐実行・因果解释の仕様 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 適用範囲と読者

5D は「**干渉した結果 causally に何が変わったか**」を示す。読者：検証者、設計者、5D 実装者。

---

## 0.5 上流依存（依存契約）

| 項目 | 内容 |
|---|---|
| **上流** | **4D（動的 Case）＋ 3D（同一シーン）**。両者を**再利用**する |
| 実行時依存 | 4D の離散事件エンジンと 3D の同一シーン |
| 隔離 | 干渉は `ScenarioGraphDelta` に属す。**`FactGraph` を変更しない** |
| 上流未成立時 | 4D が `BLOCKED` の場合 **5D に入れない**。4D を再実装した別系統を作らない（`hard_fail`） |
| 契約 | [次元依存契約](Dimension-Dependency-Contract.md) §3 |

---

## 1. 定義

| 項目 | 内容 |
|---|---|
| 定義 | 干渉可能で**新しい相互作用要素を追加できる**因果 4D |
| 必須 | **4D エンジンと 3D シーンを再利用する**（別系統を作らない） |
| 位置づけ | 装飾ではなく、**再計算に基づく差分の提示** |

## 2. 干預操作（10 種）

| 操作 | 内容 |
|---|---|
| `DisableNode` / `DisableEdge` | 対象を無効化 |
| `BypassNode` | 迂回経路へ変更 |
| `ChangeGuard` / `ChangeTimeout` / `ChangeRetry` | 規則・期限・再試行を変更 |
| `DelayMessage` | メッセージ遅延 |
| `InjectFault` | 故障注入 |
| `AddInteractiveElement` | 新規要素の追加（§4） |
| `RewireGraph` | 経路の再結線 |

## 3. 分岐実行（8 手順）

```
1. 共同初態と入力 / 乱数種子を揃える
2. t* 時刻の状態とキューを複製する
3. B 世界に干渉を適用する
4. A / B をそれぞれ独立実行する
5. 最初の事件・状態差異を定位する
6. 影響を受ける子グラフを計算する
7. 遮断・フィードバック・補償・収束を分析する
8. 最終結果と比較し、規則と証拠で説明する
```

**必经語**：`SharedPath` / `FirstDivergence` / `BranchA` / `BranchB` / `Propagation` /
`Blocking` / `Feedback` / `Retry` / `Recovery` / `Compensation` / `Convergence` /
`OutcomeDiff` / `NoDifference`

## 4. カスタム要素

| テンプレート | 用途 |
|---|---|
| `Cache` / `Validator` / `Proxy` / `MessageQueue` / `CircuitBreaker` | 構成要素 |
| `FaultSource` / `RetryHandler` / `RecoveryHandler` | 故障系 |
| `ExternalStub` | 外部-stub |

| 契約フィールド | 内容 |
|---|---|
| `elementId` / `kind` | 識別 |
| `typedInputPorts` / `typedOutputPorts` | 型付きポート |
| `stateMachine` / `guardAst` | 状態と条件 |
| `eventHandlers` / `errorRules` | 処理と失敗規則 |
| `resourceLimits` / `terminationCondition` | 資源上限と終了条件 |

### 4.1 挿入の真の意味

| 必須 | 内容 |
|---|---|
| 本物の経路変更 | `A→B` を**本当に** `A→X→B` へ書き換える |
| 旧辺の処遇 | 旧 `Edge` の**存続か削除かを明示**する |
| 禁止 | 三維に物体を並べるだけの「挿入」 |

**検証**：ポート型・方向・スキーマ・Guard・事件到達性・**閉路終端性**・権限境界。

## 5. 隔離（isolation）

| 規則 | 内容 |
|---|---|
| 差分の帰属 | すべての追加 / 遮蔽 / 変更は **`ScenarioGraphDelta`** に属す |
| 禁止 | **正式な事実グラフを変更しない** |
| 採用手順 | 実験を本採用するには**設計変更提案**を通す |

## 6. 同値と知識

| 状況 | 表示 |
|---|---|
| 効果が無い | `NO_DIFFERENCE` |
| 実行規則が無い | `UNKNOWN` |
| 因果 | **モデル内の因果**であり、経験検証済みの因果ではない |

> 📌 v10 `equality_and_knowledge` の要求。**「検証済み因果」を語らない。**

## 6.1 観察項目（`inspect` 12 項目）

干預の結果を**必ず**下列の形で提示する。欠けた項目を省略しない。

| # | 項目 | 内容 |
|---|---|---|
| 1 | `BaselineConditions` | 介入前の条件 |
| 2 | `Intervention` | 何を介入したか |
| 3 | `RuleIds` | 適用された規則 |
| 4 | `FirstDivergence` | **最初の差異** |
| 5 | `AffectedNodes` | 影響を受けた Node |
| 6 | `AffectedEdges` | 影響を受けた Edge |
| 7 | `PropagationPath` | 伝播経路 |
| 8 | `Recovery` | 回復 |
| 9 | `Compensation` | 補償 |
| 10 | `TerminalDiff` | 最終差分 |
| 11 | `Assumptions` | **前提・仮定** |
| 12 | `Evidence` | 根拠 |

## 6.2 表示モード（`modes` 3 種）

| # | モード | 内容 |
|---|---|---|
| 1 | `Overlay` | 同一シーンに重ねて表示 |
| 2 | `SynchronizedSplit3D` | 同期スプリット 3D |
| 3 | `BranchTimeline` | 分岐タイムライン |

## 6.3 禁止事項（`prohibited` 4 項）

| # | 禁止 | 偽成功の形 |
|---|---|---|
| 1 | **预制光轨冒充因果** | 光の軌跡だけで因果を示してはならない |
| 2 | **只改变颜色不重算** | 色だけ変えて再計算していない |
| 3 | **新增装饰 Node 就声称干预成功** | 節点を追加しただけで介入成功と言わない |
| 4 | **実験修改正式事实图** | 実験で正式事実グラフを変更しない（[§5 隔離](#5-隔離isolation)） |

## 7. 安全上限

`maxEvents` / `maxSteps` / `maxBranches` / `maxIterations` / `maxMillis` / `maxMemoryMb`

上限超過時は**中断して** `BLOCKED` を表示する。黙って打ち切らない。

## 8. 検収チェックリスト

- [ ] 干渉が**再計算**伴っているか（色だけ変えていないか）
- [ ] 関係のないモジュールに偽の分岐が出ていないか
- [ ] 挿入が `A→X→B` に**経路を書き換えて**いるか。旧辺の処遇が明示か
- [ ] `FactGraph` が変更されていないか
- [ ] `NO_DIFFERENCE` を**捏造していない**か
- [ ] 証拠のない因果説明を表示していないか
- [ ] 安全上限で停止した結果を説明しているか

## 9. 関連文書

- [G5D10-DIM-004 D4 動的 Case](D4-Dynamic-Cases.md) — エンジン共有
- [G5D10-MDL-001 正規工学モデル](../03-model/Canonical-Engineering-Model.md) — `ScenarioGraphDelta` の隔離
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)