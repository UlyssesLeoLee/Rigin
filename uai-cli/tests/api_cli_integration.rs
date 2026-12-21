//! # CLI MOD-013 子命令端到端测试（CASE-121~124 / 126 / 128 / 129）
//!
//! 覆盖 `submit` / `status` / `correct` / `batch-submit` 四条子命令的**跨进程**行为。
//!
//! 关键点：`submit` 与 `status` 是**两次独立进程调用**，因此这些测试同时验证了
//! run 存储的**落盘与重开**（域层已有 `test_store_round_trips_through_disk`，
//! 这里验证 CLI 层的真实进程边界）。
//!
//! ## 依赖说明
//!
//! 只用 `std::process::Command` ＋ `env!("CARGO_BIN_EXE_uai-cli")`（Cargo 内建），
//! `serde_json` 已是本包既有依赖 —— **未引入任何新外部 crate**。

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// 被测二进制（编译期注入，**不依赖 CWD / PATH**）
const BIN: &str = env!("CARGO_BIN_EXE_uai-cli");

/// 仓库根 `tests/fixtures/` 下的资产（**不依赖当前工作目录**）
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// 每个测试用**独立且确定**的存储目录（并行安全，无随机数）
fn store_for(test_name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join("uai-cli-api-tests")
        .join(test_name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// 运行 CLI
fn run(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .output()
        .expect("uai-cli binary must be executable")
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout must be valid UTF-8")
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("stderr must be valid UTF-8")
}

fn parse_json(text: &str, what: &str) -> serde_json::Value {
    serde_json::from_str(text)
        .unwrap_or_else(|e| panic!("{what} must be valid JSON: {e}\n---\n{text}"))
}

/// 取 stderr 最后一个非空行并解析为 JSON（错误分支可能先打友好提示行）
fn parse_last_json_line(text: &str, what: &str) -> serde_json::Value {
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_else(|| panic!("{what}: stderr must not be empty"));
    parse_json(line, what)
}

fn cube() -> String {
    fixture("cube.obj").display().to_string()
}

/// 提交一次并返回 `run_id`
fn submit_cube(store: &Path, json: bool) -> String {
    let cube_s = cube();
    let store_s = store.display().to_string();
    let mut args: Vec<&str> = vec!["submit", cube_s.as_str(), "--store", store_s.as_str()];
    if json {
        args.push("--json");
    }
    let out = run(&args);
    assert!(
        out.status.success(),
        "submit must exit 0: {}",
        stderr_of(&out)
    );
    let body = parse_json(&stdout_of(&out), "submit --json stdout");
    body["data"]["run_id"]
        .as_str()
        .expect("submit must return data.run_id")
        .to_string()
}

// ---------------------------------------------------------------------------
// CASE-121 submit
// ---------------------------------------------------------------------------

/// CASE-121：`submit --json` ⇒ 三段式信封 ＋ `data.run_id` ＋ `data.status = accepted`。
#[test]
fn test_case_121_submit_json_returns_run_id_and_accepted() {
    let store = store_for("case121");
    let out = run(&[
        "submit",
        &cube(),
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "submit must exit 0: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "submit --json stdout");
    assert_eq!(body["status"], "success");
    assert!(body["error"].is_null(), "success branch error must be null");
    assert_eq!(
        body["data"]["status"], "accepted",
        "CASE-121 expects status = Accepted"
    );
    let run_id = body["data"]["run_id"]
        .as_str()
        .expect("run_id must be a string");
    assert!(!run_id.is_empty(), "run_id must not be empty");
    // run_id 必须是 UUID 形状（8-4-4-4-12）
    let parts: Vec<&str> = run_id.split('-').collect();
    assert_eq!(
        parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
        vec![8, 4, 4, 4, 12],
        "run_id must be UUID-shaped, got {run_id}"
    );
}

/// CASE-129：文件不存在 ⇒ **友好**错误（非 panic / 非栈），退出码 2。
#[test]
fn test_case_129_submit_missing_file_gives_friendly_error() {
    let store = store_for("case129_friendly");
    let missing = fixture("definitely_absent_for_submit.obj")
        .display()
        .to_string();
    let out = run(&["submit", &missing, "--store", &store.display().to_string()]);

    assert_eq!(out.status.code(), Some(2), "must exit 2");
    let err = stderr_of(&out);
    assert!(!err.contains("panicked"), "must not panic: {err}");
    assert!(
        !err.contains("stack backtrace"),
        "must not print a stack: {err}"
    );
    assert!(
        err.starts_with("Error: "),
        "non-json mode must print a friendly `Error: ...` line, got: {err}"
    );
    assert!(
        err.to_lowercase().contains("file not found"),
        "must say the file was not found: {err}"
    );
}

/// `--json` 模式 ⇒ stderr 是**纯**结构化信封（不混入散文），码为 `UAI-E-4001`。
#[test]
fn test_submit_missing_file_json_gives_structured_error() {
    let store = store_for("case129_json");
    let missing = fixture("definitely_absent_for_submit.obj")
        .display()
        .to_string();
    let out = run(&[
        "submit",
        &missing,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2));
    let err = stderr_of(&out);
    assert!(!err.contains("panicked"), "must not panic: {err}");
    // `--json` 必须只有 JSON（机器可读）—— 因此整段 stderr 必须可解析
    let body = parse_json(err.trim(), "submit --json stderr");
    assert_eq!(body["status"], "error");
    assert!(body["data"].is_null());
    assert_eq!(body["error"]["code"], "UAI-E-4001");
    assert_eq!(body["error"]["stage"], "submit");
}

/// CASE-126：不支持的 `asset_type` ⇒ 字段级拒绝，**不创建 run**。
#[test]
fn test_case_126_submit_rejects_unsupported_asset_type() {
    let store = store_for("case126_type");
    let out = run(&[
        "submit",
        &cube(),
        "--type",
        "skeletal_mesh",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2));
    let body = parse_last_json_line(&stderr_of(&out), "unsupported type stderr");
    assert_eq!(body["error"]["code"], "UAI-E-1021");
    assert_eq!(body["error"]["field"], "asset_type");
    // 存储目录不得被创建（请求未进入内部模块）
    assert!(
        !store.join("runs.json").exists(),
        "a schema-invalid request must not create a run store"
    );
}

// ---------------------------------------------------------------------------
// CASE-122 status
// ---------------------------------------------------------------------------

/// CASE-122：`status --json` 必须返回规格列出的全部字段。
///
/// 同时验证**跨进程**语义：`submit` 与 `status` 是两次独立进程调用。
#[test]
fn test_case_122_status_json_returns_all_spec_fields() {
    let store = store_for("case122");
    let run_id = submit_cube(&store, true);

    let out = run(&[
        "status",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "status must exit 0: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "status --json stdout");
    assert_eq!(body["status"], "success");
    let data = &body["data"];
    assert_eq!(data["run_id"], run_id.as_str());
    for key in [
        "status",
        "structural_part_graph",
        "hypotheses",
        "validation_reports",
        "confidence_data",
        "degraded_mode_flags",
    ] {
        assert!(
            !data[key].is_null(),
            "CASE-122 requires `{key}` to be present and non-null"
        );
    }
    // 无 Provider ⇒ 降级必须如实标出
    let flags = data["degraded_mode_flags"]
        .as_array()
        .expect("degraded_mode_flags must be an array");
    assert!(
        flags.iter().any(|f| f == "LlmDegraded"),
        "must flag LlmDegraded, got {flags:?}"
    );
}

/// 未知 `run_id` ⇒ `UAI-E-1021` ＋ `field = run_id`。
#[test]
fn test_status_unknown_run_id_is_rejected() {
    let store = store_for("status_unknown");
    let out = run(&[
        "status",
        "no-such-run",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2));
    let body = parse_last_json_line(&stderr_of(&out), "unknown run stderr");
    assert_eq!(body["error"]["code"], "UAI-E-1021");
    assert_eq!(body["error"]["field"], "run_id");
}

// ---------------------------------------------------------------------------
// CASE-123 correct
// ---------------------------------------------------------------------------

/// CASE-123：`correct --json` ⇒ `data.correction_id` ＋ `data.accepted`。
#[test]
fn test_case_123_correct_json_returns_correction_id() {
    let store = store_for("case123");
    let run_id = submit_cube(&store, true);

    // 先查出假设 ID
    let status_out = run(&[
        "status",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(status_out.status.success());
    let status_body = parse_json(&stdout_of(&status_out), "status stdout");
    let hypothesis_id = status_body["data"]["hypotheses"][0]["id"]
        .as_str()
        .expect("must expose a hypothesis id")
        .to_string();

    let out = run(&[
        "correct",
        &hypothesis_id,
        "--value",
        "REVOLUTE axis=(0,0,1)",
        "--reason-tag",
        "wrong_axis",
        "--reason-text",
        "axis was inverted",
        "--by",
        "artist@example.com",
        "--now",
        "1700000000",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "correct must exit 0: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "correct --json stdout");
    assert_eq!(body["status"], "success");
    let correction_id = body["data"]["correction_id"]
        .as_str()
        .expect("correction_id must be a string");
    assert!(
        correction_id.starts_with("cor_"),
        "correction_id must be prefixed, got {correction_id}"
    );
    assert_eq!(body["data"]["accepted"], true, "accepted must be echoed");
}

/// 未知 `hypothesis_id` ⇒ `UAI-E-1021` ＋ `field = hypothesis_id`。
#[test]
fn test_correct_unknown_hypothesis_is_rejected() {
    let store = store_for("correct_unknown");
    submit_cube(&store, true);

    let out = run(&[
        "correct",
        "no-such-hypothesis",
        "--value",
        "v",
        "--reason-tag",
        "t",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2));
    let body = parse_last_json_line(&stderr_of(&out), "unknown hypothesis stderr");
    assert_eq!(body["error"]["code"], "UAI-E-1021");
    assert_eq!(body["error"]["field"], "hypothesis_id");
}

/// `accepted` 但无有效 reason tag ⇒ `UAI-E-7001`（experience 录入口径）。
#[test]
fn test_correct_accepted_without_reason_tag_is_rejected() {
    let store = store_for("correct_no_tag");
    let run_id = submit_cube(&store, true);
    let status_out = run(&[
        "status",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    let status_body = parse_json(&stdout_of(&status_out), "status stdout");
    let hypothesis_id = status_body["data"]["hypotheses"][0]["id"]
        .as_str()
        .expect("hypothesis id")
        .to_string();

    let out = run(&[
        "correct",
        &hypothesis_id,
        "--value",
        "v",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2));
    let body = parse_last_json_line(&stderr_of(&out), "no-tag stderr");
    assert_eq!(
        body["error"]["code"], "UAI-E-7001",
        "accepted correction without a usable tag must be rejected by experience"
    );
}

// ---------------------------------------------------------------------------
// CASE-124 batch-submit
// ---------------------------------------------------------------------------

/// CASE-124：`batch-submit` 必须为每个 `.obj` 产出恰好一条结果，且顺序确定。
#[test]
fn test_case_124_batch_submit_yields_one_result_per_obj() {
    let store = store_for("case124");
    let dir = std::env::temp_dir()
        .join("uai-cli-api-tests")
        .join("case124-assets");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp asset dir must be creatable");
    // 两个合法资产 + 一个非 .obj（必须被忽略）
    std::fs::copy(fixture("cube.obj"), dir.join("a.obj")).expect("copy a.obj");
    std::fs::copy(fixture("cube.obj"), dir.join("b.obj")).expect("copy b.obj");
    std::fs::write(dir.join("notes.txt"), b"ignored").expect("write notes.txt");

    let out = run(&[
        "batch-submit",
        &dir.display().to_string(),
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "batch-submit must exit 0 when every asset is accepted: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "batch-submit --json stdout");
    assert_eq!(body["status"], "success");
    let items = body["data"]
        .as_array()
        .expect("batch data must be an array");
    assert_eq!(items.len(), 2, "only .obj assets must be submitted");
    for item in items {
        assert_eq!(item["ok"], true, "every valid asset must be accepted");
        assert!(
            item["run_id"].as_str().is_some_and(|s| !s.is_empty()),
            "each accepted asset must carry a run_id"
        );
    }
    // 顺序必须确定（按路径排序）
    let paths: Vec<&str> = items
        .iter()
        .map(|i| i["path"].as_str().unwrap_or_default())
        .collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted, "batch order must be deterministic (sorted)");

    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 跨进程持久化
// ---------------------------------------------------------------------------

/// 两次独立进程：先 `submit`，再 `status` —— run 必须从磁盘恢复。
#[test]
fn test_run_survives_across_separate_processes() {
    let store = store_for("cross_process");
    let run_id = submit_cube(&store, true);

    // 另一次进程调用
    let out = run(&[
        "status",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "status in a separate process must find the run: {}",
        stderr_of(&out)
    );
    let body = parse_json(&stdout_of(&out), "status stdout");
    assert_eq!(body["data"]["run_id"], run_id.as_str());
    assert_eq!(
        body["data"]["status"], "completed",
        "a successful submit must leave the run in the completed state"
    );
}

// ---------------------------------------------------------------------------
// WBS-13 / UAI-DD-IF-004 / IT-CASE-063 & 064：`result` 子命令
// ---------------------------------------------------------------------------

/// IT-CASE-063/064：`result --json` 必须暴露 `processing_run.stage_timeline`，
/// 阶段覆盖模块 1-10，且既有六个数据键仍非 null。
#[test]
fn test_result_json_exposes_complete_stage_timeline() {
    let store = store_for("result_timeline");
    let run_id = submit_cube(&store, true);

    let out = run(&[
        "result",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "result must exit 0: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "result --json stdout");
    assert_eq!(body["status"], "success");
    assert!(body["error"].is_null());
    let data = &body["data"];
    assert_eq!(data["run_id"], run_id.as_str());

    // 六个既有键（CASE-122 契约）在 result 上同样必须非 null
    for key in [
        "status",
        "structural_part_graph",
        "hypotheses",
        "validation_reports",
        "confidence_data",
        "degraded_mode_flags",
    ] {
        assert!(
            !data[key].is_null(),
            "result must expose `{key}` as non-null"
        );
    }

    // processing_run.stage_timeline：阶段 1-10 全部记录
    let timeline = data["processing_run"]["stage_timeline"]
        .as_array()
        .expect("processing_run.stage_timeline must be an array");
    let ids: Vec<u64> = timeline
        .iter()
        .map(|s| s["stage_id"].as_u64().expect("stage_id must be a number"))
        .collect();
    assert_eq!(
        ids,
        (1..=10).collect::<Vec<u64>>(),
        "stage_timeline must cover modules 1-10 in order, got {ids:?}"
    );
    for stage in timeline {
        assert!(
            stage["status"].is_string(),
            "each stage must carry a status string: {stage}"
        );
    }
    // 无 Provider ⇒ 降级标志与阶段 9 跳过状态必须如实反映
    assert!(
        data["processing_run"]["degraded_mode_flags"]
            .as_array()
            .is_some_and(|f| f.iter().any(|x| x == "LlmDegraded")),
        "degraded flags must be mirrored into processing_run"
    );
}

/// 未知 `run_id` 走 `result`：退出码 2、`UAI-E-1021` 且 `stage = result`。
#[test]
fn test_result_unknown_run_id_is_rejected() {
    let store = store_for("result_unknown");
    let out = run(&[
        "result",
        "no-such-run",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);

    assert_eq!(out.status.code(), Some(2), "must exit 2");
    let body = parse_last_json_line(&stderr_of(&out), "result unknown run stderr");
    assert_eq!(body["error"]["code"], "UAI-E-1021");
    assert_eq!(body["error"]["field"], "run_id");
    assert_eq!(body["error"]["stage"], "result");
}

/// 人类可读模式：`result` 必须打印阶段数量行（1-10）。
#[test]
fn test_result_human_output_reports_stage_count() {
    let store = store_for("result_human");
    let run_id = submit_cube(&store, true);
    let out = run(&["result", &run_id, "--store", &store.display().to_string()]);
    assert!(
        out.status.success(),
        "result must exit 0: {}",
        stderr_of(&out)
    );
    let text = stdout_of(&out);
    assert!(
        text.contains("stages:") && text.contains("10"),
        "human result must report the 10 recorded stages: {text}"
    );
}

/// 人类可读模式必须打印 `run_id` 与受理状态。
#[test]
fn test_submit_human_output_shows_run_id_and_status() {
    let store = store_for("submit_human");
    let out = run(&["submit", &cube(), "--store", &store.display().to_string()]);
    assert!(
        out.status.success(),
        "submit must exit 0: {}",
        stderr_of(&out)
    );
    let text = stdout_of(&out);
    assert!(text.contains("run_id:"), "must print run_id: {text}");
    assert!(text.contains("accepted"), "must print status: {text}");
}
