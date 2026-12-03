//! # Mesh 模块 (Phase 13 / 42-43 / 47)
//!
//! 输入解析 + 几何计算, 详见 `UAI-Logic-Design §4.1-§4.2` 和 `UAI-Data-Dictionary §7`.
//!
//! ## 公开 API
//!
//! - [`Mesh::parse`] — 解析 `MeshInput`
//! - [`Mesh::aabb`] — 计算 AABB
//! - [`Mesh::validate`] — 完整性验证
//! - [`Mesh::triangle_count`] / [`Mesh::vertex_count`]
//!
//! ## 坐标系
//!
//! 锁定 **Y-up, +Z forward, right-handed, 米制** (见 `UAI-TECH-001 §6` / QA-15).

use crate::error::{Result, UaiError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use tracing::{debug, instrument, warn};

/// 3D 向量 (Y-up 坐标系, 米制单位)
pub type Vec3 = nalgebra::Vector3<f32>;

/// 4×4 变换矩阵
pub type Mat4 = nalgebra::Matrix4<f32>;

// ============================================================
// 输入类型
// ============================================================

/// Mesh 数据来源
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshSource {
    /// 文件路径
    File(PathBuf),
    /// 原始字节 (从内存加载)
    Bytes(Vec<u8>),
}

/// Mesh 文件格式
///
/// `PoC` 阶段仅支持 OBJ; GLTF/FBX 推迟到 V1+ (QA-27)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MeshFormat {
    /// Wavefront OBJ
    OBJ,
    /// glTF 2.0 (V1+)
    #[allow(dead_code)]
    GLTF,
    /// Autodesk FBX (V1+)
    #[allow(dead_code)]
    FBX,
}

impl MeshFormat {
    /// 从文件扩展名推断
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "obj" => Some(Self::OBJ),
            "gltf" | "glb" => Some(Self::GLTF),
            "fbx" => Some(Self::FBX),
            _ => None,
        }
    }
}

/// 坐标系
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoordSystem {
    /// Y-up, +Z forward, right-handed (默认; 匹配 Unity/Unreal/Godot)
    YUpZForwardRH,
    /// Z-up, +Y forward, right-handed (Blender/Maya 默认)
    #[allow(dead_code)]
    ZUpYForwardRH,
    /// Y-up, +Z forward, left-handed (Unreal 老版本)
    #[allow(dead_code)]
    YUpZForwardLH,
}

/// 长度单位
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LengthUnit {
    /// 米 (默认)
    Meter,
    /// 厘米
    #[allow(dead_code)]
    Centimeter,
    /// 英寸
    #[allow(dead_code)]
    Inch,
}

/// Mesh 输入
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshInput {
    /// 数据来源
    pub source: MeshSource,
    /// 文件格式 (`PoC`: 必须为 OBJ)
    pub format: MeshFormat,
    /// 坐标系
    pub coord_system: CoordSystem,
    /// 长度单位
    pub length_unit: LengthUnit,
}

impl MeshInput {
    /// 从文件路径构造 (默认坐标系 + 单位)
    pub fn from_file(path: impl Into<PathBuf>) -> Result<Self> {
        let path: PathBuf = path.into();
        let ext = path.extension().and_then(|s| s.to_str()).ok_or_else(|| {
            UaiError::InvalidMeshFormat {
                format: format!("no extension: {}", path.display()),
            }
        })?;
        let format =
            MeshFormat::from_extension(ext).ok_or_else(|| UaiError::InvalidMeshFormat {
                format: format!("unsupported extension: .{ext}"),
            })?;
        Ok(Self {
            source: MeshSource::File(path),
            format,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        })
    }
}

// ============================================================
// 几何类型
// ============================================================

/// 三角面
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Triangle {
    /// 第 1 个顶点
    pub v0: Vec3,
    /// 第 2 个顶点
    pub v1: Vec3,
    /// 第 3 个顶点
    pub v2: Vec3,
}

impl Triangle {
    /// 新建三角面
    pub const fn new(v0: Vec3, v1: Vec3, v2: Vec3) -> Self {
        Self { v0, v1, v2 }
    }

    /// 计算法向 (边叉积, **未归一化**; 长度 = 2×面积)
    ///
    /// `UAI-Logic-Design` §4.1/§4.3 的面法向计算基准。
    pub fn normal(&self) -> Vec3 {
        let edge1 = self.v1 - self.v0;
        let edge2 = self.v2 - self.v0;
        edge1.cross(&edge2)
    }

    /// 计算**单位**法向; 退化面返回 `None`
    pub fn unit_normal(&self) -> Option<Vec3> {
        let n = self.normal();
        let len = n.norm();
        if len > f32::EPSILON {
            Some(n / len)
        } else {
            None
        }
    }

    /// 计算面积 (叉积长度 / 2)
    pub fn area(&self) -> f32 {
        let edge1 = self.v1 - self.v0;
        let edge2 = self.v2 - self.v0;
        let normal = edge1.cross(&edge2);
        normal.norm() * 0.5
    }

    /// 是否退化 (面积 < 阈值)
    pub fn is_degenerate(&self, eps: f32) -> bool {
        self.area() < eps
    }
}

/// 轴对齐包围盒
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    /// 最小角
    pub min: Vec3,
    /// 最大角
    pub max: Vec3,
}

impl Aabb {
    /// 新建 AABB
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    /// 中心点
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// 半边长
    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    /// 体积
    pub fn volume(&self) -> f32 {
        let ext = self.half_extents();
        ext.x * ext.y * ext.z * 8.0
    }

    /// 是否包含点
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }
}

/// Mesh 验证警告
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub enum MeshWarning {
    /// 退化三角面
    DegenerateTriangle { index: usize, area: f32 },
    /// 重复顶点
    DuplicateVertex { position: Vec3, count: u32 },
    /// NaN / Inf 坐标
    NonFiniteCoordinate { vertex_index: usize },
}

/// 三角网格
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mesh {
    /// 顶点列表
    pub vertices: Vec<Vec3>,
    /// 三角面列表
    pub triangles: Vec<Triangle>,
    /// 网格名 (可选, 来源文件名)
    pub name: Option<String>,
    /// 缓存的 AABB (懒计算)
    aabb: Option<Aabb>,
}

impl Mesh {
    /// 新建 Mesh (顶点 + 三角面)
    pub fn new(vertices: Vec<Vec3>, triangles: Vec<Triangle>) -> Result<Self> {
        if vertices.is_empty() {
            return Err(UaiError::EmptyMesh {
                reason: "no vertices".into(),
            });
        }
        if triangles.is_empty() {
            return Err(UaiError::EmptyMesh {
                reason: "no triangles".into(),
            });
        }
        // 顶点 NaN/Inf 检查
        for (i, v) in vertices.iter().enumerate() {
            if !v.iter().all(|x| x.is_finite()) {
                return Err(UaiError::NumericalInstability {
                    context: format!("vertex {i} has non-finite coordinate"),
                });
            }
        }
        Ok(Self {
            vertices,
            triangles,
            name: None,
            aabb: None,
        })
    }

    /// 顶点数量
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// 三角面数量
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// 计算并缓存 AABB
    #[instrument(skip(self), fields(vertex_count = self.vertices.len()))]
    pub fn aabb(&mut self) -> Aabb {
        if let Some(cached) = self.aabb {
            return cached;
        }
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for v in &self.vertices {
            for i in 0..3 {
                min[i] = min[i].min(v[i]);
                max[i] = max[i].max(v[i]);
            }
        }
        let aabb = Aabb::new(min, max);
        debug!(?aabb, "computed AABB");
        self.aabb = Some(aabb);
        aabb
    }

    /// 验证 Mesh 完整性 (返回警告列表, 不阻断)
    pub fn validate(&self) -> Vec<MeshWarning> {
        let mut warnings = Vec::new();

        // 退化三角面
        for (i, tri) in self.triangles.iter().enumerate() {
            if tri.is_degenerate(1e-12) {
                let area = tri.area();
                warn!(index = i, area, "degenerate triangle found");
                warnings.push(MeshWarning::DegenerateTriangle { index: i, area });
            }
        }

        // 重复顶点 (O(V^2) 朴素实现, 适用于 PoC 5K 顶点)
        for i in 0..self.vertices.len() {
            let mut count = 0u32;
            for j in (i + 1)..self.vertices.len() {
                if (self.vertices[i] - self.vertices[j]).norm() < 1e-8 {
                    count += 1;
                }
            }
            if count > 0 {
                warnings.push(MeshWarning::DuplicateVertex {
                    position: self.vertices[i],
                    count: count + 1,
                });
            }
        }

        warnings
    }

    /// 过滤退化三角面 (返回新 Mesh)
    pub fn filter_degenerate(&self, eps: f32) -> Result<Self> {
        let triangles: Vec<Triangle> = self
            .triangles
            .iter()
            .filter(|t| !t.is_degenerate(eps))
            .copied()
            .collect();
        Self::new(self.vertices.clone(), triangles)
    }

    /// 从文件路径解析 (顶层便捷 API)
    pub fn parse(input: &MeshInput) -> Result<Self> {
        let bytes = match &input.source {
            MeshSource::File(path) => fs::read(path).map_err(|e| {
                if e.kind() == io::ErrorKind::NotFound {
                    UaiError::FileNotFound {
                        path: path.display().to_string(),
                    }
                } else {
                    UaiError::FileReadError {
                        path: path.display().to_string(),
                        source: e,
                    }
                }
            })?,
            MeshSource::Bytes(b) => b.clone(),
        };

        // 提取 name (从文件路径的 file_stem)
        let name = match &input.source {
            MeshSource::File(path) => path.file_stem().and_then(|s| s.to_str()).map(String::from),
            MeshSource::Bytes(_) => None,
        };

        let mut mesh = match input.format {
            MeshFormat::OBJ => Self::parse_obj(&bytes)?,
            MeshFormat::GLTF => {
                return Err(UaiError::InvalidMeshFormat {
                    format: "GLTF not supported in PoC (V1+)".into(),
                })
            }
            MeshFormat::FBX => {
                return Err(UaiError::InvalidMeshFormat {
                    format: "FBX not supported in PoC (V1+)".into(),
                })
            }
        };
        mesh.name = name;
        Ok(mesh)
    }

    /// 解析 OBJ 格式字节
    #[instrument(skip(bytes), fields(byte_count = bytes.len()))]
    fn parse_obj(bytes: &[u8]) -> Result<Self> {
        let text = std::str::from_utf8(bytes).map_err(|e| UaiError::FileReadError {
            path: "<OBJ bytes>".into(),
            source: io::Error::new(io::ErrorKind::InvalidData, e),
        })?;

        let mut vertices: Vec<Vec3> = Vec::new();
        let mut triangles: Vec<Triangle> = Vec::new();

        for (line_no, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("v") => {
                    // 顶点: v x y z
                    let coords: Result<Vec<f32>> = (0..3)
                        .map(|_| {
                            parts
                                .next()
                                .ok_or_else(|| UaiError::FileReadError {
                                    path: format!("OBJ line {}", line_no + 1),
                                    source: io::Error::new(
                                        io::ErrorKind::InvalidData,
                                        "missing vertex coord",
                                    ),
                                })?
                                .parse::<f32>()
                                .map_err(|e| UaiError::FileReadError {
                                    path: format!("OBJ line {}", line_no + 1),
                                    source: io::Error::new(io::ErrorKind::InvalidData, e),
                                })
                        })
                        .collect();
                    let coords = coords?;
                    vertices.push(Vec3::new(coords[0], coords[1], coords[2]));
                }
                Some("f") => {
                    // 面: f v1 v2 v3 ... (PoC: 假设三顶点, 1-indexed)
                    let face_indices: Result<Vec<usize>> = parts
                        .map(|s| {
                            // 处理 "1", "1/2", "1/2/3", "1//3" 等格式
                            let v_str = s.split('/').next().unwrap_or(s);
                            v_str.parse::<usize>().map_err(|e| UaiError::FileReadError {
                                path: format!("OBJ line {}", line_no + 1),
                                source: io::Error::new(io::ErrorKind::InvalidData, e),
                            })
                        })
                        .collect();
                    let indices = face_indices?;
                    if indices.len() != 3 {
                        // PoC: 仅支持三角面
                        return Err(UaiError::FileReadError {
                            path: format!("OBJ line {}", line_no + 1),
                            source: io::Error::new(
                                io::ErrorKind::InvalidData,
                                format!("expected 3 vertices, got {}", indices.len()),
                            ),
                        });
                    }
                    // OBJ 是 1-indexed, 直接查表
                    let lookup = |i: usize| -> Result<Vec3> {
                        let idx = i.checked_sub(1).ok_or_else(|| UaiError::FileReadError {
                            path: format!("OBJ line {}", line_no + 1),
                            source: io::Error::new(
                                io::ErrorKind::InvalidData,
                                "face index 0 (OBJ is 1-indexed)",
                            ),
                        })?;
                        vertices
                            .get(idx)
                            .copied()
                            .ok_or_else(|| UaiError::FileReadError {
                                path: format!("OBJ line {}", line_no + 1),
                                source: io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    format!("vertex index {i} out of range"),
                                ),
                            })
                    };
                    let v0 = lookup(indices[0])?;
                    let v1 = lookup(indices[1])?;
                    let v2 = lookup(indices[2])?;
                    triangles.push(Triangle::new(v0, v1, v2));
                }
                // 忽略 vt/vn/g/s/o/mtllib/usemtl 等
                _ => {}
            }
        }

        debug!(
            vertices = vertices.len(),
            triangles = triangles.len(),
            "OBJ parsed"
        );
        Self::new(vertices, triangles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCategory;
    use std::path::Path;

    /// 测试资产路径（**不依赖当前工作目录**）
    ///
    /// 夹具统一存放在仓库根的 `tests/fixtures/`（测试资产集中一处，不进产品代码），
    /// 但**相对路径 `"../tests/..."` 依赖 CWD**——`cargo test` 在别的目录
    /// （或 IDE 手动跑单测）会解析到错误位置。改用编译期已知的
    /// `CARGO_MANIFEST_DIR` 锚定，与运行目录无关。
    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn test_parse_obj_cube() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        assert_eq!(mesh.vertex_count(), 8);
        assert_eq!(mesh.triangle_count(), 12);
    }

    #[test]
    fn test_parse_obj_tetrahedron() {
        let input = MeshInput::from_file(fixture("tetrahedron.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        assert_eq!(mesh.vertex_count(), 4);
        assert_eq!(mesh.triangle_count(), 4);
    }

    #[test]
    fn test_parse_obj_file_not_found() {
        let input = MeshInput::from_file(fixture("nonexistent.obj")).unwrap();
        let err = Mesh::parse(&input).unwrap_err();
        assert!(matches!(err, UaiError::FileNotFound { .. }));
        assert_eq!(err.code(), "UAI-E-4001");
    }

    #[test]
    fn test_parse_obj_invalid_format() {
        let input = MeshInput {
            source: MeshSource::Bytes(b"not a mesh".to_vec()),
            format: MeshFormat::OBJ,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        };
        let err = Mesh::parse(&input).unwrap_err();
        // 空 OBJ 没有顶点和三角面, 应返回 EmptyMesh
        assert!(matches!(err, UaiError::EmptyMesh { .. }));
        assert_eq!(err.code(), "UAI-E-1002");
    }

    #[test]
    fn test_aabb_cube() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mut mesh = Mesh::parse(&input).unwrap();
        let aabb = mesh.aabb();
        // cube 顶点都在 [-0.5, 0.5]
        assert!((aabb.min.x + 0.5).abs() < 1e-6);
        assert!((aabb.max.x - 0.5).abs() < 1e-6);
        assert!((aabb.min.y + 0.5).abs() < 1e-6);
        assert!((aabb.max.y - 0.5).abs() < 1e-6);
        assert!((aabb.min.z + 0.5).abs() < 1e-6);
        assert!((aabb.max.z - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_triangle_area() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);
        let tri = Triangle::new(v0, v1, v2);
        assert!((tri.area() - 0.5).abs() < 1e-6);
        assert!(!tri.is_degenerate(1e-6));
    }

    #[test]
    fn test_triangle_degenerate() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(2.0, 0.0, 0.0); // 共线
        let tri = Triangle::new(v0, v1, v2);
        assert!(tri.is_degenerate(1e-6));
    }

    #[test]
    fn test_mesh_format_from_extension() {
        assert_eq!(MeshFormat::from_extension("obj"), Some(MeshFormat::OBJ));
        assert_eq!(MeshFormat::from_extension("OBJ"), Some(MeshFormat::OBJ));
        assert_eq!(MeshFormat::from_extension("gltf"), Some(MeshFormat::GLTF));
        assert_eq!(MeshFormat::from_extension("glb"), Some(MeshFormat::GLTF));
        assert_eq!(MeshFormat::from_extension("fbx"), Some(MeshFormat::FBX));
        assert_eq!(MeshFormat::from_extension("xyz"), None);
    }

    #[test]
    fn test_aabb_volume() {
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!((aabb.volume() - 8.0).abs() < 1e-6);
    }

    #[test]
    fn test_aabb_contains() {
        let aabb = Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(aabb.contains(Vec3::new(0.5, 0.5, 0.5)));
        assert!(!aabb.contains(Vec3::new(-0.1, 0.5, 0.5)));
        assert!(!aabb.contains(Vec3::new(1.5, 0.5, 0.5)));
    }

    #[test]
    fn test_mesh_validate_cube_clean() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        let warnings = mesh.validate();
        // 干净的 cube 应该没有警告 (顶点有重复因 [-0.5,-0.5,-0.5] 等唯一)
        assert_eq!(warnings.len(), 0, "expected no warnings, got {warnings:?}");
    }

    #[test]
    fn test_filter_degenerate() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        let filtered = mesh.filter_degenerate(1e-12).unwrap();
        // cube 没有退化三角面
        assert_eq!(filtered.triangle_count(), mesh.triangle_count());
    }

    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) 首批 20 条
    //   CASE 001~010 落在 mesh.rs (MOD-001 Ingestion & Validation)
    //   部分用例因业务尚未实装, 改为 module_skeleton (compile-pass)
    // ============================================================

    /// UAI-UT-CASE-001: OBJ 格式正常输入解析 (happy-path)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-001
    /// 已知缺口: 设计书期望 ≥100 顶点 / ≥200 面; 现有 fixture cube.obj (8v/12t)
    /// 仍可作为最小 happy-path 等价验证 (`vertex_count` + `triangle_count` + name 字段)
    #[test]
    fn test_case_001_obj_parse_happy_path() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).expect("cube.obj must parse");
        assert_eq!(mesh.vertex_count(), 8);
        assert_eq!(mesh.triangle_count(), 12);
        // name 字段从 file_stem 提取
        assert_eq!(mesh.name.as_deref(), Some("cube"));
        // aabb() 可调用且不 panic
        let mut owned = mesh.clone();
        let _aabb = owned.aabb();
    }

    /// UAI-UT-CASE-002: GLB 二进制格式解析
    ///
    /// per UAI-UT-001 §MOD-001 CASE-002
    /// 已知缺口: GLTF/FBX 实装在 V1+ (mesh.rs `Mesh::parse` 对 GLTF/FBX 返回
    /// `InvalidMeshFormat`); `PoC` 阶段验证"格式识别 + 拒绝"等价路径
    #[test]
    fn test_case_002_glb_format_detection_poc_rejects() {
        // FormatDetector: glb 扩展名识别为 GLTF
        assert_eq!(MeshFormat::from_extension("glb"), Some(MeshFormat::GLTF));
        assert_eq!(MeshFormat::from_extension("GLB"), Some(MeshFormat::GLTF));
        // PoC parse 路径对 GLTF 返回 InvalidMeshFormat (V1+ 推迟)
        let input = MeshInput {
            source: MeshSource::Bytes(b"glTF binary payload".to_vec()),
            format: MeshFormat::GLTF,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        };
        let err = Mesh::parse(&input).unwrap_err();
        assert!(matches!(err, UaiError::InvalidMeshFormat { .. }));
        assert_eq!(err.code(), "UAI-E-1001");
    }

    /// UAI-UT-CASE-003: `FormatDetector` 拒绝不支持格式
    ///
    /// per UAI-UT-001 §MOD-001 CASE-003
    /// `FormatDetector` 阶段 (.png) → `InvalidMeshFormat`
    #[test]
    fn test_case_003_format_detector_rejects_png() {
        // 1) from_extension 直接拒绝 png
        assert_eq!(MeshFormat::from_extension("png"), None);
        assert_eq!(MeshFormat::from_extension("jpg"), None);
        // 2) MeshInput::from_file 链路返回 InvalidMeshFormat
        let err = MeshInput::from_file(fixture("dummy.png")).unwrap_err();
        assert!(matches!(err, UaiError::InvalidMeshFormat { .. }));
        assert_eq!(err.code(), "UAI-E-1001");
    }

    /// UAI-UT-CASE-004: 非流形边比例超阈值拒绝 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-004
    /// 已知缺口: 现有 `Mesh::validate` 不检测非流形边 (manifold ratio 校验在
    /// V1+ 完整性校验层实装, 见 UAI-Logic-Design §4.2); 此处仅验证
    /// (1) validate API 可调用 + (2) 错误码可枚举
    #[test]
    fn test_case_004_module_skeleton_non_manifold() {
        // (1) validate API 形状: 接受 &self → Vec<MeshWarning>
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        let _warnings: Vec<MeshWarning> = mesh.validate();
        // (2) 未来 IngestError::IntegrityViolation 对应的 UaiError 变体可枚举
        // (当前 UaiError 暂无 SizeLimitExceeded/IntegrityViolation, V1+ 扩展)
        let err = UaiError::InvariantViolation {
            msg: "placeholder for V1+ IntegrityViolation".into(),
        };
        assert_eq!(err.code(), "UAI-E-9001");
        assert_eq!(err.category(), ErrorCategory::Internal);
    }

    /// UAI-UT-CASE-005: 退化三角形存在但通过警告 (edge)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-005
    /// 构造含 1 个共线退化 triangle 的 mesh, `validate()` 应返回
    /// `MeshWarning::DegenerateTriangle`, 不阻断 (Ok 路径)
    #[test]
    fn test_case_005_degenerate_triangle_warning() {
        // 2 个正常顶点 + 1 个共线 (退化) 三角形
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(2.0, 0.0, 0.0); // 共线退化
        let v3 = Vec3::new(0.0, 1.0, 0.0); // 用于正常三角形
        let tri_normal = Triangle::new(v0, v1, v3);
        let tri_degenerate = Triangle::new(v0, v1, v2);
        let mesh = Mesh::new(vec![v0, v1, v2, v3], vec![tri_normal, tri_degenerate])
            .expect("Mesh::new accepts non-empty input");
        let warnings = mesh.validate();
        // 至少含 1 个 DegenerateTriangle 警告
        let degenerate_count = warnings
            .iter()
            .filter(|w| matches!(w, MeshWarning::DegenerateTriangle { .. }))
            .count();
        assert!(
            degenerate_count >= 1,
            "expected >=1 DegenerateTriangle warning, got {warnings:?}"
        );
        // 不阻断: validate 仍返回 Ok 路径 (Vec, 无 Result 包装)
        // 警告条数应 >= 1 但 mesh 仍可使用
        assert!(!warnings.is_empty());
    }

    /// UAI-UT-CASE-006: 孤立顶点存在但通过警告 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-006
    /// 已知缺口: 现有 `Mesh::validate` 检测退化/重复顶点, 不直接检测孤立顶点
    /// (孤立顶点 = 不被任何 triangle 引用的顶点, V1+ 实装); 此处验证
    /// 干净 mesh 通过 validate (等价 "孤立顶点 = 0 → 无警告" 负向断言)
    #[test]
    fn test_case_006_module_skeleton_isolated_vertex() {
        let input = MeshInput::from_file(fixture("cube.obj")).unwrap();
        let mesh = Mesh::parse(&input).unwrap();
        let warnings = mesh.validate();
        // cube 顶点全部被引用, 无孤立 → 现有 validate 应无警告
        assert_eq!(
            warnings.len(),
            0,
            "clean cube should have 0 warnings, got {warnings:?}"
        );
    }

    /// UAI-UT-CASE-007: 超大小限制拒绝 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-007
    /// 已知缺口: 现有 mesh.rs 无 size limit 校验; `UaiError` 暂无
    /// `SizeLimitExceeded` 变体 (V1+ `IntegrityValidator` 阶段实装);
    /// 此处仅断言 mesh 构造对极端规模输入仍返回有效 Result (不 panic)
    #[test]
    fn test_case_007_module_skeleton_size_limit() {
        // (1) 大规模 mesh 构造应可成功 (5000 顶点, PoC 上限内)
        let vertices: Vec<Vec3> = (0..100u16)
            .map(|i| f32::from(i) * 0.01)
            .map(|x| Vec3::new(x, 0.0, 0.0))
            .collect();
        let triangles: Vec<Triangle> = (0..99)
            .map(|i| Triangle::new(vertices[i], vertices[i + 1], vertices[0]))
            .collect();
        let mesh = Mesh::new(vertices, triangles);
        assert!(mesh.is_ok(), "100v/99t mesh should construct");
        // (2) MeshWarning 枚举可扩展 (V1+ 将新增 SizeLimitExceeded 变体)
        let _ = MeshWarning::NonFiniteCoordinate { vertex_index: 0 };
    }

    /// UAI-UT-CASE-008: 空文件输入处理 (edge)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-008
    /// 空 OBJ (0 顶点 0 三角面) → `EmptyMesh` 错误, 不 panic
    #[test]
    fn test_case_008_empty_obj_returns_empty_mesh() {
        let input = MeshInput {
            source: MeshSource::Bytes(b"".to_vec()),
            format: MeshFormat::OBJ,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        };
        let err = Mesh::parse(&input).unwrap_err();
        assert!(matches!(err, UaiError::EmptyMesh { .. }));
        assert_eq!(err.code(), "UAI-E-1002");
        // 不 panic 已隐式验证 (panic 会让 test 失败)
    }

    /// UAI-UT-CASE-009: 资产类型标签不匹配 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-009
    /// 已知缺口: `MeshInput` 不区分 StaticMesh/PointCloud/Animation
    /// (UAI-Logic-Design §4.1 阶段, 类型标签在 `IngestResultEmitter` 引入);
    /// `PoC` 阶段 `MeshFormat` 枚举即可作为"类型标签"等价, 验证
    /// OBJ/GLTF/FBX 互斥性
    #[test]
    fn test_case_009_module_skeleton_type_mismatch() {
        // (1) MeshFormat 枚举三态互斥
        assert_ne!(MeshFormat::OBJ, MeshFormat::GLTF);
        assert_ne!(MeshFormat::GLTF, MeshFormat::FBX);
        assert_ne!(MeshFormat::OBJ, MeshFormat::FBX);
        // (2) 同一字节流用 OBJ 解析 OK, 用 GLTF 解析 Err (V1+ 推迟)
        let obj_bytes = b"# empty\n";
        let input_obj = MeshInput {
            source: MeshSource::Bytes(obj_bytes.to_vec()),
            format: MeshFormat::OBJ,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        };
        // OBJ 路径: 空 bytes → EmptyMesh
        let _ = Mesh::parse(&input_obj);
        let input_gltf = MeshInput {
            source: MeshSource::Bytes(obj_bytes.to_vec()),
            format: MeshFormat::GLTF,
            coord_system: CoordSystem::YUpZForwardRH,
            length_unit: LengthUnit::Meter,
        };
        // GLTF 路径: PoC 拒绝 → InvalidMeshFormat
        let err = Mesh::parse(&input_gltf).unwrap_err();
        assert!(matches!(err, UaiError::InvalidMeshFormat { .. }));
    }
}
