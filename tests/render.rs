use std::io::Write;
use std::process::{Command, Stdio};

fn empty_claude_config_dir() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("cc-statusline-empty-claude-config");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(format_lines: &[&str], now: i64, stdin_json: &str) -> String {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env("NO_COLOR", "1")
        .env("NOW", now.to_string())
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .env_remove("CC_VIM_MODE")
        .env_remove("CC_STATUSLINE_COMPACT_WINDOW")
        .env_remove("CLAUDE_CODE_AUTO_COMPACT_WINDOW")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for f in format_lines {
        cmd.arg(f);
    }
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_json.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn model_only() {
    let out = run(&["%m"], 0, r#"{"model":{"display_name":"Opus 4.7"}}"#);
    assert_eq!(out, "Opus 4.7\n");
}

#[test]
fn effort_from_input() {
    let out = run(&["%e|%effort"], 0, r#"{"effort":{"level":"high"}}"#);
    assert_eq!(out, "high|high\n");
}

#[test]
fn empty_token_collapses_space() {
    let out = run(&["a %vim b"], 0, r#"{}"#);
    assert_eq!(out, "a b\n");
}

#[test]
fn literal_percent_escape() {
    let out = run(&["100%% done"], 0, r#"{}"#);
    assert_eq!(out, "100% done\n");
}

#[test]
fn multiline_backslash_n() {
    let out = run(&["one\\ntwo"], 0, r#"{}"#);
    assert_eq!(out, "one\ntwo\n");
}

#[test]
fn multi_arg_lines() {
    let out = run(&["%m", "literal"], 0, r#"{"model":{"display_name":"X"}}"#);
    assert_eq!(out, "X\nliteral\n");
}

#[test]
fn max_3_lines() {
    let out = run(&["1", "2", "3", "4"], 0, r#"{}"#);
    assert_eq!(out, "1\n2\n3\n");
}

#[test]
fn passthrough_returns_stdin_verbatim() {
    let json = r#"{"model":{"display_name":"Opus 4.7"},"session_id":"abc123"}"#;
    let out = run(&["--passthrough"], 0, json);
    assert_eq!(out, json);
}

#[test]
fn passthrough_ignores_format_args() {
    let json = r#"{"model":{"display_name":"X"}}"#;
    let out = run(&["--passthrough", "%m"], 0, json);
    assert_eq!(out, json);
}

#[test]
fn peak_hours() {
    // 2024-01-02 15:00 UTC = 1704207600 (inside 13-19 peak window)
    let out = run(&["%pk"], 1704207600, r#"{}"#);
    assert!(out.starts_with("peak "), "got: {}", out);
}

#[test]
fn off_peak_hours() {
    // 2024-01-02 08:00 UTC = 1704182400
    let out = run(&["%pk"], 1704182400, r#"{}"#);
    assert!(out.starts_with("off-peak "), "got: {}", out);
}

#[test]
fn rate5h_renders_when_populated() {
    let now = 1704207600_i64;
    let json = format!(
        r#"{{"rate_limits":{{"five_hour":{{"used_percentage":50,"resets_at":{}}}}}}}"#,
        now + 7200
    );
    let out = run(&["%rl5"], now, &json);
    assert!(out.contains('[') && out.contains(']'), "got: {}", out);
    assert!(out.contains("50%"), "got: {}", out);
}

#[test]
fn rate5h_missing_renders_empty_bar() {
    let out = run(&["%rl5"], 0, r#"{}"#);
    assert!(out.contains("[░░░░░░░░░░]"), "got: {}", out);
    assert!(out.contains("0%"), "got: {}", out);
}

#[test]
fn ctx_bar_gradient_partial_cell() {
    let out = run(
        &["%cub"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":17}}"#,
    );
    assert!(out.contains("[█▓░░░░░░░░]"), "got: {}", out);
}

#[test]
fn ctx_bar_full_at_100() {
    let out = run(
        &["%cub"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":100}}"#,
    );
    assert!(out.contains("[██████████]"), "got: {}", out);
}

#[test]
fn ctx_bar_renders() {
    let out = run(
        &["%cu"],
        0,
        r#"{"context_window":{"context_window_size":200000,"used_percentage":25}}"#,
    );
    assert!(out.contains("50k/200k"), "got: {}", out);
    assert!(out.contains("(25%)"), "got: {}", out);
}

#[test]
fn style_suffix_no_color_passthrough() {
    let out = run(&["%m:red:bold"], 0, r#"{"model":{"display_name":"Opus"}}"#);
    assert_eq!(out, "Opus\n");
}

#[test]
fn cost_formats_dollars() {
    let out = run(&["%c"], 0, r#"{"cost":{"total_cost_usd":1.2345}}"#);
    assert_eq!(out, "$1.23\n");
}

#[test]
fn session_id_short() {
    let out = run(
        &["%sid"],
        0,
        r#"{"session_id":"d6486277-1d9a-4634-8f1c-b410dc89e3c1"}"#,
    );
    assert_eq!(out, "d6486277\n");
}

#[test]
fn unknown_token_verbatim() {
    let out = run(&["%nope"], 0, r#"{}"#);
    assert_eq!(out, "%nope\n");
}

#[test]
fn group_span_renders_literal_and_nested_token() {
    let out = run(
        &["%[dim Model:] %m"],
        0,
        r#"{"model":{"display_name":"Opus"}}"#,
    );
    assert_eq!(out, "Model: Opus\n");
}

#[test]
fn cwd_base_only_basename() {
    let out = run(&["%cwdb"], 0, r#"{"cwd":"/tmp/some/project"}"#);
    assert_eq!(out, "project\n");
}

#[test]
fn ctx_percent_usable_scales_against_usable_budget() {
    // 200k reserves ~33k → usable 167k (ratio 0.835). 41.75% raw → 41.75/0.835 = 50%.
    let out = run(
        &["%cpu"],
        0,
        r#"{"context_window":{"context_window_size":200000,"used_percentage":41.75}}"#,
    );
    assert_eq!(out, "50.0%\n");
}

fn run_with_env(args: &[&str], env: &[(&str, &str)], stdin_json: &str) -> String {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env("NO_COLOR", "1")
        .env("NOW", "0")
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .env_remove("CC_STATUSLINE_COMPACT_WINDOW")
        .env_remove("CLAUDE_CODE_AUTO_COMPACT_WINDOW")
        .envs(env.iter().copied())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_json.as_bytes())
        .unwrap();
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

const CTX_1M_200K: &str =
    r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":200000}}}"#;

#[test]
fn compact_window_flag_lowers_usable_budget() {
    let out = run_with_env(&["--compact-window", "400k", "%ctpu"], &[], CTX_1M_200K);
    assert_eq!(out, "200k/367k\n");
    let out = run_with_env(&["--compact-window=400000", "%ctpu"], &[], CTX_1M_200K);
    assert_eq!(out, "200k/367k\n");
}

#[test]
fn compact_window_env_vars_in_precedence_order() {
    let out = run_with_env(
        &["%ctpu"],
        &[("CLAUDE_CODE_AUTO_COMPACT_WINDOW", "500k")],
        CTX_1M_200K,
    );
    assert_eq!(out, "200k/467k\n");
    let out = run_with_env(
        &["%ctpu"],
        &[
            ("CC_STATUSLINE_COMPACT_WINDOW", "400k"),
            ("CLAUDE_CODE_AUTO_COMPACT_WINDOW", "500k"),
        ],
        CTX_1M_200K,
    );
    assert_eq!(out, "200k/367k\n");
    let out = run_with_env(
        &["--compact-window", "300k", "%ctpu"],
        &[("CC_STATUSLINE_COMPACT_WINDOW", "400k")],
        CTX_1M_200K,
    );
    assert_eq!(out, "200k/267k\n");
}

#[test]
fn compact_window_clamped_to_context_window() {
    let out = run_with_env(
        &["--compact-window", "1M", "%ctpu"],
        &[],
        r#"{"context_window":{"context_window_size":200000,"current_usage":{"input_tokens":100000}}}"#,
    );
    assert_eq!(out, "100k/167k\n");
}

#[test]
fn compact_window_scales_usable_percent() {
    // 400k window − 33k reserve = 367k usable; 183.5k used → 50%.
    let out = run_with_env(
        &["--compact-window", "400k", "%cpu"],
        &[],
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":183500}}}"#,
    );
    assert_eq!(out, "50.0%\n");
}

struct ClaudeDirs {
    config: std::path::PathBuf,
    project: std::path::PathBuf,
}

fn claude_dirs(tag: &str) -> ClaudeDirs {
    let root = tempfile_dir(&format!("claude-settings-{tag}"));
    let dirs = ClaudeDirs {
        config: root.join("config"),
        project: root.join("project"),
    };
    std::fs::create_dir_all(&dirs.config).unwrap();
    std::fs::create_dir_all(dirs.project.join(".claude")).unwrap();
    dirs
}

impl ClaudeDirs {
    fn user(&self, json: &str) -> &Self {
        std::fs::write(self.config.join("settings.json"), json).unwrap();
        self
    }

    fn project(&self, json: &str) -> &Self {
        std::fs::write(self.project.join(".claude/settings.json"), json).unwrap();
        self
    }

    fn project_local(&self, json: &str) -> &Self {
        std::fs::write(self.project.join(".claude/settings.local.json"), json).unwrap();
        self
    }

    fn run(&self, args: &[&str], env: &[(&str, &str)], model_id: &str) -> String {
        let stdin_json = serde_json::json!({
            "model": {"id": model_id},
            "workspace": {"project_dir": self.project},
            "context_window": {"context_window_size": 1_000_000, "current_usage": {"input_tokens": 200_000}}
        })
        .to_string();
        let config = self.config.to_str().unwrap();
        let mut all_env = vec![("CLAUDE_CONFIG_DIR", config)];
        all_env.extend_from_slice(env);
        run_with_env(args, &all_env, &stdin_json)
    }
}

const FABLE: &str = "claude-fable-5-2";
const OPUS: &str = "claude-opus-5-5";
const FABLE_1M: &str = r#"{"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":1000000}}}"#;

#[test]
fn settings_per_model_window_applies_to_that_model_only() {
    let dirs = claude_dirs("per-model");
    dirs.user(FABLE_1M);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/967k\n");
    assert_eq!(dirs.run(&["%ctpu"], &[], OPUS), "200k/367k\n");
}

#[test]
fn settings_top_level_window_applies_to_any_model() {
    let dirs = claude_dirs("top-level");
    dirs.user(r#"{"autoCompactWindow":500000}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], OPUS), "200k/467k\n");
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/467k\n");
}

#[test]
fn settings_per_model_beats_top_level_in_same_file() {
    let dirs = claude_dirs("same-file");
    dirs.user(
        r#"{"autoCompactWindow":500000,"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":1000000}}}"#,
    );
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/967k\n");
    assert_eq!(dirs.run(&["%ctpu"], &[], OPUS), "200k/467k\n");
}

#[test]
fn settings_files_in_scope_order() {
    let dirs = claude_dirs("scopes");
    dirs.user(FABLE_1M);
    dirs.project(r#"{"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":500000}}}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/467k\n");
    dirs.project_local(r#"{"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":300000}}}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/267k\n");
}

#[test]
fn settings_higher_file_top_level_beats_lower_file_per_model() {
    let dirs = claude_dirs("top-beats-model");
    dirs.user(FABLE_1M)
        .project(r#"{"autoCompactWindow":500000}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/467k\n");
}

#[test]
fn settings_auto_in_higher_file_stops_the_search() {
    let dirs = claude_dirs("auto");
    dirs.user(FABLE_1M)
        .project(r#"{"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":"auto"}}}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/367k\n");
}

#[test]
fn settings_lose_to_env_vars_and_flag() {
    let dirs = claude_dirs("env-flag");
    dirs.user(FABLE_1M);
    let env = [("CLAUDE_CODE_AUTO_COMPACT_WINDOW", "500k")];
    assert_eq!(dirs.run(&["%ctpu"], &env, FABLE), "200k/467k\n");
    let env = [("CC_STATUSLINE_COMPACT_WINDOW", "400k")];
    assert_eq!(dirs.run(&["%ctpu"], &env, FABLE), "200k/367k\n");
    let flag = ["--compact-window", "300k", "%ctpu"];
    assert_eq!(dirs.run(&flag, &[], FABLE), "200k/267k\n");
}

#[test]
fn settings_match_variant_and_dated_model_ids() {
    let dirs = claude_dirs("model-ids");
    dirs.user(FABLE_1M);
    assert_eq!(
        dirs.run(&["%ctpu"], &[], "claude-fable-5-2[1m]"),
        "200k/967k\n"
    );
    assert_eq!(
        dirs.run(&["%ctpu"], &[], "claude-fable-5-2-20261101"),
        "200k/967k\n"
    );
}

#[test]
fn settings_ignore_small_values_and_broken_files() {
    let dirs = claude_dirs("invalid");
    dirs.user(r#"{"modelSettings":{"claude-fable-5-2":{"autoCompactWindow":50000}}}"#);
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/367k\n");
    dirs.user(FABLE_1M).project("{not json");
    assert_eq!(dirs.run(&["%ctpu"], &[], FABLE), "200k/967k\n");
}

#[test]
fn settings_without_project_dir_read_user_file_only() {
    let dirs = claude_dirs("no-project");
    dirs.user(FABLE_1M);
    let config = dirs.config.to_str().unwrap();
    let out = run_with_env(
        &["%ctpu"],
        &[("CLAUDE_CONFIG_DIR", config)],
        r#"{"model":{"id":"claude-fable-5-2"},"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":200000}}}"#,
    );
    assert_eq!(out, "200k/967k\n");
}

fn run_with_cache(format_lines: &[&str], stdin_json: &str, cache_dir: &std::path::Path) -> String {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env("NO_COLOR", "1")
        .env("NOW", "0")
        .env("XDG_CACHE_HOME", cache_dir)
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .env_remove("CC_VIM_MODE")
        .env_remove("CC_STATUSLINE_COMPACT_WINDOW")
        .env_remove("CLAUDE_CODE_AUTO_COMPACT_WINDOW")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for f in format_lines {
        cmd.arg(f);
    }
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_json.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}

fn tempfile_dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cc-statusline-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ctx_1m_session(sid: &str, used: u64) -> String {
    format!(
        r#"{{"session_id":"{sid}","context_window":{{"context_window_size":1000000,"current_usage":{{"input_tokens":{used}}}}}}}"#
    )
}

#[test]
fn ctpu_session_grown_past_400k_keeps_400k_window() {
    // Seen at 360k before, so it is about to compact, not a resumed 1M conversation.
    let dir = tempfile_dir("grown");
    run_with_cache(&["%ctpu"], &ctx_1m_session("grown", 360_000), &dir);
    let out = run_with_cache(&["%ctpu"], &ctx_1m_session("grown", 420_000), &dir);
    assert_eq!(out, "420k/367k\n");
}

#[test]
fn ctpu_session_resumed_past_400k_uses_full_window() {
    let dir = tempfile_dir("resumed");
    run_with_cache(&["%ctpu"], &ctx_1m_session("resumed", 783_000), &dir);
    let out = run_with_cache(&["%ctpu"], &ctx_1m_session("resumed", 790_000), &dir);
    assert_eq!(out, "790k/967k\n");
}

#[test]
fn ctpu_session_after_compaction_back_on_400k_window() {
    let dir = tempfile_dir("compacted");
    run_with_cache(&["%ctpu"], &ctx_1m_session("compacted", 783_000), &dir);
    let out = run_with_cache(&["%ctpu"], &ctx_1m_session("compacted", 40_000), &dir);
    assert_eq!(out, "40k/367k\n");
}

#[test]
fn tokens_total_accumulates_across_compaction() {
    let tmpdir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cc-statusline-compact-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmpdir);
    std::fs::create_dir_all(&tmpdir).unwrap();

    // Pre-compact turn: 200k current_usage. Persists segments=[200000].
    let _ = run_with_cache(
        &["%tt"],
        r#"{"session_id":"compact-test","context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":200000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
        &tmpdir,
    );

    // Post-compact turn: 50k current_usage. < 50% of last_peak → new segment.
    // segments=[200000, 50000], sum=250000.
    let out = run_with_cache(
        &["%tt"],
        r#"{"session_id":"compact-test","context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":50000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
        &tmpdir,
    );
    assert_eq!(out, "250k\n");
}

fn run_with_cache_at(
    format_lines: &[&str],
    stdin_json: &str,
    cache_dir: &std::path::Path,
    now: i64,
    tz: &str,
) -> String {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env("NO_COLOR", "1")
        .env("NOW", now.to_string())
        .env("TZ", tz)
        .env("XDG_CACHE_HOME", cache_dir)
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .env_remove("CC_VIM_MODE")
        .env_remove("CC_STATUSLINE_COMPACT_WINDOW")
        .env_remove("CLAUDE_CODE_AUTO_COMPACT_WINDOW")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for f in format_lines {
        cmd.arg(f);
    }
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_json.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}

fn fresh_cache(tag: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "cc-statusline-{}-{}",
        tag,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cost_persists_across_in_chat_reset() {
    let dir = fresh_cache("cost-reset");
    let json = |c: &str| {
        format!(
            r#"{{"session_id":"cost-test","cost":{{"total_cost_usd":{}}}}}"#,
            c
        )
    };
    let _ = run_with_cache(&["%c"], &json("50"), &dir);
    let _ = run_with_cache(&["%c"], &json("0"), &dir); // Claude resets cost mid-chat
    let out = run_with_cache(&["%c"], &json("5"), &dir); // regrows
    assert_eq!(out, "$55.00\n");
}

#[test]
fn cost_all_sums_across_chats() {
    let dir = fresh_cache("cost-all");
    let _ = run_with_cache(
        &["%c"],
        r#"{"session_id":"chat-a","cost":{"total_cost_usd":50}}"#,
        &dir,
    );
    let out = run_with_cache(
        &["%c %ca"],
        r#"{"session_id":"chat-b","cost":{"total_cost_usd":10}}"#,
        &dir,
    );
    assert_eq!(out, "$10.00 $60.00\n");
}

#[test]
fn cost_never_renders_negative_zero() {
    // A session with token/context activity but no cost field persists an entry
    // with empty cost_segments. %cost must render "$0.00", never "$-0.00".
    let dir = fresh_cache("cost-negzero");
    let out = run_with_cache(
        &["%c"],
        r#"{"session_id":"nz","context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":100,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
        &dir,
    );
    assert_eq!(out, "$0.00\n", "got: {:?}", out);
    assert!(!out.contains("-0.00"));
}

#[test]
fn untracked_chat_backfills_so_sums_cover_chat_cost() {
    // Reproduces: a chat with pre-existing cost in cost_segments but no per-day
    // ledger (state written before per-day tracking). The sums must not be
    // smaller than the chat cost — the backlog is back-filled into today.
    let dir = fresh_cache("cost-backfill");
    let cc = dir.join("cc-statusline");
    std::fs::create_dir_all(&cc).unwrap();
    std::fs::write(
        cc.join("sessions.json"),
        r#"{"sessions":{"old":{"segments":[1000],"updated_at":1,"cost_segments":[186.07]}}}"#,
    )
    .unwrap();
    let out = run_with_cache_at(
        &["%c %cd %cm %ca"],
        r#"{"session_id":"old","cost":{"total_cost_usd":186.07}}"#,
        &dir,
        0,
        "UTC",
    );
    assert_eq!(out, "$186.07 $186.07 $186.07 $186.07\n", "got: {:?}", out);
}

#[test]
fn cost_day_month_all_derive_from_ledger() {
    let dir = fresh_cache("cost-ledger");
    // Day 1970-01-01 (UTC): two chats → today/month/all all = $60.
    let _ = run_with_cache_at(
        &["%c"],
        r#"{"session_id":"a","cost":{"total_cost_usd":50}}"#,
        &dir,
        0,
        "UTC",
    );
    let out = run_with_cache_at(
        &["%c %cd %cm %ca"],
        r#"{"session_id":"b","cost":{"total_cost_usd":10}}"#,
        &dir,
        0,
        "UTC",
    );
    assert_eq!(out, "$10.00 $60.00 $60.00 $60.00\n");

    // A later day in the SAME month (~1970-01-03): %cd resets, %cm/%ca grow.
    let out2 = run_with_cache_at(
        &["%cd %cm %ca"],
        r#"{"session_id":"c","cost":{"total_cost_usd":7}}"#,
        &dir,
        200_000,
        "UTC",
    );
    assert_eq!(out2, "$7.00 $67.00 $67.00\n");

    // A later MONTH (~1970-02-01) with no spend: %cd and %cm are $0, %ca holds.
    let out3 = run_with_cache_at(
        &["%cd %cm %ca"],
        r#"{"session_id":"d","cost":{"total_cost_usd":0}}"#,
        &dir,
        2_700_000,
        "UTC",
    );
    assert_eq!(out3, "$0.00 $0.00 $67.00\n");
}

#[test]
fn prune_off_by_default_on_but_with_flag() {
    let read_sessions = |dir: &std::path::Path| {
        std::fs::read_to_string(dir.join("cc-statusline").join("sessions.json")).unwrap_or_default()
    };

    // Default (no --prune): an aged session is kept.
    let keep = fresh_cache("prune-keep");
    let _ = run_with_cache_at(
        &["%c"],
        r#"{"session_id":"old","cost":{"total_cost_usd":5}}"#,
        &keep,
        1_000,
        "UTC",
    );
    let _ = run_with_cache_at(
        &["%c"],
        r#"{"session_id":"cur","cost":{"total_cost_usd":5}}"#,
        &keep,
        1_000_000,
        "UTC",
    );
    let kept = read_sessions(&keep);
    assert!(kept.contains("\"old\""), "old should be kept: {}", kept);
    assert!(kept.contains("\"cur\""));

    // With --prune 1s: the aged session is dropped, current session retained.
    let drop = fresh_cache("prune-drop");
    let _ = run_with_cache_at(
        &["%c"],
        r#"{"session_id":"old","cost":{"total_cost_usd":5}}"#,
        &drop,
        1_000,
        "UTC",
    );
    let _ = run_with_cache_at(
        &["--prune", "1s", "%c"],
        r#"{"session_id":"cur","cost":{"total_cost_usd":5}}"#,
        &drop,
        1_000_000,
        "UTC",
    );
    let pruned = read_sessions(&drop);
    assert!(
        !pruned.contains("\"old\""),
        "old should be pruned: {}",
        pruned
    );
    assert!(pruned.contains("\"cur\""), "cur should remain: {}", pruned);
}

#[test]
fn tokens_total_sums_current_usage() {
    // %tt = live current_usage sum (input + output + cache_creation + cache_read).
    let out = run(
        &["%tt"],
        0,
        r#"{"context_window":{"current_usage":{"input_tokens":100,"output_tokens":100,"cache_creation_input_tokens":300,"cache_read_input_tokens":1500}}}"#,
    );
    assert_eq!(out, "2k\n");
}

#[test]
fn total_speed_tokens_per_api_second() {
    let out = run(
        &["%ts"],
        0,
        r#"{"context_window":{"current_usage":{"input_tokens":500,"output_tokens":0,"cache_creation_input_tokens":100,"cache_read_input_tokens":400}},"cost":{"total_api_duration_ms":10000}}"#,
    );
    assert_eq!(out, "100 tok/s\n");
}

#[test]
fn total_speed_zero_when_no_api_time() {
    let out = run(
        &["%ts"],
        0,
        r#"{"context_window":{"current_usage":{"input_tokens":1000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
    );
    assert_eq!(out, "0 tok/s\n");
}

#[test]
fn lines_added_and_removed() {
    let out = run(
        &["%la %lr"],
        0,
        r#"{"cost":{"total_lines_added":42,"total_lines_removed":7}}"#,
    );
    assert_eq!(out, "+42 -7\n");
}

#[test]
fn duration_formats_minutes_and_seconds() {
    // 14m12s = (14*60 + 12)*1000 = 852000 ms
    let out = run(&["%dur"], 0, r#"{"cost":{"total_duration_ms":852000}}"#);
    assert_eq!(out, "14m12s\n");
}

#[test]
fn vim_env_token_renders_when_set() {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env("NO_COLOR", "1")
        .env("NOW", "0")
        .env("CC_VIM_MODE", "NORMAL")
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .arg("%vim");
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.as_mut().unwrap().write_all(b"{}").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "NORMAL\n");
}

#[test]
fn rate5h_delta_ahead_of_curve_shows_positive_sign() {
    // 80% used, reset in 4h → 1h elapsed of 5h window → expected 20%. Δ+60.
    let now = 1_704_182_400_i64;
    let json = format!(
        r#"{{"rate_limits":{{"five_hour":{{"used_percentage":80,"resets_at":{}}}}}}}"#,
        now + 4 * 3600
    );
    let out = run(&["%rl5d"], now, &json);
    assert_eq!(out, "Δ+60.00%\n");
}

#[test]
fn rate5h_delta_behind_curve_shows_negative_sign() {
    // 50% used, reset in 2h → 3h elapsed of 5h window → expected 60%. Δ-10.
    let now = 1_704_182_400_i64;
    let json = format!(
        r#"{{"rate_limits":{{"five_hour":{{"used_percentage":50,"resets_at":{}}}}}}}"#,
        now + 2 * 3600
    );
    let out = run(&["%rl5d"], now, &json);
    assert_eq!(out, "Δ-10.00%\n");
}

#[test]
fn rate5h_bar_tip_red_when_over_at_rounding_boundary() {
    // Regression: bar tip color must agree with the Δ delta color.
    // used 7.0%, expected 6.0% (18min elapsed of 5h) — both round to 2/30
    // units (glyph ▓), but raw used > expected → over → red delta.
    // Pre-fix the bar quantized to equal units and painted a GREEN tip.
    // NOW=0 (run_color), resets_at = (300-18)*60 = 16920.
    let json = r#"{"rate_limits":{"five_hour":{"used_percentage":7.0,"resets_at":16920}}}"#;
    let out = run_color(&["%rl5"], json);
    assert!(
        out.contains("\x1b[31m▓"),
        "expected red bar tip, got: {:?}",
        out
    );
    assert!(
        !out.contains("\x1b[32m"),
        "bar must not be green while over-curve, got: {:?}",
        out
    );
}

#[test]
fn version_flag_prints_and_exits() {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let out = Command::new(exe)
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .arg("-V")
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.starts_with("cc-statusline "), "got: {}", s);
}

#[test]
fn zero_args_no_output() {
    let out = run(&[], 0, r#"{"model":{"display_name":"Opus"}}"#);
    assert_eq!(out, "");
}

fn run_color(format_lines: &[&str], stdin_json: &str) -> String {
    let exe = env!("CARGO_BIN_EXE_cc-statusline");
    let mut cmd = Command::new(exe);
    cmd.env_remove("NO_COLOR")
        .env("NOW", "0")
        .env("CLAUDE_CONFIG_DIR", empty_claude_config_dir())
        .env_remove("CC_VIM_MODE")
        .env_remove("CC_STATUSLINE_COMPACT_WINDOW")
        .env_remove("CLAUDE_CODE_AUTO_COMPACT_WINDOW")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for f in format_lines {
        cmd.arg(f);
    }
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_json.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn ctx_default_green_when_not_exceeding() {
    let out = run_color(
        &["%cup"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":10.0},"exceeds_200k_tokens":false}"#,
    );
    assert!(
        out.contains("\x1b[32m") && out.contains("10%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctu_default_red_when_exceeding() {
    // %ctu retains the binary 200k coloring; %cup moved to the auto-compact gradient.
    let out = run_color(
        &["%ctu"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":25.0},"exceeds_200k_tokens":true}"#,
    );
    assert!(
        out.contains("\x1b[31m") && out.contains("250k"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_default_green_when_flag_missing() {
    let out = run_color(
        &["%cup"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":25.0}}"#,
    );
    assert!(
        out.contains("\x1b[32m") && !out.contains("\x1b[31m"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_user_style_overrides_default() {
    let out = run_color(
        &["%cup:cyan"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":10.0},"exceeds_200k_tokens":true}"#,
    );
    assert!(
        out.contains("\x1b[36m") && !out.contains("\x1b[31m"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_usable_green_below_70() {
    // 41.75% raw of 200k (usable 167k) → usable = 50% → green
    let out = run_color(
        &["%cpu"],
        r#"{"context_window":{"context_window_size":200000,"used_percentage":41.75}}"#,
    );
    assert!(
        out.contains("\x1b[32m") && out.contains("50.0%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_usable_yellow_at_75() {
    // 62.625% raw of 200k (usable 167k) → usable = 75% → yellow
    let out = run_color(
        &["%cpu"],
        r#"{"context_window":{"context_window_size":200000,"used_percentage":62.625}}"#,
    );
    assert!(
        out.contains("\x1b[33m") && out.contains("75.0%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_usable_bright_yellow_at_90() {
    // 75.15% raw of 200k (usable 167k) → usable = 90% → bright_yellow
    let out = run_color(
        &["%cpu"],
        r#"{"context_window":{"context_window_size":200000,"used_percentage":75.15}}"#,
    );
    assert!(
        out.contains("\x1b[93m") && out.contains("90.0%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_usable_red_at_100() {
    // 83.5% raw of 200k (usable 167k) → usable = 100% → red
    let out = run_color(
        &["%cpu"],
        r#"{"context_window":{"context_window_size":200000,"used_percentage":83.5}}"#,
    );
    assert!(
        out.contains("\x1b[31m") && out.contains("100.0%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_usable_ignores_exceeds_200k_flag() {
    // exceeds_200k_tokens=true but usable% low (150k of 367k ≈ 41%) → still green, never red.
    let out = run_color(
        &["%cpu"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":15.0},"exceeds_200k_tokens":true}"#,
    );
    assert!(
        out.contains("\x1b[32m") && !out.contains("\x1b[31m"),
        "got: {:?}",
        out
    );
}

#[test]
fn empty_token_between_space_separators_collapses_once() {
    // Per README: only one surrounding space collapses. `A %vim %c` → `A $0.10`, not `A  $0.10`.
    let out = run(&["A %vim %c"], 0, r#"{"cost":{"total_cost_usd":0.1}}"#);
    assert_eq!(out, "A $0.10\n");
}

#[test]
fn cuu_composite_renders_bar_tokens_pct_on_1m() {
    // 1M, 10% used → default 400k compact window, usable 367k, pct_usable ≈ 27.2%.
    let out = run(
        &["%cuu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":10}}"#,
    );
    assert!(out.contains("100k/367k"), "got: {:?}", out);
    assert!(out.contains("(27%)"), "got: {:?}", out);
    assert!(out.starts_with('['), "expected bar prefix, got: {:?}", out);
}

#[test]
fn cpu_defaults_to_400k_compact_window_on_1m_context() {
    // 35% raw of 1M = 350k of 367k usable ≈ 95.4%.
    let out = run(
        &["%cpu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":35}}"#,
    );
    assert_eq!(out, "95.4%\n");
}

#[test]
fn ctpu_past_400k_on_default_falls_back_to_full_window() {
    // Resumed conversation already past 400k: Claude Code keeps 1M until it compacts.
    let out = run(
        &["%ctpu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":783000}}}"#,
    );
    assert_eq!(out, "783k/967k\n");
}

#[test]
fn ctpu_at_367k_on_default_keeps_400k_window() {
    // At the compact point itself it is about to compact, not resumed past it.
    let out = run(
        &["%ctpu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":367000}}}"#,
    );
    assert_eq!(out, "367k/367k\n");
}

#[test]
fn ctpu_past_400k_with_explicit_window_keeps_it() {
    let out = run(
        &["--compact-window=400k", "%ctpu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":783000}}}"#,
    );
    assert_eq!(out, "783k/367k\n");
}

#[test]
fn cpu_full_1m_compact_window_uses_967_ratio() {
    // `/autocompact 1m`: 95% raw → 95 / 0.967 ≈ 98.2%.
    let out = run(
        &["--compact-window=1M", "%cpu"],
        0,
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":95}}"#,
    );
    assert_eq!(out, "98.2%\n");
}

#[test]
fn ctx_pct_default_gradient_yellow_at_75pct_usable() {
    // 200k size (usable 167k), 65% raw → 65/0.835 ≈ 77.8% usable → yellow.
    let out = run_color(
        &["%cup"],
        r#"{"context_window":{"context_window_size":200000,"used_percentage":65}}"#,
    );
    assert!(
        out.contains("\x1b[33m") && out.contains("65%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_pct_default_gradient_red_near_compact() {
    // 1M size, 95% raw: past 400k, so the full window applies → 95/0.967 ≈ 98.2% → red.
    let out = run_color(
        &["%cup"],
        r#"{"context_window":{"context_window_size":1000000,"used_percentage":95}}"#,
    );
    assert!(
        out.contains("\x1b[31m") && out.contains("95%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_composite_pct_uses_usable_gradient() {
    // 1M size, current_usage sum ≈ 950k → pct portion red (gradient); used portion red (exceeds_200k).
    let out = run_color(
        &["%cu"],
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":50000,"output_tokens":0,"cache_creation_input_tokens":100000,"cache_read_input_tokens":800000},"used_percentage":95},"exceeds_200k_tokens":true}"#,
    );
    // pct shown is the raw 95% (`(95%)`), wrapped in red.
    assert!(
        out.contains("\x1b[31m") && out.contains("(\x1b[31m95%"),
        "got: {:?}",
        out
    );
}

#[test]
fn ctx_bar_no_red_without_exceeds_flag() {
    // 964k of 1M but exceeds_200k_tokens absent → the 200k flag is the source of
    // truth, so the bar must NOT redden (matches the green flag-driven number).
    let out = run_color(
        &["%cubu"],
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":964000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
    );
    assert!(
        !out.contains("\x1b[31m"),
        "bar must not be red without exceeds_200k_tokens, got: {:?}",
        out
    );
}

#[test]
fn ctx_bar_red_with_exceeds_flag() {
    // Same usage with the flag set → bar reddens past the 200k mark.
    let out = run_color(
        &["%cubu"],
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":964000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}},"exceeds_200k_tokens":true}"#,
    );
    assert!(
        out.contains("\x1b[31m"),
        "bar should redden past 200k when flag is set, got: {:?}",
        out
    );
}

#[test]
fn ctx_used_number_green_without_exceeds_flag() {
    // The used-token number stays driven by the backend flag (no local 200k math).
    let out = run_color(
        &["%ctu"],
        r#"{"context_window":{"context_window_size":1000000,"current_usage":{"input_tokens":964000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}"#,
    );
    assert!(
        out.contains("\x1b[32m964k") && !out.contains("\x1b[31m"),
        "used number should stay green when flag absent, got: {:?}",
        out
    );
}

#[test]
fn cpu_uses_835_ratio_at_200k_size() {
    // 200k reserves ~33k → usable 167k (ratio 0.835). 41.75% raw → 41.75 / 0.835 = 50%.
    let out = run(
        &["%cpu"],
        0,
        r#"{"context_window":{"context_window_size":200000,"used_percentage":41.75}}"#,
    );
    assert_eq!(out, "50.0%\n");
}
