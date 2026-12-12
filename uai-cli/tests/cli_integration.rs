//! # CLI 端到端回归测试（`UAI-BD-FUNC-012` / CASE-125 / CASE-127 / CASE-129）
//!
//! 本文件的存在理由：**`uai-cli` 此前零测试覆盖**。第 7 轮对抗审查修掉了
//! "`--format skeleton` 与 `--format json` 产出同一份东西" 这一缺陷，但**没有任何
//! 断言守着它** —— 与审计 §7.6 的 M7 / M8、§7.6.3 的 V-M2 属同一失败模式
//! （缺陷修好了，回归防线不存在）。
//!
//! 因此这里的断言**不写"跑通了"**，而是逐条钉住**只有正确实现才说得出口**的那句话：
//!
//! - 三段式封装两个分支的**字段互斥性**（`data` / `error` 不得同时有值）；
//! - 错误分支必须带 `code` / `message` / `stage` 三字段，且**不 panic、不打栈**；
//! - 两种 `export` 格式的**顶层键集合必须不同**（skeleton = Rig 子集，json = 完整产物）；
//! - 相同输入两次运行**字节级一致**（确定性）。
//!
//! 断言写法刻意避免"同时改多个变量"的恒真陷阱（见审计 §7.8.2 W-1）。
//!
//! ## 依赖说明
//!
//! 只用 `std::process::Command` ＋ `env!("CARGO_BIN_EXE_uai-cli")`（Cargo 内建，
//! 无需 `assert_cmd`）。`serde_json` 已是本包既有依赖，**未引入任何新外部 crate**。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// 被测二进制（由 Cargo 在编译期注入路径，**不依赖 CWD / PATH**）。
const BIN: &str = env!("CARGO_BIN_EXE_uai-cli");

/// 仓库根 `tests/fixtures/` 下的资产（**不依赖当前工作目录**）。
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// 一个**不存在**的资产路径（用于错误分支）。
fn missing_fixture() -> PathBuf {
    fixture("definitely_absent_for_cli_tests.obj")
}

/// 运行 CLI 并返回完整 `Output`。
fn run(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .output()
        .expect("uai-cli binary must be executable")
}

/// stdout 解码为 UTF-8（失败即 panic，便于定位）。
fn stdout_of(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout must be valid UTF-8")
}

/// stderr 解码为 UTF-8（失败即 panic，便于定位）。
fn stderr_of(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("stderr must be valid UTF-8")
}

/// 解析 JSON 文本；解析失败即 panic（避免"看起来像 JSON"的弱断言）。
fn parse_json(text: &str, what: &str) -> serde_json::Value {
    serde_json::from_str(text)
        .unwrap_or_else(|e| panic!("{what} must be valid JSON: {e}\n---\n{text}"))
}

/// 取 stderr 的**最后一个非空行**并解析为 JSON。
///
/// 错误分支的 stderr 形态是「人类可读提示行 ＋ 结构化 JSON 行」（CASE-129 要求友好提示，
/// CASE-127 要求结构化封装），因此必须只解析 JSON 那一行。
fn parse_last_json_line(text: &str, what: &str) -> serde_json::Value {
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_else(|| panic!("{what}: stderr must not be empty"));
    parse_json(line, what)
}

/// 取 JSON 对象的顶层键集合。
fn keys_of(value: &serde_json::Value, what: &str) -> BTreeSet<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("{what} must be a JSON object"))
        .keys()
        .cloned()
        .collect()
}

/// `rig --json` 成功分支：`status = success` / `data` 有值 / `error` 为 **null**。
///
/// 断言的是**互斥性**：若实现同时填了 `data` 与 `error`，本测试变红。
#[test]
fn test_rig_json_success_envelope_has_data_and_null_error() {
    let path = fixture("cube.obj");
    let out = run(&["rig", &path.to_string_lossy(), "--json"]);
    assert!(
        out.status.success(),
        "rig --json must exit 0, got {:?}\nstderr: {}",
        out.status.code(),
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "rig --json stdout");
    assert_eq!(body["status"], "success", "success branch status");
    assert!(
        body["error"].is_null(),
        "success branch must carry error = null, got {}",
        body["error"]
    );
    assert!(
        body["data"].is_object(),
        "success branch must carry an object payload, got {}",
        body["data"]
    );

    // payload 必须是**完整流水线产物**（10 键），不是骨架子集。
    let data_keys = keys_of(&body["data"], "rig --json data");
    for key in [
        "skeleton",
        "part_graph",
        "evidence",
        "hypotheses",
        "compiled",
        "validations",
        "confidence",
        "similar_patterns",
        "degraded_modes",
        "warnings",
    ] {
        assert!(
            data_keys.contains(key),
            "rig --json data must expose `{key}`; got {data_keys:?}"
        );
    }
}

/// `rig --json` 错误分支：`status = error` / `data` 为 **null** / `error` 三字段齐备，
/// 且**不 panic、不打栈**（CASE-127 + CASE-129）。
#[test]
fn test_rig_json_error_envelope_has_null_data_and_structured_error() {
    let path = missing_fixture();
    let out = run(&["rig", &path.to_string_lossy(), "--json"]);

    assert_eq!(
        out.status.code(),
        Some(2),
        "error branch must exit 2 (not 0, not panic-signal)"
    );

    let err_text = stderr_of(&out);
    // CASE-129：必须是友好结构化错误，**不得**出现 panic / backtrace。
    assert!(!err_text.contains("panicked"), "must not panic: {err_text}");
    assert!(
        !err_text.contains("stack backtrace"),
        "must not print a backtrace: {err_text}"
    );

    let body = parse_json(&err_text, "rig --json stderr");
    assert_eq!(body["status"], "error", "error branch status");
    assert!(
        body["data"].is_null(),
        "error branch must carry data = null, got {}",
        body["data"]
    );

    let error = &body["error"];
    assert!(error.is_object(), "error branch must carry an error object");
    let code = error["code"].as_str().expect("error.code must be a string");
    // 必须精确到**目录码**，不能只满足"像个码"。
    // （变异 M-CLI-3 把 code 写死成 `UAI-E-0000` 时，只断言前缀的版本照绿 —— 已收紧。）
    assert_eq!(
        code, "UAI-E-4001",
        "missing file must map to the FileNotFound catalog code"
    );
    let message = error["message"]
        .as_str()
        .expect("error.message must be a string");
    assert!(!message.is_empty(), "error.message must not be empty");
    assert_eq!(
        error["stage"].as_str(),
        Some("rig"),
        "error.stage must name the failing stage"
    );
}

/// 两种 `export` 格式**语义必须不同**：skeleton = Universal Rig 子集，json = 完整产物。
///
/// 这是第 7 轮修掉的缺陷（当时两者产出同一份东西），本测试即其回归防线：
/// 若实现退化回"同一份 payload"，顶层键集合比较会立刻变红。
#[test]
fn test_export_skeleton_and_json_have_different_top_level_keys() {
    let path = fixture("cube.obj");
    let arg = path.to_string_lossy();

    let skel_out = run(&["export", &arg, "--format", "skeleton"]);
    assert!(
        skel_out.status.success(),
        "export --format skeleton must exit 0: {}",
        stderr_of(&skel_out)
    );
    let skel = parse_json(&stdout_of(&skel_out), "export skeleton stdout");

    let json_out = run(&["export", &arg, "--format", "json"]);
    assert!(
        json_out.status.success(),
        "export --format json must exit 0: {}",
        stderr_of(&json_out)
    );
    let full = parse_json(&stdout_of(&json_out), "export json stdout");

    let skel_keys = keys_of(&skel, "skeleton export");
    let full_keys = keys_of(&full, "json export");

    // skeleton 必须是 Rig 子集：恰好这 6 个顶层键。
    let expected_skel: BTreeSet<String> = [
        "id",
        "name",
        "joints",
        "bones",
        "unresolved_names",
        "source_rule_refs",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    assert_eq!(
        skel_keys, expected_skel,
        "skeleton export must be exactly the Universal Rig subset"
    );

    // json 必须**严格多于** skeleton，且携带 skeleton 没有的流水线键。
    assert!(
        full_keys.len() > skel_keys.len(),
        "json export must be richer than skeleton export"
    );
    for key in ["hypotheses", "confidence", "part_graph", "validations"] {
        assert!(
            full_keys.contains(key) && !skel_keys.contains(key),
            "`{key}` must exist only in the full json export"
        );
    }

    // 两份 payload 不得相同。
    assert_ne!(
        skel, full,
        "the two export formats must not produce the same payload"
    );

    // 交叉一致性：json 里的 skeleton 字段应与 skeleton 导出**内容一致**。
    assert_eq!(
        full["skeleton"], skel,
        "json export's skeleton field must match the skeleton export"
    );
}

/// 非法 `--format` 必须被拒绝（退出码 2 + 结构化错误 + 友好提示）。
///
/// 注：`fbx` 自 B-24 起**已是合法格式**，故此处改用仍不支持的 `gltf`；
/// 同时钉住提示语必须列出**全部**受支持格式（新增格式若忘了同步提示语，本测试变红）。
#[test]
fn test_export_rejects_unsupported_format() {
    let path = fixture("cube.obj");
    let out = run(&["export", &path.to_string_lossy(), "--format", "gltf"]);

    assert_eq!(out.status.code(), Some(2), "unsupported format must exit 2");
    let err_text = stderr_of(&out);
    assert!(!err_text.contains("panicked"), "must not panic: {err_text}");
    assert!(
        err_text.contains("unsupported format"),
        "must print a friendly hint: {err_text}"
    );
    for supported in ["skeleton", "json", "fbx"] {
        assert!(
            err_text.contains(supported),
            "hint must list supported format `{supported}`: {err_text}"
        );
    }

    let body = parse_last_json_line(&err_text, "unsupported-format stderr");
    assert_eq!(body["status"], "error");
    assert!(body["data"].is_null());
    assert_eq!(body["error"]["code"], "UAI-E-5002");
    assert_eq!(body["error"]["stage"], "export");
}

/// `--out` 写出的文件内容必须与 stdout 形态**完全一致**。
#[test]
fn test_export_out_file_matches_stdout_payload() {
    let path = fixture("cube.obj");
    let arg = path.to_string_lossy();

    let stdout_out = run(&["export", &arg, "--format", "skeleton"]);
    assert!(stdout_out.status.success());
    let from_stdout = stdout_of(&stdout_out);

    let dir = std::env::temp_dir().join("uai-cli-export-out-test");
    std::fs::create_dir_all(&dir).expect("temp dir must be creatable");
    let target = dir.join("skeleton.json");

    let file_out = run(&[
        "export",
        &arg,
        "--format",
        "skeleton",
        "--out",
        &target.to_string_lossy(),
    ]);
    assert!(
        file_out.status.success(),
        "export --out must exit 0: {}",
        stderr_of(&file_out)
    );

    let from_file =
        std::fs::read_to_string(&target).expect("--out must have written the target file");
    // stdout 走 `println!` 会补一个尾换行，文件写入不会 —— 载荷本身必须逐字节一致。
    assert_eq!(
        from_file.trim_end(),
        from_stdout.trim_end(),
        "--out payload must equal stdout payload"
    );

    // 清理（失败不影响断言结论）。
    let _ = std::fs::remove_file(&target);
    let _ = std::fs::remove_dir(&dir);
}

/// 人类可读报告必须**如实**标出两条降级（无 Provider ⇒ LLM 降级 + 物理跳过）。
///
/// 若实现把降级标志吞掉，本测试变红 —— 降级不得伪装成正常结果。
#[test]
fn test_rig_human_report_flags_both_degradations() {
    let path = fixture("cube.obj");
    let out = run(&["rig", &path.to_string_lossy()]);
    assert!(out.status.success(), "rig must exit 0: {}", stderr_of(&out));

    let text = stdout_of(&out);
    assert!(
        text.contains("degraded:"),
        "report must surface degraded modes: {text}"
    );
    assert!(
        text.contains("llm_degraded") || text.contains("LlmDegraded"),
        "no LLM provider ⇒ must flag LLM degradation: {text}"
    );
    assert!(
        text.contains("physics_skipped") || text.contains("PhysicsSkipped"),
        "no physics provider ⇒ must flag physics skip: {text}"
    );
    // 骨架必须真的有内容（不是空壳）。
    assert!(
        text.contains("joints:"),
        "report must print joint count: {text}"
    );
}

/// 确定性：相同输入两次 `rig --json` 输出**字节级一致**（CASE-018 的 CLI 侧证据）。
#[test]
fn test_rig_json_is_byte_identical_across_runs() {
    let path = fixture("cube.obj");
    let arg = path.to_string_lossy();

    let a = run(&["rig", &arg, "--json"]);
    let b = run(&["rig", &arg, "--json"]);
    assert!(a.status.success() && b.status.success());
    assert_eq!(
        stdout_of(&a),
        stdout_of(&b),
        "rig --json must be deterministic across runs"
    );
}

/// 在指定工作目录运行 CLI（FBX 缺省输出落在 CWD，故必须可控）。
fn run_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("uai-cli binary must be executable")
}

/// `--format fbx` 未给 `--out` 时必须产出**本地文件 `skeleton.fbx`**（CASE-125）。
///
/// 断言的是「文件真的落在 CWD 且是 FBX 文本」，而不是「命令跑通了」。
#[test]
fn test_export_fbx_writes_default_skeleton_fbx_in_cwd() {
    let path = fixture("cube.obj");
    let dir = std::env::temp_dir().join("uai-cli-fbx-default-out");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir must be creatable");

    let out = run_in(
        &dir,
        &["export", &path.to_string_lossy(), "--format", "fbx"],
    );
    assert!(
        out.status.success(),
        "export --format fbx must exit 0: {}",
        stderr_of(&out)
    );

    let target = dir.join("skeleton.fbx");
    assert!(
        target.exists(),
        "CASE-125 expects a local skeleton.fbx; got stdout: {}",
        stdout_of(&out)
    );
    let text = std::fs::read_to_string(&target).expect("skeleton.fbx must be readable");
    for section in [
        "FBXHeaderExtension:",
        "GlobalSettings:",
        "Documents:",
        "Definitions:",
        "Objects:",
        "Connections:",
    ] {
        assert!(text.contains(section), "fbx must contain {section}");
    }
    assert!(text.contains("FBXVersion: 7400"), "must declare FBX 7.4");
    assert!(
        stdout_of(&out).contains("exported fbx"),
        "stdout must report the written file: {}",
        stdout_of(&out)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// FBX 载荷必须**不是** JSON，且必须携带关节模型与父子连接。
///
/// 防止「三种格式其实产出同一份东西」这一退化（第 7 轮修过的同族缺陷）。
#[test]
fn test_export_fbx_payload_is_fbx_not_json_and_carries_joints() {
    let path = fixture("cube.obj");
    let dir = std::env::temp_dir().join("uai-cli-fbx-payload");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir must be creatable");
    let target = dir.join("out.fbx");

    let out = run_in(
        &dir,
        &[
            "export",
            &path.to_string_lossy(),
            "--format",
            "fbx",
            "--out",
            &target.to_string_lossy(),
        ],
    );
    assert!(
        out.status.success(),
        "export --format fbx --out must exit 0: {}",
        stderr_of(&out)
    );

    let text = std::fs::read_to_string(&target).expect("out.fbx must be readable");
    assert!(
        !text.trim_start().starts_with('{'),
        "fbx payload must not be JSON"
    );
    assert!(
        text.contains("\"LimbNode\""),
        "fbx must carry joint models: {text}"
    );
    assert!(
        text.contains("C: \"OO\""),
        "fbx must carry parent/child connections: {text}"
    );
    assert!(
        text.contains("UAIJointKind"),
        "fbx must carry the derived joint kind property"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// FBX 导出必须**确定**：两次导出逐字节一致（无时间戳 / 无随机 ID）。
#[test]
fn test_export_fbx_is_byte_identical_across_runs() {
    let path = fixture("cube.obj");
    let dir = std::env::temp_dir().join("uai-cli-fbx-determinism");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir must be creatable");
    let a_target = dir.join("a.fbx");
    let b_target = dir.join("b.fbx");

    for target in [&a_target, &b_target] {
        let out = run_in(
            &dir,
            &[
                "export",
                &path.to_string_lossy(),
                "--format",
                "fbx",
                "--out",
                &target.to_string_lossy(),
            ],
        );
        assert!(
            out.status.success(),
            "export must exit 0: {}",
            stderr_of(&out)
        );
    }

    let a = std::fs::read(&a_target).expect("a.fbx must be readable");
    let b = std::fs::read(&b_target).expect("b.fbx must be readable");
    assert_eq!(a, b, "fbx export must be byte-identical across runs");

    let _ = std::fs::remove_dir_all(&dir);
}
