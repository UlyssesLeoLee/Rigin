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

/// CASE-121 补强：**请求侧**字段必须被钉住（`UAI-UT-CASE-121` 期望输出：
/// 「请求字段: `asset_content_ref`, `asset_type=StaticMesh`」）。
///
/// 只断言响应是不够的 —— 把 `--type` 的缺省值改成别的、或者把
/// `asset_content_ref` 传错，**响应仍然是成功**，旧断言照绿。
/// 这里读回落盘的 run 记录（请求字段的持久化镜像）把它钉住。
#[test]
fn test_case_121_request_side_fields_are_persisted() {
    let store = store_for("case121_request_fields");
    let cube_path = cube();
    let out = run(&[
        "submit",
        &cube_path,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "submit must exit 0: {}",
        stderr_of(&out)
    );

    let runs_file = store.join("runs.json");
    let raw = std::fs::read_to_string(&runs_file)
        .unwrap_or_else(|e| panic!("runs.json must exist after submit: {e}"));
    let stored = parse_json(&raw, "runs.json");
    let runs = stored["runs"].as_array().expect("runs must be an array");
    assert_eq!(runs.len(), 1, "exactly one run must be persisted");

    // 请求字段 1：资产类型。CLI 未显式给 `--type` ⇒ 缺省必须是 `static_mesh`
    // （MVP 唯一支持的类型，`AssetType::parse` 只认 `static_mesh` / `static-mesh`）。
    assert_eq!(
        runs[0]["asset_type"], "static_mesh",
        "CASE-121: the default asset type must be persisted as `static_mesh`"
    );
    // 请求字段 2：资产内容引用 —— 必须等于实际提交的路径。
    assert_eq!(
        runs[0]["asset_content_ref"],
        cube_path.as_str(),
        "CASE-121: the persisted asset_content_ref must equal the submitted path"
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

/// CASE-122 补强：六字段的**形状**必须被钉住，而不只是「非 null」。
///
/// 「非 null」是**弱断言** —— 空数组 `[]` 同样满足「非 null」，
/// 而 `hypotheses: []` 意为「什么都没产出」，与「产出摘要」不是一回事。
/// 这里逐项断言 `UAI-UT-CASE-122` 要求的「hypotheses 摘要」等字段的形状。
#[test]
fn test_case_122_field_shapes_are_asserted_not_just_non_null() {
    let store = store_for("case122_shapes");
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
    let data = &body["data"];

    // hypotheses：必须是**非空**数组，且每项是完整摘要
    let hypotheses = data["hypotheses"]
        .as_array()
        .expect("hypotheses must be an array");
    assert!(
        !hypotheses.is_empty(),
        "CASE-122: hypotheses must not be an empty array (non-null is not enough)"
    );
    let mut primaries = 0usize;
    for h in hypotheses {
        assert!(
            h["id"].as_str().is_some_and(|s| !s.is_empty()),
            "each hypothesis needs a non-empty id: {h}"
        );
        let origin = h["origin"].as_str().expect("origin must be a string");
        assert!(
            matches!(origin, "Llm" | "RuleFallback"),
            "origin must be a known enum value, got {origin}"
        );
        let conf = h["confidence"]
            .as_f64()
            .expect("confidence must be a number");
        assert!(
            (0.0..=1.0).contains(&conf),
            "hypothesis confidence must be within [0,1], got {conf}"
        );
        assert!(
            h["is_primary"].is_boolean(),
            "is_primary must be a bool: {h}"
        );
        if h["is_primary"] == true {
            primaries += 1;
            assert!(
                h["rank"].is_u64(),
                "the primary hypothesis must carry a numeric rank: {h}"
            );
        }
    }
    assert_eq!(
        primaries, 1,
        "exactly one hypothesis must be marked primary"
    );

    // validation_reports：必须是**非空**数组，且每项字段齐全
    let reports = data["validation_reports"]
        .as_array()
        .expect("validation_reports must be an array");
    assert!(
        !reports.is_empty(),
        "CASE-122: validation_reports must not be an empty array"
    );
    for r in reports {
        assert!(
            r["hypothesis_id"].as_str().is_some_and(|s| !s.is_empty()),
            "each report needs a non-empty hypothesis_id: {r}"
        );
        assert!(
            r["validation_skipped"].is_boolean(),
            "validation_skipped must be a bool: {r}"
        );
        assert!(r["metrics"].is_object(), "metrics must be an object: {r}");
        assert!(
            r["provider"].as_str().is_some(),
            "provider must be a string: {r}"
        );
    }

    // confidence_data：必须是对象，且各分量齐全
    let cd = &data["confidence_data"];
    assert!(cd.is_object(), "confidence_data must be an object: {cd}");
    let conf = cd["confidence"]
        .as_f64()
        .expect("confidence_data.confidence must be a number");
    assert!(
        (0.0..=1.0).contains(&conf),
        "confidence_data.confidence must be within [0,1], got {conf}"
    );
    assert!(
        cd["positive_evidence"].is_array(),
        "positive_evidence must be an array: {cd}"
    );
    assert!(
        cd["negative_evidence"].is_array(),
        "negative_evidence must be an array: {cd}"
    );
    assert!(
        cd["reason"].as_str().is_some_and(|s| !s.is_empty()),
        "confidence_data.reason must be a non-empty string: {cd}"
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

/// CASE-124 补强（规模）：`UAI-UT-CASE-124` 的前置条件是「含 **10** 个 `.obj`」，
/// 期望输出是「**10 个 `run_id`**；不阻塞」。
///
/// 旧实现只被 2 个资产覆盖过 —— 规模口径从未被验证。
/// 这里断言 10 条结果、**10 个互不相同**的 `run_id`（防「所有项复用同一个 `run_id`」）、
/// 以及顺序确定。
#[test]
fn test_case_124_batch_submit_yields_ten_distinct_run_ids() {
    let store = store_for("case124_ten");
    let dir = std::env::temp_dir()
        .join("uai-cli-api-tests")
        .join("case124-ten-assets");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp asset dir must be creatable");
    for i in 1..=10 {
        std::fs::copy(fixture("cube.obj"), dir.join(format!("a{i:02}.obj"))).expect("copy asset");
    }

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
    let items = body["data"]
        .as_array()
        .expect("batch data must be an array");
    assert_eq!(
        items.len(),
        10,
        "CASE-124: the batch must carry one result per submitted asset"
    );

    // 10 个 run_id，全部非空且**互不相同**
    let mut run_ids: Vec<&str> = Vec::with_capacity(items.len());
    for item in items {
        assert_eq!(item["ok"], true, "every valid asset must be accepted");
        let run_id = item["run_id"]
            .as_str()
            .expect("each accepted asset must carry a run_id");
        assert!(!run_id.is_empty(), "run_id must not be empty");
        run_ids.push(run_id);
    }
    let mut unique = run_ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(
        unique.len(),
        10,
        "CASE-124: each of the 10 assets must get its own run_id, got {run_ids:?}"
    );

    // 顺序确定（按路径排序）
    let paths: Vec<&str> = items
        .iter()
        .map(|i| i["path"].as_str().unwrap_or_default())
        .collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted, "batch order must be deterministic (sorted)");

    let _ = std::fs::remove_dir_all(&dir);
}

/// CASE-124 补强（不阻塞）：一个**内容损坏**的资产不得拖垮整批。
///
/// 口径说明：域层把「资产内容不满足受理条件」记为 `Rejected`（请求**已受理**、
/// 产出被拒绝），与「请求本身失败」（`ok = false` ＋ `error`）是**两件事**。
/// 本测试钉住这个区分：损坏项必须被明确标成 `rejected`（不得冒充 accepted），
/// 而其余 10 项必须各自照常拿到 `accepted` ＋ `run_id` —— 即**不阻塞**。
#[test]
fn test_case_124_batch_submit_does_not_block_others_on_rejected_asset() {
    let store = store_for("case124_rejected");
    let dir = std::env::temp_dir()
        .join("uai-cli-api-tests")
        .join("case124-rejected-assets");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp asset dir must be creatable");
    for i in 1..=10 {
        std::fs::copy(fixture("cube.obj"), dir.join(format!("a{i:02}.obj"))).expect("copy asset");
    }
    // 扩展名合法但内容不是 OBJ ⇒ 解析失败 ⇒ 资产被拒绝
    std::fs::write(dir.join("z_broken.obj"), b"this is not an obj file\n")
        .expect("write broken asset");

    let out = run(&[
        "batch-submit",
        &dir.display().to_string(),
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "a rejected asset must not turn the whole batch into a request failure: {}",
        stderr_of(&out)
    );

    let body = parse_json(&stdout_of(&out), "batch-submit --json stdout");
    let items = body["data"]
        .as_array()
        .expect("batch data must be an array");
    assert_eq!(
        items.len(),
        11,
        "every .obj must produce exactly one result, including the broken one"
    );

    let broken = items
        .iter()
        .find(|i| {
            i["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("z_broken.obj"))
        })
        .expect("the broken asset must appear in the result list");
    assert_eq!(
        broken["status"], "rejected",
        "a broken asset must be reported as rejected, not as accepted"
    );

    // 其余 10 项必须全部照常完成 —— 损坏项**不阻塞**它们
    let accepted: Vec<&serde_json::Value> =
        items.iter().filter(|i| i["status"] == "accepted").collect();
    assert_eq!(
        accepted.len(),
        10,
        "the rejected asset must not block the other 10 assets"
    );
    for item in accepted {
        assert_eq!(item["ok"], true, "every valid asset must be accepted");
        assert!(
            item["run_id"].as_str().is_some_and(|s| !s.is_empty()),
            "each accepted asset must carry a run_id"
        );
    }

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

// ---------------------------------------------------------------------------
// corrections —— IF-003 查询侧（`AC-05` 的 CLI 入口）
// ---------------------------------------------------------------------------

/// 提交一次并取回首个假设 ID（`correct` 的目标标识）
fn first_hypothesis_id(store: &Path) -> String {
    let run_id = submit_cube(store, true);
    let status_out = run(&[
        "status",
        &run_id,
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert!(
        status_out.status.success(),
        "status must exit 0: {}",
        stderr_of(&status_out)
    );
    let status_body = parse_json(&stdout_of(&status_out), "status stdout");
    status_body["data"]["hypotheses"][0]["id"]
        .as_str()
        .expect("must expose a hypothesis id")
        .to_string()
}

/// 提交一条修正并回显 `correction_id`
///
/// `rejected` 决定该记录是失败案例（`accepted = false`）；
/// 成功案例**必须**带至少一个非空原因标签（experience 录入口径）。
fn correct_once(store: &Path, hypothesis_id: &str, rejected: bool, tag: &str) -> String {
    let store_s = store.display().to_string();
    let mut args: Vec<&str> = vec![
        "correct",
        hypothesis_id,
        "--value",
        "REVOLUTE axis=(0,0,1)",
        "--reason-tag",
        tag,
        "--by",
        "artist@example.com",
        "--now",
        "1700000000",
        "--store",
        store_s.as_str(),
    ];
    if rejected {
        args.push("--rejected");
    }
    args.push("--json");
    let out = run(&args);
    assert!(
        out.status.success(),
        "correct must exit 0: {}",
        stderr_of(&out)
    );
    parse_json(&stdout_of(&out), "correct --json stdout")["data"]["correction_id"]
        .as_str()
        .expect("correction_id must be a string")
        .to_string()
}

/// 执行 `corrections --json` 并返回 `data`
fn corrections_data(store: &Path, extra: &[&str]) -> serde_json::Value {
    let store_s = store.display().to_string();
    let mut args: Vec<&str> = vec!["corrections", "--store", store_s.as_str(), "--json"];
    args.extend_from_slice(extra);
    let out = run(&args);
    assert!(
        out.status.success(),
        "corrections must exit 0: {}",
        stderr_of(&out)
    );
    let body = parse_json(&stdout_of(&out), "corrections --json stdout");
    assert_eq!(body["status"], "success");
    body["data"].clone()
}

/// `corrections --json` 必须列出已落盘的修正记录（**跨进程**读取）。
#[test]
fn test_corrections_json_lists_records() {
    let store = store_for("corrections_list");
    let hypothesis_id = first_hypothesis_id(&store);
    let correction_id = correct_once(&store, &hypothesis_id, false, "wrong_axis");

    let data = corrections_data(&store, &[]);
    assert_eq!(data["total"], 1);
    assert_eq!(data["store_total"], 1);
    let record = &data["records"][0];
    assert_eq!(record["target_id"], hypothesis_id.as_str());
    assert_eq!(record["target_kind"], "JointCandidate");
    assert_eq!(record["accepted"], true);
    assert_eq!(record["corrected_value"], "REVOLUTE axis=(0,0,1)");
    assert_eq!(record["reason_tags"][0], "wrong_axis");
    // 脱敏：邮箱形态的提交者标识不得明文落库（CASE-106）
    let by = record["corrected_by"].as_str().unwrap_or_default();
    assert!(!by.contains('@'), "submitted id must be masked, got {by}");
    assert!(
        by.starts_with("user_"),
        "masked id must be prefixed, got {by}"
    );
    // 条件签名由存储重算 ⇒ 含目标标识与原因标签
    let signature = record["condition_signature"].as_str().unwrap_or_default();
    assert!(
        signature.contains(&hypothesis_id),
        "signature must carry the target id, got {signature}"
    );
    assert!(
        signature.contains("wrong_axis"),
        "signature must carry the reason tag, got {signature}"
    );
    // 记录 id（存储内自增序号）与修正回执的 `cor_*` 标识是**两个口径**
    assert!(
        record["id"].as_u64().is_some(),
        "record id must be a number"
    );
    assert!(correction_id.starts_with("cor_"));
}

/// `--accepted` / `--rejected` 必须按成功/失败案例过滤；
/// `store_total` 恒为**过滤前**的条数。
#[test]
fn test_corrections_filters_by_acceptance() {
    let store = store_for("corrections_filter");
    let hypothesis_id = first_hypothesis_id(&store);
    correct_once(&store, &hypothesis_id, false, "wrong_axis");
    correct_once(&store, &hypothesis_id, true, "too_many_joints");

    let all = corrections_data(&store, &[]);
    assert_eq!(all["total"], 2);
    assert_eq!(all["store_total"], 2);

    let accepted = corrections_data(&store, &["--accepted"]);
    assert_eq!(accepted["total"], 1);
    assert_eq!(
        accepted["store_total"], 2,
        "store_total must not be filtered"
    );
    assert_eq!(accepted["records"][0]["accepted"], true);

    let rejected = corrections_data(&store, &["--rejected"]);
    assert_eq!(rejected["total"], 1);
    assert_eq!(rejected["records"][0]["accepted"], false);
    assert_eq!(rejected["records"][0]["reason_tags"][0], "too_many_joints");
}

/// `--id` / `--target-id` 必须按记录标识与目标标识过滤；
/// 未命中时 `total = 0` 而 `store_total` 不变。
#[test]
fn test_corrections_filters_by_id_and_target() {
    let store = store_for("corrections_by_id");
    let hypothesis_id = first_hypothesis_id(&store);
    correct_once(&store, &hypothesis_id, false, "wrong_axis");

    let by_target = corrections_data(&store, &["--target-id", &hypothesis_id]);
    assert_eq!(by_target["total"], 1);

    let missing = corrections_data(&store, &["--target-id", "no-such-target"]);
    assert_eq!(missing["total"], 0);
    assert_eq!(missing["store_total"], 1);

    let all = corrections_data(&store, &[]);
    let id = all["records"][0]["id"]
        .as_u64()
        .expect("record id must be a number");
    let id_s = id.to_string();
    let by_id = corrections_data(&store, &["--id", &id_s]);
    assert_eq!(by_id["total"], 1);
    assert_eq!(by_id["records"][0]["id"].as_u64(), Some(id));
}

/// 空存储必须返回**空列表**而不是错误。
#[test]
fn test_corrections_on_empty_store_returns_empty_list() {
    let store = store_for("corrections_empty");
    let data = corrections_data(&store, &[]);
    assert_eq!(data["total"], 0);
    assert_eq!(data["store_total"], 0);
    assert_eq!(
        data["records"].as_array().map(std::vec::Vec::len),
        Some(0),
        "records must be an empty array, not null"
    );
}

/// 未知 `--kind` ⇒ `UAI-E-1021` ＋ `field = kind`。
#[test]
fn test_corrections_rejects_unknown_kind() {
    let store = store_for("corrections_bad_kind");
    let out = run(&[
        "corrections",
        "--kind",
        "bogus",
        "--store",
        &store.display().to_string(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let body = parse_last_json_line(&stderr_of(&out), "bad kind stderr");
    assert_eq!(body["error"]["code"], "UAI-E-1021");
    assert_eq!(body["error"]["field"], "kind");
}

/// `--accepted` 与 `--rejected` 互斥（不得同时给出）。
#[test]
fn test_corrections_rejects_conflicting_acceptance_flags() {
    let store = store_for("corrections_conflict");
    let out = run(&[
        "corrections",
        "--accepted",
        "--rejected",
        "--store",
        &store.display().to_string(),
    ]);
    assert!(!out.status.success(), "conflicting flags must fail");
    let stderr = stderr_of(&out);
    assert!(
        stderr.contains("cannot be used with"),
        "clap must report the conflict, got: {stderr}"
    );
}

/// 人类可读模式必须逐条打印记录并给出「命中数 / 存储总数」。
#[test]
fn test_corrections_human_output_lists_records() {
    let store = store_for("corrections_human");
    let hypothesis_id = first_hypothesis_id(&store);
    correct_once(&store, &hypothesis_id, false, "wrong_axis");
    let out = run(&["corrections", "--store", &store.display().to_string()]);
    assert!(
        out.status.success(),
        "corrections must exit 0: {}",
        stderr_of(&out)
    );
    let text = stdout_of(&out);
    assert!(
        text.contains("Corrections: 1 / 1"),
        "must print hit/total, got: {text}"
    );
    assert!(
        text.contains(&hypothesis_id),
        "human output must carry the target id, got: {text}"
    );
}
