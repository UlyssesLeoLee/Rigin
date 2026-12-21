# §02. 情報配置マトリクス (Information Placement Matrix)

> 📄 **文档 ID**: `G5D10-IA-001` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [要件契約](../01-requirements/Requirement-Contract-and-Trace.md) ｜ ➡️ [正規工学モデル](../03-model/Canonical-Engineering-Model.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。v10 `placement` を正典マトリクスとして再構成 | Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | GemArc 5D v10.0 `placement` / `change_control` / `view_independence` | 上位依拠 |
| `models/information-placement.yaml` | 図集側の機械可読マトリクス | 本書の出力先（未生成） |

## 0.4 適用範囲と読者

本書は**情報の置き場所の唯一の正典**である。矛盾はここへ戻す。
読者：全員。レイアウトを決める者。

---

## 1. 配置マトリクス

| 領域 ID | 配置する情報 | ナビゲーション | 本輪の状態 |
|---|---|---|---|
| `0D` | 存在性ゲート（`Present` / `Absent` / `Unknown`） | **ページを作らない** | 判定済み（[0D 文書](../00-source/0D-Existence-Assessment.md)） |
| `1D` | Prompt の生成・編集・検証・複製・エクスポート・版差分 | 独立ワークスペース | 仕様のみ（NOT_BUILT） |
| `2D_canvas` | 要件・画面・モジュール・サービス・データ・辺・イベント・Case・証拠・タスク | 無限キャンバス | 仕様のみ |
| `2D_diagrams` | UML 8 種 + ER / DFD / BPMN / Security / Network / DataFlow | 独立・可動・浮窓 | 仕様のみ |
| `prototype` | 多タブのプロトタイプ | **独立ワークスペース（第六次元ではない）** | 仕様のみ |
| `3D_scene` | 意味的ビルディング・フロア・ルーム・Node・Edge | Three.js シーン | 仕様のみ |
| `3D_inspector` | 選択連動の ER / UML / Sequence / API / BD / DD / 証拠 / Case | 右検査器 | 仕様のみ |
| `4D_scene` | 同一 3D 上の論理時間・イベント・状態・Case アニメーション | 同一シーン | 仕様のみ |
| `4D_timeline` | 再現制御・論理イベント番号・スナップショット・Trace | 下部タイムライン | 仕様のみ |
| `5D_lab` | モジュール無効化・規則変更・注入・A/B と因果説明 | 同一 3D + 分岐 | 仕様のみ |

## 2. View の独立性

v10 は View を表現次元と**直交**させる。下列 View は 1D〜5D のいずれとも衝突しない。

| View | 対象 | 誤用作の禁止 |
|---|---|---|
| `Logical` | 責務による論理構成 | — |
| `Development` | 開発リポジトリ構成 | 物理配置として表示しない |
| `Process` | 実行プロセス | データ配置として表示しない |
| `Deployment` | 実行環境配置 | 論理構成と同一視しない |
| `Data` | データの流れ | エンティティ所有と同一視しない |
| `Security` | 信頼境界 | 権限の有無と同一視しない |
| `Operations` | 運用手順 | 監視項目と同一視しない |
| `Dependency` | 依存関係 | — |

**規則**：1 つの Node は複数の View に**同時に属してよい**。ただし View ごとに
**別々の意味を持たせない**（同一 Node が View によって別の役割にならない）。

## 3. 変更制御（change_control）

v10 は「変更はマトリクス・ナビテスト・設計決定を同時に更新し、臨時の多輪衝突追記を禁じる」と定める。

| 手順 | 内容 |
|---|---|
| 1 | 配置変更を本書 §1 の表に反映する |
| 2 | ナビテスト（J01〜J12）の該当ケースを更新する |
| 3 | 設計決定として記録する（[BACKLOG](../BACKLOG.md) 参照） |
| 4 | **本書の表だけを直して他を放置しない** |

> 📌 v9 世代で起きた「同一 Produkt に 2 系統の 5D 定義が併存する」状態を**繰り返さない**ため、
> v9 の定義は SUPERSEDED 表示でのみ保持する（[README §1](../README.md)）。

## 4. `models/information-placement.yaml` の形

図集側は YAML を正典とする。本書の表と 1 対 1 で対応する。

```yaml
version: "10.0"
placement:
  0D:        { page: false, gate: existence_check }
  1D:        { page: true,  area: prompt_workbench,     depends_on: [0D] }
  2D_canvas: { page: true,  area: infinite_canvas,      depends_on: [1D] }
  2D_diagrams:
    page: true
    depends_on: [2D_canvas]
    detachable: true
    types: [UML_Class, UML_Component, UML_Package, UML_Sequence, UML_State,
            UML_Activity, UML_Deployment, UML_UseCase, ER, DFD, BPMN,
            Security, Network, DataFlow]
  2D_flow_animation:
    page: true
    area: process_animation
    depends_on: [2D_canvas, 1D]
    spec_status: extension          # v10 原文に無い要求。拡張として明示
    contract: 04-dimensions/D2-Process-Animation.md
  prototype: { page: true,  area: prototype_workbench, is_dimension: false }
  3D_scene:  { page: true,  area: spatial_scene,       depends_on: [2D_canvas] }
  3D_inspector: { page: true, side: right,             depends_on: [3D_scene] }
  4D_scene:  { page: true,  shares_scene_with: 3D_scene, depends_on: [3D_scene] }
  4D_timeline:{ page: true, side: bottom,             depends_on: [4D_scene] }
  5D_lab:    { page: true,  shares_scene_with: 3D_scene, depends_on: [4D_scene, 3D_scene] }
views: [Logical, Development, Process, Deployment, Data, Security, Operations, Dependency]

# 依存契約の正本（本文書の depends_on と必ず一致させる）
dependency_contract: 04-dimensions/Dimension-Dependency-Contract.md
chain: [0D, 1D, 2D, 3D, 4D, 5D]
degradation: { BLOCKED: 上流未成立時は画面を開かない, DEGRADED: 閲覧可・機能制限 }
```

**状態**：上記 YAML は**未生成**（`NOT_BUILT`）。本図は仕様であり、実物ではない。

## 5. 検収チェックリスト

- [ ] 0D にページを作っていないか
- [ ] prototype を第六次元として記載していないか
- [ ] View と表現次元の区別が保たれているか
- [ ] 3D / 4D / 5D が**同一シーンを共有**する旨が明記されているか
- [ ] 配置変更時にナビテストと設計決定が同時更新されているか
- [ ] 本書が仕様であることを明記したか（実物と誤認させない）

## 6. 関連文書

- [G5D10-DIM-003 D3 空間グラフ](../04-dimensions/D3-Spatial-Graph.md) — シーン共有の具体
- [G5D10-PRT-001 プロトタイプワークスペース](../05-prototype/Prototype-Workbench.md)
- [G5D10-REQ-001 要件契約](../01-requirements/Requirement-Contract-and-Trace.md)
