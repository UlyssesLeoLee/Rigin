#!/usr/bin/env python3
# scripts/fix_mesh_parse.py — 修复 mesh.rs 中 name 提取的逻辑
import re
from pathlib import Path

p = Path('uai-core/src/mesh.rs')
text = p.read_text(encoding='utf-8')

# 替换 parse() 中 name 提取的逻辑
old_block = '''        let name = match &input.source {
            MeshSource::File(path) => path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(String::from),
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
    }'''

# 这是已经修改后的版本, 跳过
if old_block in text:
    print('Already updated')
else:
    # 用正则替换
    pattern = re.compile(
        r'        debug!\(\s*\n\s*vertices = vertices\.len\(\),\s*\n\s*triangles = triangles\.len\(\),\s*\n\s*"OBJ parsed"\s*\n\s*\);\s*\n\s*let mut mesh = Self::new\(vertices, triangles\)\?;\s*\n\s*if let MeshSource::File\(path\) = &input_source_dummy_for_log\(\) \{[^}]+\}\s*\n\s*Ok\(mesh\)\s*\n\s*\}',
        re.MULTILINE
    )
    new_block = '''        debug!(
            vertices = vertices.len(),
            triangles = triangles.len(),
            "OBJ parsed"
        );
        Self::new(vertices, triangles)
    }'''
    new_text, count = pattern.subn(new_block, text)
    if count > 0:
        text = new_text
        print(f'OK: 替换 {count} 处')
    else:
        print('FAIL: 正则未匹配')

# 删除 input_source_dummy_for_log 辅助函数
pattern2 = re.compile(
    r'\n/// 内部辅助:.*?\nfn input_source_dummy_for_log\(\) -> MeshSource \{\s*\n\s*MeshSource::Bytes\(Vec::new\(\)\)\s*\n\}',
    re.MULTILINE | re.DOTALL
)
new_text, count = pattern2.subn('', text)
if count > 0:
    text = new_text
    print(f'OK: 删除 input_source_dummy_for_log ({count} 处)')
else:
    print('NOTE: input_source_dummy_for_log 未找到 (可能已被删除)')

p.write_text(text, encoding='utf-8')
print('done')
