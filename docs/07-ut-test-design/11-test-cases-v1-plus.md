# §11. 测试用例 (V1+ 扩展)

> 📄 **来源**: `UAI-UT-001 §11` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [10-test-cases-modules](10-test-cases-modules.md) | ➡️ 下一节: [12-acceptance](12-acceptance.md)

---


V1+ 范围扩展点 (DCC 集成层、新输入类型、新输出原语、API 网络层) 的单元测试设计, 编号 UAI-UT-CASE-131~170。

### UAI-DD-DCC-001~004 — DCC 通用集成层 (UAI-DD-DCC-*)

**职责**: 双通道适配主流 3D 软件: 原生脚本通道 (优先) + RPA 通道 (兜底)

**内部组件**: `DccSession`, `NativeBindingRegistry`, `UiAutomationProfileRegistry`, `USOPCompiler (DCC 端)`, `RpaChannel`, `NativeScriptingChannel`

**关联追踪**: UAI-API-005 (DCC 集成预留), UAI-DD-§11.5, OI-06

**测试目标**:
- USOP 抽象层与 Provider 接口一致
- 能力探测优先 Native, 失败时回退 RPA
- RPA 默认禁用, 须显式启用
- 失败/超时计入既有 degraded_mode_flags (DccRpaFallbackUsed/DccRpaOperationFailed)

**测试用例**:

#### UAI-UT-CASE-131: USOP 编译为各 DCC 原生脚本

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | NativeBindingRegistry |
| **前置条件** | DCC registry 含 Maya/Blender/Houdini 绑定 |
| **输入** | compile_usop(usop, target_dcc='Maya') |
| **操作** | 调用 |
| **期望输出** | 返回 Maya MEL/Python 脚本字符串; 不同 DCC 输出不同但语义等价 |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-DD-DCC-002, UAI-DD-DCC-001 |
| **关联追踪** | UAI-DD-§11.5.2, UAI-DD-DCC-001 |

#### UAI-UT-CASE-132: 能力探测: Native 优先

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | select_channel |
| **前置条件** | Maya 在 Native registry 中 |
| **输入** | select_channel('Maya', 'CreateJoint') |
| **操作** | 调用 |
| **期望输出** | 返回 NativeScriptingChannel; 不调用 RPA |
| **Mock 策略** | Spy on RPA |
| **覆盖需求** | UAI-DD-DCC-000 (Native 优先) |
| **关联追踪** | UAI-DD-§11.5.3, UAI-DD-DCC-002 |

#### UAI-UT-CASE-133: 能力探测: Native 缺失回退 RPA

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | select_channel |
| **前置条件** | 某老旧 DCC 不在 Native registry, 但在 RPA profile registry |
| **输入** | select_channel('LegacyDCC', 'CreateJoint') |
| **操作** | 调用 |
| **期望输出** | 返回 RpaChannel; 标记 DccRpaFallbackUsed |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-000, UAI-DD-DCC-002 |
| **关联追踪** | UAI-DD-§11.5.3 |

#### UAI-UT-CASE-134: RPA 默认禁用

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | select_channel |
| **前置条件** | RPA channel 未在 config 中启用 |
| **输入** | select_channel (尝试 RPA 路径) |
| **操作** | 调用 |
| **期望输出** | 返回 Unsupported(reason: 'rpa_disabled') 或 Err; 不静默激活 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (默认禁用) |
| **关联追踪** | UAI-DD-§11.5.5, UAI-DD-DCC-004 |

#### UAI-UT-CASE-135: RPA UiAccessibilityLocator 优先于图像匹配

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | UiAccessibilityLocator |
| **前置条件** | DCC 软件有可访问性 API |
| **输入** | locate(control_id='Joint_Button') |
| **操作** | 调用 |
| **期望输出** | 优先返回 Accessibility tree 找到的节点; 不调用 ImageFallbackLocator |
| **Mock 策略** | Spy on ImageFallbackLocator |
| **覆盖需求** | UAI-DD-DCC-003 (Accessibility 优先) |
| **关联追踪** | UAI-DD-§11.5.4, UAI-DD-DCC-003 |

#### UAI-UT-CASE-136: RPA StateVerifier 闭环验证

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | StateVerifier |
| **前置条件** | 执行 CreateJoint 后 |
| **输入** | verify_state(expected: joint_created) |
| **操作** | 调用 |
| **期望输出** | 读取场景大纲/属性面板; 匹配到 joint 即 Ok; 否则 Err |
| **Mock 策略** | Mock DCC session state |
| **覆盖需求** | UAI-DD-DCC-003 (闭环验证) |
| **关联追踪** | UAI-DD-§11.5.4 |

#### UAI-UT-CASE-137: SessionRecorder 记录操作序列

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | SessionRecorder |
| **前置条件** | RPA 执行 N 步操作 |
| **输入** | execute_and_record |
| **操作** | 执行 + 记录 |
| **期望输出** | recording 数组含 N 步操作 + 每步验证结果; 可重放 (供失败分析) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-003, UAI-NFR-OBS-002 |
| **关联追踪** | UAI-DD-§11.5.4, UAI-NFR-OBS-002 |

#### UAI-UT-CASE-138: 预演/可回滚检查点

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | RPA 沙箱 (V1+ 设计方向) |
| **前置条件** | 目标 DCC 支持场景快照 |
| **输入** | execute_with_checkpoint |
| **操作** | 执行 |
| **期望输出** | 先 snapshot; 失败时 rollback 到 snapshot; 成功时 commit |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (可回滚) |
| **关联追踪** | UAI-DD-§11.5.5, UAI-DD-DCC-004 |

#### UAI-UT-CASE-139: DCC 错误码 (UAI-ERRC-5001~5003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 |
| **前置条件** | 各错误场景 |
| **输入** | 各错误触发 |
| **操作** | 调用 |
| **期望输出** | 5001 原生绑定缺失; 5002 RPA 定位失败; 5003 RPA 状态校验不通过 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-§11.5.6, UAI-ERRC-§9 |
| **关联追踪** | UAI-DD-§11.5.6 |

#### UAI-UT-CASE-140: DCC Provider 独立进程隔离

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | DCC Runtime |
| **前置条件** | DCC Provider 进程与 Rust Core 进程分离 |
| **输入** | IPC 通信 |
| **操作** | 跨进程调用 |
| **期望输出** | 通信仅通过序列化数据; 不共享 Rust Core 内存; 进程崩溃不污染 Core |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-RUST-003, UAI-DD-DCC-004 |
| **关联追踪** | UAI-DD-§11.5.5, UAI-NFR-RUST-003 |


---

### V1-INPUT — 新输入类型适配层 (Point Cloud / 3DGS / Video / Mocap, UAI-REQ-附录A.1)

**职责**: 扩展 Ingestion 接受非 Mesh 输入, 通过统一抽象转为内部表示

**内部组件**: `PointCloudAdapter`, `ThreeDGSAdapter`, `VideoAdapter`, `MocapAdapter`, `InputTypeRouter`

**关联追踪**: UAI-REQ-§13, 附录A.1, UAI-ERRC-1001 (格式不支持)

**测试目标**:
- 每种输入类型的 Adapter 独立单元测试
- Adapter 输出为统一 InternalMesh 或新 InternalPointCloud / InternalSequence
- 输入类型与 Adapter 路由 1:1
- V1+ 范围覆盖率目标: 0.70/0.60 (初期)

**测试用例**:

#### UAI-UT-CASE-141: PointCloudAdapter 输出统一表示

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PointCloudAdapter |
| **前置条件** | fixture: pointcloud/v1/clean_plant.ply |
| **输入** | ingest(file, PointCloud) |
| **操作** | 解析 + 表面重建 |
| **期望输出** | Ok(InternalPointCloud { points[], normals[], density }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-§13, UAI-REQ-附录A.1 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-142: VideoAdapter 提取 Motion Evidence

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | VideoAdapter |
| **前置条件** | fixture: video/v1/walking_figure.mp4 |
| **输入** | ingest(file, Video) |
| **操作** | 逐帧 + 特征点追踪 |
| **期望输出** | Ok(InternalSequence { frames[], motion_vectors[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1, UAI-FR-DEC-007 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-143: 3DGSAdapter 高斯球解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ThreeDGSAdapter |
| **前置条件** | fixture: 3dgs/v1/scene.ply |
| **输入** | ingest(file, ThreeDGS) |
| **操作** | 解析高斯参数 |
| **期望输出** | Ok(InternalGaussianSet { gaussians[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-144: MocapAdapter BVH/FBX 解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MocapAdapter |
| **前置条件** | fixture: mocap/v1/walk.bvh |
| **输入** | ingest(file, Mocap) |
| **操作** | 骨骼层级 + 帧数据 |
| **期望输出** | Ok(InternalMocap { skeleton_hierarchy, frames[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research→V1) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-145: InputTypeRouter 路由分发

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | InputTypeRouter |
| **前置条件** | type=PointCloud, file=ply |
| **输入** | route(file, type) |
| **操作** | 路由 |
| **期望输出** | 调用 PointCloudAdapter; 不调用 MeshParser |
| **Mock 策略** | Spy on adapters |
| **覆盖需求** | UAI-REQ-附录A.1 (V1+ 多类型) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-146: 未知输入类型拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | InputTypeRouter |
| **前置条件** | type=Hologram (虚构) |
| **输入** | route |
| **操作** | 调用 |
| **期望输出** | Err(UnsupportedInputType) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERRC-1001 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-147: Adapter 失败不污染其他 Adapter

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | InputTypeRouter |
| **前置条件** | PointCloudAdapter 注入失败 |
| **输入** | route(PC file, PointCloud) |
| **操作** | 调用 |
| **期望输出** | Err; 不影响其他 Adapter 的注册/路由表 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-148: VideoAdapter Motion 证据压缩

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VideoAdapter, EvidenceSummarizer |
| **前置条件** | 30s 视频 → 900 帧 |
| **输入** | ingest + extract_motion_evidence |
| **操作** | 完整 |
| **期望输出** | motion_evidence 长度 < 100 (摘要后); 原始帧不暴露给 LLM |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (严禁原始数据) |
| **关联追踪** | UAI-REQ-附录A.1, UAI-FR-AI-001 |

#### UAI-UT-CASE-149: Dynamic 3DGS 时序维度

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ThreeDGSAdapter |
| **前置条件** | fixture: 3dgs_dynamic/v1/anim.ply (含时间维) |
| **输入** | ingest(file, DynamicThreeDGS) |
| **操作** | 解析 |
| **期望输出** | Ok(InternalDynamicGaussianSet { gaussians_per_frame[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-150: 新输入类型覆盖 Ingestion 完整性校验

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 各 Adapter |
| **前置条件** | fixture: 损坏的 PC/Video/3DGS |
| **输入** | ingest |
| **操作** | 校验 |
| **期望输出** | 每个 Adapter 调用 IntegrityValidator; Err(IngestError::IntegrityViolation) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001, UAI-NFR-SEC-001 |


---

### V1-OUTPUT — 新输出原语编译器 (Muscle / Tendon / Cable / Soft Structure, UAI-REQ-附录A.2)

**职责**: 扩展 Rig Compiler 产出 Soft 原语, 不止 Bone/Rigid/Hinge/Ball Joint

**内部组件**: `MuscleExporter`, `TendonExporter`, `CableExporter`, `SoftStructureExporter`, `ProceduralDeformationCompiler`

**关联追踪**: UAI-REQ-§23, 附录A.2, UAI-FR-RIG-001~006

**测试目标**:
- Soft 原语导出字段完整且符合 Universal Rig Graph 表示
- 导出与已有 Bone/Hinge 等原语并存
- 可逆性: Universal Rig Graph → 导出 → Universal Rig Graph 语义等价

**测试用例**:

#### UAI-UT-CASE-151: MuscleExporter 产出 Muscle 原语

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MuscleExporter |
| **前置条件** | DSL 含 muscle declaration |
| **输入** | export(rig_graph) |
| **操作** | 导出 |
| **期望输出** | Muscle { origin, insertion, max_force, activation_curve } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-REQ-附录A.2 |
| **关联追踪** | UAI-REQ-§23, UAI-REQ-附录A.2 |

#### UAI-UT-CASE-152: TendonExporter 路线规划

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | TendonExporter |
| **前置条件** | DSL 含 tendon 路径 |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Tendon { path[], anchor_points, friction_coefficient } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-153: CableExporter 多关节柔性

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CableExporter |
| **前置条件** | DSL 含 cable 跨越多 joint |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Cable { segments[], stiffness_per_segment, slack } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-154: SoftStructureExporter 弹性体参数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SoftStructureExporter |
| **前置条件** | DSL 含 soft_body region |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | SoftStructure { stiffness_matrix, damping, mass_distribution } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-155: ProceduralDeformationCompiler 规则驱动形变

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ProceduralDeformationCompiler |
| **前置条件** | DSL 含 procedural_deform { trigger, fn } |
| **输入** | compile |
| **操作** | 编译 |
| **期望输出** | ProceduralDeform { trigger_condition, deform_function_ref } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-156: RetargetMapping 跨骨架映射

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | RetargetMappingExporter (V1+ 新增) |
| **前置条件** | 源骨架 + 目标骨架, 已知 joint name mapping |
| **输入** | export_retarget(src, tgt) |
| **操作** | 导出 |
| **期望输出** | RetargetMap { joint_pairs[], rest_pose_delta[] } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-006 (V1/Research) |
| **关联追踪** | UAI-REQ-§23, UAI-FR-RIG-006 |

#### UAI-UT-CASE-157: Soft 原语与 Rigid 原语并存

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | 全部 Exporter |
| **前置条件** | UniversalRigGraph 同时含 Bone 与 Muscle |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | 导出结果含两类原语; 互不覆盖; 总数 = Bone 数 + Muscle 数 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-FR-RIG-001 |

#### UAI-UT-CASE-158: 导出 → Universal Rig 往返一致

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | 全部 Exporter + Rig Compiler |
| **前置条件** | 50 个随机 rig graph |
| **输入** | export → parse_back |
| **操作** | 属性测试 |
| **期望输出** | 语义等价 (节点数/边数/类型一致); 字段顺序无关 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-DATA-003 |
| **关联追踪** | UAI-FR-RIG-001 |

#### UAI-UT-CASE-159: 导出格式 (FBX) 中性序列化

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | SkeletonExporter (V1+ 扩展) |
| **前置条件** | FBX SDK 注入 (mock) |
| **输入** | export_skeleton(rig, format=FBX) |
| **操作** | 导出 |
| **期望输出** | FBX 文件含 Skeleton + Skinning; 可被 Maya/Blender 读取 |
| **Mock 策略** | FBX SDK mock |
| **覆盖需求** | UAI-FR-RIG-003 (V1 完整) |
| **关联追踪** | UAI-REQ-附录A.2 |

#### UAI-UT-CASE-160: DCC 导出闭环 (RIG-001 + DCC)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DCC Runtime + Exporter |
| **前置条件** | 目标 DCC=Blender; 启用 Native 通道 |
| **输入** | export_via_dcc(rig, dcc='Blender') |
| **操作** | 调用 |
| **期望输出** | USOP 序列经 Native channel 到达 Blender; 验证后导出; 含 Rigid + Soft |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-FR-RIG-001 + UAI-DD-DCC-001 |
| **关联追踪** | UAI-DD-§11.5 + UAI-FR-RIG-001 |


---

### V1-API — API Gateway 网络层 (UAI-NFR-EXT-001 + UAI-API-001~005 网络化)

**职责**: 对外提供 HTTP/gRPC 接口, 实现 MOD-013 的网络化形态 (CLI 与 API 并存)

**内部组件**: `HttpServer (axum/actix)`, `GrpcServer (可选)`, `ApiAuth`, `RateLimiter`, `OpenApiSpec`

**关联追踪**: UAI-NFR-EXT-001, UAI-API-001~005, UAI-NFR-SEC-001~003

**测试目标**:
- 请求字段映射与 CLI 一致 (UAI-DD-IF-001~004 复用)
- 状态码与 status 字段对应
- 认证/授权/限流策略独立测试
- OpenAPI 规范自动生成与人工维护对齐

**测试用例**:

#### UAI-UT-CASE-161: POST /v1/assets 字段映射

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | HTTP request with multipart upload |
| **输入** | POST /v1/assets |
| **操作** | 路由 + 解析 |
| **期望输出** | 字段映射到 UAI-DD-IF-001 RequestSchemaValidator; 返回 200 + run_id |
| **Mock 策略** | HTTP test client (axum::TestServer) |
| **覆盖需求** | UAI-API-001 |
| **关联追踪** | UAI-DD-MOD-013 (V1+), UAI-API-001 |

#### UAI-UT-CASE-162: GET /v1/runs/:id 状态码语义

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | run_id 存在/不存在/已完成 |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | Accepted: 202; Completed: 200; Failed: 200 (with body); NotFound: 404 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-002, UAI-NFR-OBS-001 |
| **关联追踪** | UAI-API-002 |

#### UAI-UT-CASE-163: POST /v1/corrections 修正提交

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | 有效 correction req |
| **输入** | POST /v1/corrections |
| **操作** | 调用 |
| **期望输出** | 200 + correction_id; 401 if unauthenticated |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-003, UAI-NFR-SEC-002 |
| **关联追踪** | UAI-API-003 |

#### UAI-UT-CASE-164: 认证 (JWT) 中间件

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | ApiAuth |
| **前置条件** | 无 token / 过期 token / 有效 token |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | 无: 401; 过期: 401; 有效: 200 |
| **Mock 策略** | Mock Auth provider |
| **覆盖需求** | UAI-NFR-SEC-002 |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-165: 限流 (Rate Limit)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | RateLimiter |
| **前置条件** | 100 req/s, 持续 5s |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | 前 ~100 通过, 之后 429 Too Many Requests |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 (运维安全) |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-166: OpenAPI 规范与实现对齐

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | OpenApiSpec |
| **前置条件** | openapi.yaml in repo |
| **输入** | auto-validate against running server |
| **操作** | 测试 |
| **期望输出** | 所有 endpoints 严格匹配 spec; 字段类型一致; 错误响应 schema 匹配 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-001 (可观测) |
| **关联追踪** | UAI-NFR-OBS-001 |

#### UAI-UT-CASE-167: gRPC 通道 (V1+ 可选) 与 HTTP 字段一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | GrpcServer |
| **前置条件** | Proto 定义与 openapi 对齐 |
| **输入** | gRPC SubmitAsset |
| **操作** | 调用 |
| **期望输出** | 返回字段与 HTTP 路径相同 (语义一致) |
| **Mock 策略** | tonic test client |
| **覆盖需求** | UAI-NFR-EXT-001 (协议无关) |
| **关联追踪** | UAI-NFR-EXT-001 |

#### UAI-UT-CASE-168: 大文件上传分块处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | HttpServer |
| **前置条件** | asset > 100MB |
| **输入** | multipart upload |
| **操作** | 调用 |
| **期望输出** | 流式处理; 不一次性加载内存; 失败时部分写入回滚 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-NFR-PERF-001 |

#### UAI-UT-CASE-169: TLS/HTTPS 强制

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | HttpServer |
| **前置条件** | HTTP-only 配置 |
| **输入** | http://server/... |
| **操作** | 调用 |
| **期望输出** | 生产模式: 重定向到 HTTPS 或拒绝; 测试模式: 允许 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-170: CORS 策略 (浏览器客户端)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | HttpServer |
| **前置条件** | Origin: 允许/拒绝列表 |
| **输入** | OPTIONS 预检 + 实际请求 |
| **操作** | 调用 |
| **期望输出** | 允许: 200 + CORS 头; 拒绝: 403 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 (外部接口安全) |
| **关联追踪** | UAI-NFR-SEC-002 |


---
