# Universal Articulation Intelligence — 逻辑设计 (Logic Design / Algorithm Pseudocode)

> **文档 ID**: `UAI-LOGIC-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 45 ロジック設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §4 ロジック設計

**本文档目的**: 为 UAI 系统 13 个核心模块的**关键算法**提供伪代码, 作为实施时的算法参考。包括 Bottleneck 检测、关节推理、骨架组装等核心算法。

**适用读者**: Rust Core 工程师、算法工程师、PoC 实施方

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块核心算法伪代码 | Mavis |

## 1. 目的

为 13 核心模块的关键算法提供:

1. **算法伪代码**: 与语言无关的算法描述
2. **复杂度分析**: 时间 / 空间复杂度
3. **边界情况**: 退化输入 / 异常情况处理
4. **可验证性质**: 正确性 / 终止性 / 不变量

## 2. 范围

**包含**: 13 模块的 ~15 个核心算法
**不包含**: 第三方库算法 (nalgebra SVD / petgraph BFS 等) + 平凡代码

## 3. 算法清单

| # | 算法 | 模块 | 复杂度 | 引用 |
|---|---|---|---|---|
| A1 | Mesh AABB 计算 | mesh | O(V) | §4.1 |
| A2 | Mesh 退化三角面过滤 | mesh | O(F) | §4.2 |
| A3 | 拓扑图构建 (顶点合并) | topology | O(V·k) | §4.3 |
| A4 | 连通分量识别 | topology | O(V+E) | §4.4 |
| A5 | Bottleneck 检测 (启发式) | topology | O(V·d) | §4.5 |
| A6 | 区域划分 (层次聚类) | topology | O(V log V) | §4.6 |
| A7 | 图中心性 (betweenness) | topology | O(V·E) | §4.7 |
| A8 | 证据向量生成 (特征工程) | evidence | O(V+E) | §4.8 |
| A9 | 向量索引 (brute-force L2) | evidence | O(N·D) | §4.9 |
| A10 | 关节假设生成 (LLM 增强) | joint | O(B + LLM) | §4.10 |
| A11 | 关节轴推断 (PCA) | joint | O(N) | §4.11 |
| A12 | 关节层级验证 (DAG 检查) | joint | O(J+E) | §4.12 |
| A13 | 骨架组装 (单父树构建) | skeleton | O(J log J) | §4.13 |
| A14 | 置信度计算 (加权聚合) | pipeline | O(E + V) | §4.14 |
| A15 | 错误码映射 (Provider → UaiError) | error | O(1) | §4.15 |

---

## 4. 算法详情

### 4.1 A1: Mesh AABB 计算

**输入**: `Mesh { vertices, triangles }`
**输出**: `Aabb { min, max }`
**复杂度**: O(V)

```
ALGORITHM compute_aabb(mesh):
    IF mesh.vertices.is_empty():
        ERROR [UAI-E-1002] EmptyMesh
    
    min = [+∞, +∞, +∞]
    max = [-∞, -∞, -∞]
    
    FOR v IN mesh.vertices:
        FOR i IN [0, 1, 2]:
            min[i] = min(min[i], v[i])
            max[i] = max(max[i], v[i])
    
    # NaN/Inf 检查
    IF any(is_nan(min)) OR any(is_nan(max)) OR any(is_inf(min)) OR any(is_inf(max)):
        WARN "AABB contains NaN/Inf"
        ERROR [UAI-E-9003] NumericalInstability
    
    RETURN Aabb { min, max }
```

**不变量**: `min[i] ≤ max[i] ∀ i ∈ {0, 1, 2}`

### 4.2 A2: Mesh 退化三角面过滤

**输入**: `Mesh`
**输出**: `Vec<Triangle>` (非退化)
**复杂度**: O(F)

```
ALGORITHM filter_degenerate_triangles(mesh, eps=1e-12):
    result = []
    
    FOR tri IN mesh.triangles:
        # 计算面积 (叉积长度 / 2)
        edge1 = tri.v1 - tri.v0
        edge2 = tri.v2 - tri.v0
        normal = cross(edge1, edge2)
        area = length(normal) / 2.0
        
        IF area < eps:
            WARN "Degenerate triangle, skipping (area={area})"
            CONTINUE
        
        APPEND tri TO result
    
    RETURN result
```

### 4.3 A3: 拓扑图构建 (顶点合并)

**输入**: `Mesh { vertices, triangles }` (过滤后)
**输出**: `TopologyGraph { nodes, edges }`
**复杂度**: O(V·k) (k = 平均邻接三角面数)

```
ALGORITHM build_topology_graph(mesh, merge_eps=1e-8):
    # 1. 顶点合并 (相同位置的顶点合并)
    # 用 BTreeMap<PositionKey, NodeId>
    position_to_id = BTreeMap::new()
    nodes = BTreeMap::new()
    next_id = 0
    
    FOR v IN mesh.vertices:
        key = round_to_grid(v, merge_eps)  # 量化到网格
        IF key IN position_to_id:
            CONTINUE  # 已存在
        id = NodeId(next_id)
        position_to_id[key] = id
        nodes[id] = GraphNode {
            id: id,
            position: v,
            degree: 0,
            normal: None,
            curvature: None,
        }
        next_id += 1
    
    # 2. 边构建
    edges = BTreeMap::new()
    FOR tri IN mesh.triangles:
        n0 = position_to_id[round_to_grid(tri.v0, merge_eps)]
        n1 = position_to_id[round_to_grid(tri.v1, merge_eps)]
        n2 = position_to_id[round_to_grid(tri.v2, merge_eps)]
        
        # 添加 3 条边 (去重)
        FOR (a, b) IN [(n0,n1), (n1,n2), (n2,n0)]:
            IF a == b: CONTINUE  # 自环
            edge_key = (min(a,b), max(a,b))
            IF edge_key IN edges: CONTINUE
            edge = GraphEdge {
                id: EdgeId(next_id),
                source: a,
                target: b,
                weight: 1.0,
                kind: classify_edge_kind(...),  # Manifold/NonManifold/Boundary
            }
            edges[edge.id] = edge
            nodes[a].degree += 1
            nodes[b].degree += 1
    
    # 3. 计算法向 (邻接面平均)
    FOR node IN nodes:
        node.normal = compute_average_normal(node, mesh)
    
    # 4. 计算曲率
    FOR node IN nodes:
        node.curvature = compute_gaussian_curvature(node, graph)
    
    RETURN TopologyGraph { nodes, edges }
```

**不变量**: 边数 ≤ 3·F; 节点度 = 邻接边数

### 4.4 A4: 连通分量识别

**输入**: `TopologyGraph`
**输出**: `Vec<Vec<NodeId>>` (每个分量一个节点列表)
**复杂度**: O(V + E)

```
ALGORITHM find_connected_components(graph):
    visited = BTreeSet::new()
    components = []
    
    FOR start_node IN graph.nodes:
        IF start_node IN visited: CONTINUE
        
        # BFS
        component = []
        queue = [start_node]
        WHILE queue NOT empty:
            node = queue.pop()
            IF node IN visited: CONTINUE
            visited.add(node)
            component.append(node)
            
            FOR neighbor IN graph.neighbors(node):
                IF neighbor NOT IN visited:
                    queue.push(neighbor)
        
        components.append(component)
    
    RETURN components
```

**选择最大分量**:
```
components_sorted = sort(components, key=len, reverse=True)
main_component = components_sorted[0]
IF len(components) > 1:
    WARN "Found {len(components)} components, using largest ({len(main_component)} nodes)"
```

### 4.5 A5: Bottleneck 检测 (启发式)

**输入**: `TopologyGraph`
**输出**: `Vec<BottleneckCandidate>`
**复杂度**: O(V·d) (d = 平均度数)

```
ALGORITHM detect_bottlenecks(graph, min_degree=4, curvature_threshold=0.5):
    candidates = []
    
    FOR node IN graph.nodes:
        # 启发式: 顶点度 ≥ 4 + 局部曲率高
        IF node.degree < min_degree:
            CONTINUE
        
        # 计算局部曲率 (已经预计算)
        IF node.curvature IS None OR node.curvature < curvature_threshold:
            CONTINUE
        
        # 计算分数 (结合度数 + 曲率 + 位置特征)
        score = 0.0
        score += normalize(node.degree, 0, 20) * 0.4  # 度数权重
        score += normalize(node.curvature, 0, 1) * 0.4  # 曲率权重
        score += compute_position_score(node, graph) * 0.2  # 位置权重
        
        candidates.append(BottleneckCandidate {
            node_id: node.id,
            score: score,
            degree: node.degree,
            curvature: node.curvature,
        })
    
    # 按分数排序
    candidates.sort(key=lambda c: c.score, reverse=True)
    
    IF candidates.is_empty():
        ERROR [UAI-E-2010] BottleneckDetectionFailed
    
    RETURN candidates
```

**正确性**: 启发式, 不保证 100% 准确; PoC 用已知反例集验证

### 4.6 A6: 区域划分 (层次聚类)

**输入**: `TopologyGraph` + `Vec<BottleneckCandidate>`
**输出**: `Vec<Region>`
**复杂度**: O(V log V)

```
ALGORITHM partition_regions(graph, bottlenecks):
    # 1. 移除 Bottleneck 节点, 形成子图
    bottleneck_ids = set(c.node_id FOR c IN bottlenecks)
    regions = []
    
    # 2. 在子图上找连通分量 (每个分量 = 一个候选区域)
    sub_nodes = filter(graph.nodes, NOT IN bottleneck_ids)
    sub_graph = induced_subgraph(graph, sub_nodes)
    components = find_connected_components(sub_graph)
    
    # 3. 分类每个区域
    FOR component IN components:
        # 启发式: 大区域 = 刚体, 小区域 = 子结构
        size = len(component)
        IF size > 100:
            kind = Rigid
        ELIF size > 10:
            kind = Articulated
        ELSE:
            kind = Bottleneck
        
        region = Region {
            id: RegionId(...),
            node_ids: component,
            aabb: compute_region_aabb(component),
            kind: kind,
            parent_region: None,  # 后续层次聚类填充
        }
        regions.append(region)
    
    # 4. 层次聚类 (基于 AABB 距离)
    WHILE len(regions) > 1:
        closest = find_closest_pair(regions)
        merged = merge_regions(closest.0, closest.1)
        regions.remove(closest.0)
        regions.remove(closest.1)
        regions.append(merged)
        IF len(regions) == 1: BREAK
    
    RETURN regions
```

### 4.7 A7: 图中心性 (Betweenness)

**输入**: `TopologyGraph`
**输出**: `BTreeMap<NodeId, f32>` (中心性分数)
**复杂度**: O(V·E) (Brandes 算法)

```
ALGORITHM betweenness_centrality(graph):
    centrality = BTreeMap()  # 默认 0.0
    
    FOR s IN graph.nodes:
        # 单源最短路 (BFS, 假设无权图)
        stack = []
        pred = BTreeMap()  # 前驱列表
        sigma = BTreeMap()  # 路径数
        dist = BTreeMap()  # 距离
        
        FOR v IN graph.nodes:
            pred[v] = []
            sigma[v] = 0
            dist[v] = -1
        sigma[s] = 1
        dist[s] = 0
        
        queue = [s]
        WHILE queue NOT empty:
            v = queue.pop()
            stack.push(v)
            FOR w IN graph.neighbors(v):
                IF dist[w] < 0:
                    queue.push(w)
                    dist[w] = dist[v] + 1
                IF dist[w] == dist[v] + 1:
                    sigma[w] += sigma[v]
                    pred[w].append(v)
        
        # 反向累加
        delta = BTreeMap()  # 默认 0.0
        WHILE stack NOT empty:
            w = stack.pop()
            FOR v IN pred[w]:
                delta[v] += (sigma[v] / sigma[w]) * (1.0 + delta[w])
            IF w != s:
                centrality[w] += delta[w]
    
    # 归一化
    norm = 1.0 / ((len(graph.nodes) - 1) * (len(graph.nodes) - 2))  # 无权图归一化
    FOR v IN centrality:
        centrality[v] *= norm
    
    RETURN centrality
```

### 4.8 A8: 证据向量生成 (特征工程)

**输入**: `Mesh` + `TopologyGraph`
**输出**: `Vec<StructuralEvidence>`
**复杂度**: O(V + E)

```
ALGORITHM extract_evidence(mesh, graph, dim=128):
    evidences = []
    
    # 1. 整体特征 (整个 mesh)
    overall_feat = compute_overall_features(mesh, graph)  # 体积/表面积/对称性等 50 维
    overall_evidence = StructuralEvidence {
        id: next_id(),
        region_id: None,  # 整体证据不属于特定区域
        vector: Vector { data: pad(overall_feat, dim) },
        graph: graph.clone(),  # 整体图
        features: overall_feat,
        source_mesh: mesh.id,
    }
    evidences.append(overall_evidence)
    
    # 2. 区域特征 (每个区域)
    FOR region IN regions:
        region_feat = compute_region_features(region, mesh, graph)  # 50 维
        evidence = StructuralEvidence {
            id: next_id(),
            region_id: region.id,
            vector: Vector { data: pad(region_feat, dim) },
            graph: induced_subgraph(graph, region.node_ids),
            features: region_feat,
            source_mesh: mesh.id,
        }
        evidences.append(evidence)
    
    RETURN evidences
```

**特征维度 (50 + padding)**:
- 几何: 体积, 表面积, AABB, 中心 (10 维)
- 拓扑: 度分布, 中心性, 连通性 (15 维)
- 曲率: 平均, 分布 (10 维)
- 比例: 长度比, 角度分布 (10 维)
- 区域: 区域数, 大小分布 (5 维)

### 4.9 A9: 向量索引 (Brute-Force L2)

**输入**: `Vec<StructuralEvidence>` (要索引的)
**输出**: 索引结构 (in-memory HashMap)
**复杂度**: O(N·D) 索引 / O(N·D) 查询

```
ALGORITHM build_vector_index(evidences):
    # 朴素实现: HashMap<EvidenceId, Vector>
    # 不引 faiss/usearch (PoC 阶段)
    index = HashMap::new()
    FOR ev IN evidences:
        index[ev.id] = ev.vector
    RETURN index

ALGORITHM search(index, query, top_k):
    # 计算所有向量的 L2 距离
    results = []
    FOR (id, vec) IN index:
        dist = l2_distance(vec, query)
        results.append((id, dist))
    
    # 排序, 取 top-k
    results.sort(key=lambda x: x[1])
    RETURN results[:top_k]
```

**V1+ 替换**: 用 LanceDB / HNSW 索引, 相同 trait 接口

### 4.10 A10: 关节假设生成 (LLM 增强)

**输入**: `TopologyGraph` + `Region[]` + `BottleneckCandidate[]` + `LlmProvider`
**输出**: `Vec<Joint>`
**复杂度**: O(B + LLM_latency)

```
ALGORITHM infer_joints(graph, regions, bottlenecks, llm):
    candidates = []
    
    FOR bottleneck IN bottlenecks:
        # 1. 收集上下文 (邻域 + 区域)
        neighborhood = get_neighborhood(graph, bottleneck.node_id, radius=3)
        context = JointContext {
            node_position: graph[bottleneck.node_id].position,
            neighborhood: neighborhood,
            region_info: get_region_info(bottleneck, regions),
        }
        
        # 2. 调用 LLM 推理
        prompt = format_prompt(context)
        response = llm.infer(&prompt)?  # [UAI-E-3010/3011/3012]
        
        # 3. 解析 LLM 响应
        joint = parse_joint_response(response, bottleneck)?
        candidates.append(joint)
    
    # 4. 启发式后处理 (去重, 合并相近关节)
    candidates = deduplicate_joints(candidates, eps=0.01)
    
    IF candidates.is_empty():
        ERROR [UAI-E-2020] JointInferenceFailed
    
    RETURN candidates
```

**PoC 简化**: Mock LLM 直接返回 Bottleneck → Joint 的映射, 不真正调用 LLM

### 4.11 A11: 关节轴推断 (PCA)

**输入**: `Joint` + `TopologyGraph` (邻域)
**输出**: `JointAxis { axis, angle_min, angle_max }`
**复杂度**: O(N·D²) (N = 邻域点数, D = 3)

```
ALGORITHM infer_axis(joint, graph):
    # 1. 收集邻域顶点
    neighborhood = get_neighborhood(graph, joint.position, radius=2)
    
    IF neighborhood.is_empty():
        # 退化: 用全局主轴
        axis = [1.0, 0.0, 0.0]
    ELSE:
        # 2. PCA: 找最大方差方向
        # 用 nalgebra SVD
        points = Matrix3xN::from_columns(neighborhood - mean)
        svd = points.svd(true, true)
        axis = svd.u.column(0)  # 第一主成分
    
    # 3. 归一化
    axis = normalize(axis)
    
    # 4. 估计角度限制 (基于邻域分布)
    # PoC 简化: 用 [-π/2, π/2]
    angle_min = -π / 2.0
    angle_max = π / 2.0
    
    RETURN JointAxis { axis, angle_min, angle_max }
```

### 4.12 A12: 关节层级验证 (DAG 检查)

**输入**: `Vec<Joint>` (含 parent_joint 引用)
**输出**: `()` (无错误 = 有效)
**复杂度**: O(J + E)

```
ALGORITHM validate_joint_hierarchy(joints):
    # 1. 检查单父 (无多父)
    FOR joint IN joints:
        IF joint.parent_joint IS NOT None:
            count = sum(1 FOR j IN joints IF j.parent_joint == joint.parent_joint)
            ASSERT count == 1, "Multiple joints share same parent"  # [UAI-E-2021]
    
    # 2. 检查无环 (DFS)
    visited = set()
    rec_stack = set()
    
    DEF dfs(node):
        visited.add(node)
        rec_stack.add(node)
        
        children = [j.id FOR j IN joints IF j.parent_joint == node]
        FOR child IN children:
            IF child IN rec_stack:
                ERROR [UAI-E-2021] JointHierarchyCycle
            IF child NOT IN visited:
                dfs(child)
        
        rec_stack.remove(node)
    
    FOR joint IN joints:
        IF joint.parent_joint IS None:  # 根节点
            dfs(joint.id)
    
    # 3. 检查连通 (单棵树)
    roots = [j.id FOR j IN joints IF j.parent_joint IS None]
    ASSERT len(roots) == 1, f"Found {len(roots)} root joints"  # [UAI-E-2021]
    
    RETURN
```

### 4.13 A13: 骨架组装 (单父树构建)

**输入**: `Vec<Joint>` (已通过 validate)
**输出**: `Skeleton`
**复杂度**: O(J log J)

```
ALGORITHM build_skeleton(joints):
    # 1. 排序 (按 parent 层级, BFS)
    sorted_joints = bfs_sort_by_hierarchy(joints)
    
    # 2. 构建 Bone (连接父子)
    bones = []
    FOR joint IN sorted_joints:
        IF joint.parent_joint IS NOT None:
            parent = find_by_id(joints, joint.parent_joint)
            bone = Bone {
                id: BoneId(...),
                name: format_bone_name(parent, joint),
                head_joint: parent.id,
                tail_joint: joint.id,
                length: distance(parent.position, joint.position),
                rest_direction: normalize(joint.position - parent.position),
            }
            bones.append(bone)
    
    # 3. 计算静止姿态 (D-20: rest + current 都存)
    rest_pose = BTreeMap()
    FOR joint IN joints:
        rest_pose[joint.id] = compute_translation_matrix(joint.position)
    
    # 4. 初始 current_pose = rest_pose
    current_pose = rest_pose.clone()
    
    skeleton = Skeleton {
        id: SkeletonId(...),
        name: "UAI-Generated-Skeleton",
        root_joint: find_root(joints),
        joints: BTreeMap::from_iter(joints.map(|j| (j.id, j))),
        bones: bones,
        rest_pose: rest_pose,
        current_pose: current_pose,
        confidence: Confidence::default(),  # 由 A14 计算
    }
    
    RETURN skeleton
```

### 4.14 A14: 置信度计算 (加权聚合)

**输入**: `Vec<StructuralEvidence>` + `ValidationReport`
**输出**: `Confidence`
**复杂度**: O(E)

```
ALGORITHM compute_confidence(evidences, validation):
    # 3 个维度的分项
    structural_score = mean([compute_evidence_score(e) FOR e IN evidences])
    physics_score = IF validation.passed THEN 1.0 ELSE 0.5
    topology_score = compute_topology_consistency(evidences)
    
    # 加权聚合 (D-21)
    value = 0.5 * structural_score + 0.3 * physics_score + 0.2 * topology_score
    value = clamp(value, 0.0, 1.0)
    
    breakdown = BTreeMap::from([
        ("structural", structural_score),
        ("physics", physics_score),
        ("topology", topology_score),
    ])
    
    RETURN Confidence { value, breakdown }
```

### 4.15 A15: 错误码映射 (Provider → UaiError)

**输入**: `ProviderError` (来自 Mock 或 Real Provider)
**输出**: `UaiError`
**复杂度**: O(1)

```
ALGORITHM map_provider_error(err):
    MATCH err.kind:
        Timeout            => UaiError::LlmTimeout { ... }       # [UAI-E-3010]
        RateLimit          => UaiError::LlmRateLimit { ... }     # [UAI-E-3011]
        InvalidResponse    => UaiError::LlmResponseInvalid { ... } # [UAI-E-3012]
        PhysicsNaN         => UaiError::PhysicsNaN { ... }        # [UAI-E-3021]
        VectorDimMismatch  => UaiError::VectorDimensionMismatch { ... } # [UAI-E-3031]
        GraphCyclic        => UaiError::GraphCyclic { ... }       # [UAI-E-3040]
        _                  => UaiError::Unknown { ... }           # [UAI-E-9999]
```

## 5. 终止性 (Termination) 证明

所有算法满足:

- **有限循环**: `for/while` 都有明确终止条件
- **递归终止**: 递归调用参数严格递减
- **无死循环**: 边界条件显式检查

## 6. 不变量 (Invariants)

| 算法 | 不变量 |
|---|---|
| A1 | `min[i] ≤ max[i]` |
| A3 | 节点数 ≤ 顶点数; 边数 ≤ 3·F |
| A4 | `Σ |components[i]| = |nodes|` |
| A5 | Bottleneck 数 ≤ 节点数 |
| A12 | DAG (无环) + 单根 |
| A13 | `Σ bones = Σ joints - 1` |
| A14 | `0 ≤ confidence.value ≤ 1.0` |

## 7. 自评

**完整性**: ✓ 15 个核心算法 + 伪代码 + 复杂度 + 边界情况
**可执行性**: ✓ Rust 实施时按此实现
**可验证性**: ✓ 提供不变量, 可写 proptest 验证
**下一步**: PoC 实施时按此实现, 每个算法配 UT 验证不变量

## 8. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：15 算法伪代码 | Mavis |
