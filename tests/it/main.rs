//! `labcanvas-cli`, run as the real binary.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_labcanvas-cli"))
}

fn tmpdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("labcanvas-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    cli().args(args).output().unwrap()
}

/// Send tool calls to `labcanvas-cli mcp <args>`; returns success, stderr and one reply per call.
fn mcp_session(args: &[&str], calls: &[(&str, Value)]) -> (bool, String, Vec<Value>) {
    let mut child = cli()
        .arg("mcp")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"test","version":"1"}}}}}}"#).unwrap();
        for (i, (name, arguments)) in calls.iter().enumerate() {
            let call = json!({"jsonrpc": "2.0", "id": i + 2, "method": "tools/call",
                              "params": {"name": name, "arguments": arguments}});
            writeln!(stdin, "{call}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let replies = stdout
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        replies,
    )
}

fn text(reply: &Value) -> &str {
    reply["result"]["content"][0]["text"].as_str().unwrap()
}

#[test]
fn mcp_refuses_to_start_without_both_roots() {
    let dir = tmpdir("noroots");
    let d = dir.to_str().unwrap();
    for args in [
        vec![],
        vec!["--automation-read-root", d],
        vec!["--automation-write-root", d],
    ] {
        let out = cli()
            .arg("mcp")
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!out.status.success(), "started with {args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("root"));
    }
}

#[test]
fn mcp_roots_confine_reads_and_writes() {
    let base = tmpdir("roots");
    let (work, elsewhere) = (base.join("work"), base.join("elsewhere"));
    std::fs::create_dir_all(&work).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    let outside_project = elsewhere.join("secret.json");
    std::fs::write(&outside_project, labcanvas::model::Doc::blank().to_json()).unwrap();
    let add = json!([{"command": "add_item", "item": {"kind": {"kind": "text", "text": "Hi", "size": 24, "color": [0,0,0]},
                                                      "cx": 100, "cy": 100, "w": 120, "h": 30}}]);
    let inside = work.join("fig.json");
    let calls = [
        (
            "apply_commands",
            json!({"commands": add, "save_to": inside.to_str().unwrap()}),
        ),
        (
            "apply_commands",
            json!({"commands": add, "save_to": elsewhere.join("fig.json").to_str().unwrap()}),
        ),
        ("read_figure", json!({"path": inside.to_str().unwrap()})),
        (
            "read_figure",
            json!({"path": outside_project.to_str().unwrap()}),
        ),
    ];
    let w = work.to_str().unwrap();
    let read_flag = format!("--automation-read-root={w}");
    let (ok, stderr, replies) = mcp_session(&[&read_flag, "--automation-write-root", w], &calls);
    assert!(ok, "{stderr}");
    assert_eq!(replies[0]["result"]["isError"], false, "{}", replies[0]);
    assert_eq!(replies[1]["result"]["isError"], true);
    assert!(
        text(&replies[1]).contains("outside"),
        "{}",
        text(&replies[1])
    );
    assert!(!elsewhere.join("fig.json").exists());
    assert!(text(&replies[2]).contains("\"Hi\""));
    assert_eq!(replies[3]["result"]["isError"], true);
    assert!(!text(&replies[3]).contains("items"));
}

#[test]
fn a_failing_command_saves_nothing_and_names_the_command() {
    let dir = tmpdir("fail");
    let cmds = dir.join("cmds.json");
    std::fs::write(
        &cmds,
        r#"[{"command":"load_template","index":0},{"command":"remove_item","id":999999}]"#,
    )
    .unwrap();
    let out_path = dir.join("out.json");
    let out = run(&[
        "run",
        "--commands",
        cmds.to_str().unwrap(),
        "--out",
        out_path.to_str().unwrap(),
    ]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("command 2"));
    assert!(!out_path.exists());
}

#[test]
fn run_then_export_draws_the_added_item() {
    let dir = tmpdir("export");
    let cmds = dir.join("cmds.json");
    let project = dir.join("fig.json");
    let (blank_png, drawn_png) = (dir.join("blank.png"), dir.join("drawn.png"));
    std::fs::write(&cmds, "[]").unwrap();
    assert!(run(&[
        "run",
        "--commands",
        cmds.to_str().unwrap(),
        "--out",
        project.to_str().unwrap()
    ])
    .status
    .success());
    assert!(run(&[
        "export",
        project.to_str().unwrap(),
        blank_png.to_str().unwrap()
    ])
    .status
    .success());
    std::fs::write(
        &cmds,
        r#"[{"command":"add_item","item":{"kind":{"kind":"icon","icon":"cell_animal"},"cx":640,"cy":360,"w":300,"h":200}}]"#,
    )
    .unwrap();
    let out = run(&[
        "run",
        project.to_str().unwrap(),
        "--commands",
        cmds.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("created item"));
    assert!(run(&[
        "export",
        project.to_str().unwrap(),
        drawn_png.to_str().unwrap()
    ])
    .status
    .success());
    let size = |p: &PathBuf| std::fs::metadata(p).unwrap().len();
    assert!(
        size(&drawn_png) > size(&blank_png),
        "the icon added nothing to the PNG"
    );
}

// The example in apply_commands' description is the format agents copy; it must work as given.
#[test]
fn the_apply_commands_example_runs() {
    let dir = tmpdir("example");
    let w = dir.to_str().unwrap();
    let mut child = cli()
        .args([
            "mcp",
            "--automation-read-root",
            w,
            "--automation-write-root",
            w,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list"}}"#).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let list: Value = serde_json::from_str(
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    let tool = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "apply_commands")
        .unwrap();
    let described = tool["inputSchema"]["properties"]["commands"]["description"]
        .as_str()
        .unwrap();
    let example =
        &described[described.find("Example: ").unwrap() + 9..described.rfind("]. ").unwrap() + 1];
    let commands: Value = serde_json::from_str(example).unwrap();
    let save = dir.join("example.json");
    let (ok, stderr, replies) = mcp_session(
        &["--automation-read-root", w, "--automation-write-root", w],
        &[(
            "apply_commands",
            json!({"commands": commands, "save_to": save.to_str().unwrap()}),
        )],
    );
    assert!(ok, "{stderr}");
    assert_eq!(replies[0]["result"]["isError"], false, "{}", replies[0]);
}
